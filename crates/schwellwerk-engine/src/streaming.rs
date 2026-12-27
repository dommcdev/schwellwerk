//! Lock-free, zero-allocation asynchronous disk-streaming pool.
//!
//! Each active streamed voice acquires a fixed pre-allocated `StreamSlot`
//! (a circular ring buffer of `STREAM_RING_FRAMES` stereo frames).
//!
//! Real-time safety guarantees:
//! - All slot memory is allocated ONCE when the pool is constructed.
//! - The audio thread NEVER allocates, NEVER locks a mutex, NEVER opens a file,
//!   and NEVER blocks on I/O.
//! - Audio thread communicates with the background I/O worker purely through
//!   atomic ring indices (`read_frame` / `write_frame` / `generation`) and a
//!   lock-free `rtrb` command queue.
//! - Because every streamable release already pins ~300 ms in RAM, the background
//!   worker has a 150× timing margin to prefetch the remainder from SSD/NVMe.
//! - Provides `pump_sync()` for deterministic offline rendering & benchmarking.

use crate::sample_bank::{LoadedSample, SampleId};
use schwellwerk_formats::wav::read_wav_frame_range;
use std::cell::UnsafeCell;
use std::fs::File;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::thread::{self, JoinHandle};
use std::time::Duration;

/// Stereo frames per streaming ring slot (~341 ms @ 48 kHz; power of 2 for cheap masking).
pub const STREAM_RING_FRAMES: usize = 16_384;
const STREAM_RING_MASK: usize = STREAM_RING_FRAMES - 1;
/// Chunk size read per disk I/O batch (4096 frames = ~85 ms @ 48 kHz).
const STREAM_CHUNK_FRAMES: usize = 4_096;

/// Lock-free command sent from audio thread to disk-streaming worker.
#[derive(Debug, Clone, Copy)]
pub struct StreamOpenCmd {
    pub slot_idx: u16,
    pub generation: u64,
    pub sample_id: SampleId,
    /// First source frame to stream from disk (typically `sample.resident_end_frame()`).
    pub start_frame: usize,
    /// Exclusive source end frame (`sample.release_end_frame`).
    pub end_frame: usize,
}

/// Pre-allocated single-producer (worker) / single-consumer (audio) ring slot.
pub struct StreamSlot {
    /// Interleaved stereo `f32` ring (`len == STREAM_RING_FRAMES * 2`).
    /// Worker writes strictly in `[write_frame .. read_frame + STREAM_RING_FRAMES - 1]`;
    /// audio reads strictly in `[read_frame .. write_frame)`.
    buf: UnsafeCell<Box<[f32]>>,
    /// Generation counter incremented on every open/close to prevent ABA races.
    generation: AtomicU64,
    active: AtomicBool,
    eof: AtomicBool,
    sample_id: AtomicU32,
    /// Absolute source frame index behind which the audio thread will no longer read.
    read_frame: AtomicUsize,
    /// Absolute source frame index up to which the worker has published valid PCM.
    write_frame: AtomicUsize,
    /// End source frame of the current stream.
    end_frame: AtomicUsize,
}

// SAFETY: Access to `buf` is strictly partitioned by the SPSC atomic indices
// `read_frame` (audio consumer) and `write_frame` (I/O worker producer) with
// Release/Acquire ordering, guarded by `generation`.
unsafe impl Sync for StreamSlot {}

impl StreamSlot {
    fn new() -> Self {
        Self {
            buf: UnsafeCell::new(vec![0.0_f32; STREAM_RING_FRAMES * 2].into_boxed_slice()),
            generation: AtomicU64::new(0),
            active: AtomicBool::new(false),
            eof: AtomicBool::new(false),
            sample_id: AtomicU32::new(0),
            read_frame: AtomicUsize::new(0),
            write_frame: AtomicUsize::new(0),
            end_frame: AtomicUsize::new(0),
        }
    }

    #[inline]
    pub fn available_write_end(&self) -> usize {
        self.write_frame.load(Ordering::Acquire)
    }

    #[inline]
    pub fn is_eof(&self) -> bool {
        self.eof.load(Ordering::Acquire)
    }

    /// Read a stereo frame `frame_idx` from the ring if it is currently published.
    /// Audio-thread only.
    #[inline]
    pub fn get_stereo_frame(&self, frame_idx: usize) -> Option<(f32, f32)> {
        let w = self.write_frame.load(Ordering::Acquire);
        let r = self.read_frame.load(Ordering::Relaxed);
        if frame_idx < r || frame_idx >= w {
            return None;
        }
        let slot_off = (frame_idx & STREAM_RING_MASK) * 2;
        // SAFETY: `r <= frame_idx < w`, and worker never overwrites frames >= `read_frame`.
        unsafe {
            let slice = &*self.buf.get();
            Some((slice[slot_off], slice[slot_off + 1]))
        }
    }

    /// Snapshot the current published window `(read_frame, write_frame, is_eof)` with a single
    /// Acquire load so the caller can bulk-copy a whole block without per-sample atomics.
    #[inline]
    pub fn window_bounds(&self) -> (usize, usize, bool) {
        let w = self.write_frame.load(Ordering::Acquire);
        let r = self.read_frame.load(Ordering::Relaxed);
        let eof = self.eof.load(Ordering::Acquire);
        (r, w, eof)
    }

    /// Copy `count` stereo frames starting at `start_frame` into `dst` (`dst.len() >= count * 2`),
    /// assuming the caller already verified `r <= start_frame` and `start_frame + count <= w`.
    /// Audio-thread only.
    #[inline]
    pub fn copy_published_stereo_unchecked(
        &self,
        start_frame: usize,
        count: usize,
        dst: &mut [f32],
    ) {
        if count == 0 {
            return;
        }
        let ring_start = start_frame & STREAM_RING_MASK;
        let first = count.min(STREAM_RING_FRAMES - ring_start);
        // SAFETY: Caller verified `[start_frame .. start_frame + count)` lies in `[r .. w)`.
        unsafe {
            let ring = &*self.buf.get();
            dst[..first * 2]
                .copy_from_slice(&ring[ring_start * 2..(ring_start + first) * 2]);
            if first < count {
                let rem = count - first;
                dst[first * 2..count * 2].copy_from_slice(&ring[..rem * 2]);
            }
        }
    }

    /// Advance the audio consumer's read cursor so the worker can refill freed space.
    #[inline]
    pub fn advance_read_frame(&self, new_read_frame: usize) {
        let prev = self.read_frame.load(Ordering::Relaxed);
        if new_read_frame > prev {
            self.read_frame.store(new_read_frame, Ordering::Release);
        }
    }
}

/// Shared backing state between audio thread and I/O worker.
struct SharedPool {
    slots: Vec<StreamSlot>,
    samples: Arc<[Arc<LoadedSample>]>,
    stop_flag: AtomicBool,
}

/// Worker-local tracking for each open slot (never touched by audio thread).
struct WorkerSlotState {
    generation: u64,
    sample_id: SampleId,
    file: Option<File>,
    next_frame: usize,
    end_frame: usize,
}

impl Default for WorkerSlotState {
    fn default() -> Self {
        Self {
            generation: 0,
            sample_id: SampleId(0),
            file: None,
            next_frame: 0,
            end_frame: 0,
        }
    }
}

struct WorkerState {
    shared: Arc<SharedPool>,
    cmd_rx: rtrb::Consumer<StreamOpenCmd>,
    slots: Vec<WorkerSlotState>,
    raw_scratch: Vec<u8>,
    pcm_scratch: Vec<f32>,
}

impl WorkerState {
    fn pump_once(&mut self) -> bool {
        let mut did_work = false;

        // 1. Drain any newly opened stream commands from audio thread.
        while let Ok(cmd) = self.cmd_rx.pop() {
            let idx = cmd.slot_idx as usize;
            if idx >= self.slots.len() {
                continue;
            }
            let st = &mut self.slots[idx];
            st.generation = cmd.generation;
            st.sample_id = cmd.sample_id;
            st.next_frame = cmd.start_frame;
            st.end_frame = cmd.end_frame;
            st.file = self
                .shared
                .samples
                .get(cmd.sample_id.0 as usize)
                .and_then(|s| s.disk_source.as_ref())
                .and_then(|src| File::open(&src.path).ok());
            did_work = true;
        }

        // 2. Top up every active slot that has >= STREAM_CHUNK_FRAMES free space.
        for (idx, st) in self.slots.iter_mut().enumerate() {
            let slot = &self.shared.slots[idx];
            if !slot.active.load(Ordering::Acquire) {
                if st.file.is_some() {
                    st.file = None;
                }
                continue;
            }
            if slot.generation.load(Ordering::Acquire) != st.generation {
                continue;
            }
            if st.next_frame >= st.end_frame {
                slot.eof.store(true, Ordering::Release);
                st.file = None;
                continue;
            }

            let r = slot.read_frame.load(Ordering::Acquire);
            let w = slot.write_frame.load(Ordering::Relaxed);
            let used = w.saturating_sub(r);
            // Keep a small safety margin of 64 frames so resampler look-behind never collides.
            let free = STREAM_RING_FRAMES.saturating_sub(used + 64);
            if free < STREAM_CHUNK_FRAMES && w > r + 4096 {
                continue;
            }
            let want = free.min(STREAM_CHUNK_FRAMES).min(st.end_frame - st.next_frame);
            if want == 0 {
                continue;
            }

            let Some(sample) = self.shared.samples.get(st.sample_id.0 as usize) else {
                slot.eof.store(true, Ordering::Release);
                continue;
            };
            let Some(src) = sample.disk_source.as_ref() else {
                slot.eof.store(true, Ordering::Release);
                continue;
            };
            let Some(file) = st.file.as_mut() else {
                slot.eof.store(true, Ordering::Release);
                continue;
            };

            let ch = src.header.channels.max(1) as usize;
            self.pcm_scratch.resize(want * ch, 0.0);
            match read_wav_frame_range(
                file,
                &src.header,
                st.next_frame,
                want,
                &mut self.raw_scratch,
                &mut self.pcm_scratch,
            ) {
                Ok(0) | Err(_) => {
                    slot.eof.store(true, Ordering::Release);
                    st.file = None;
                }
                Ok(got) => {
                    // Check generation again before writing in case audio thread closed/reused slot.
                    if slot.generation.load(Ordering::Acquire) != st.generation {
                        continue;
                    }
                    // SAFETY: Audio thread only reads `< write_frame`, and `got <= free`.
                    unsafe {
                        let ring = &mut *slot.buf.get();
                        for f in 0..got {
                            let abs_f = st.next_frame + f;
                            let dst = (abs_f & STREAM_RING_MASK) * 2;
                            if ch >= 2 {
                                ring[dst] = self.pcm_scratch[f * ch];
                                ring[dst + 1] = self.pcm_scratch[f * ch + 1];
                            } else {
                                let m = self.pcm_scratch[f];
                                ring[dst] = m;
                                ring[dst + 1] = m;
                            }
                        }
                    }
                    st.next_frame += got;
                    slot.write_frame.store(st.next_frame, Ordering::Release);
                    if st.next_frame >= st.end_frame {
                        slot.eof.store(true, Ordering::Release);
                        st.file = None;
                    }
                    did_work = true;
                }
            }
        }

        did_work
    }
}

/// Handle to a live stream slot owned by one active voice.
#[derive(Debug, Clone, Copy)]
pub struct StreamHandle {
    pub slot_idx: u16,
    pub generation: u64,
}

/// Audio-thread side of the streaming pool (zero allocations after creation).
pub struct StreamPool {
    shared: Arc<SharedPool>,
    cmd_tx: rtrb::Producer<StreamOpenCmd>,
    /// Next generation tag (strictly monotonic).
    next_gen: u64,
    /// Optional background thread (None in deterministic synchronous mode).
    worker_thread: Option<JoinHandle<()>>,
    /// Present only in synchronous/offline mode (`new_sync`) for deterministic testing.
    sync_worker: Option<WorkerState>,
}

impl StreamPool {
    /// Create a real-time streaming pool with a dedicated background disk I/O thread.
    pub fn new_async(num_slots: usize, samples: Arc<[Arc<LoadedSample>]>) -> Self {
        let num_slots = num_slots.max(1);
        let shared = Arc::new(SharedPool {
            slots: (0..num_slots).map(|_| StreamSlot::new()).collect(),
            samples,
            stop_flag: AtomicBool::new(false),
        });
        let (cmd_tx, cmd_rx) = rtrb::RingBuffer::new(num_slots * 4);

        let worker_shared = Arc::clone(&shared);
        let handle = thread::Builder::new()
            .name("schwellwerk-disk-io".into())
            .spawn(move || {
                let mut w = WorkerState {
                    shared: worker_shared,
                    cmd_rx,
                    slots: (0..num_slots).map(|_| WorkerSlotState::default()).collect(),
                    raw_scratch: Vec::with_capacity(STREAM_CHUNK_FRAMES * 8),
                    pcm_scratch: Vec::with_capacity(STREAM_CHUNK_FRAMES * 2),
                };
                while !w.shared.stop_flag.load(Ordering::Relaxed) {
                    if !w.pump_once() {
                        thread::sleep(Duration::from_millis(2));
                    }
                }
            })
            .expect("failed to spawn disk streaming worker");

        Self {
            shared,
            cmd_tx,
            next_gen: 1,
            worker_thread: Some(handle),
            sync_worker: None,
        }
    }

    /// Create a deterministic synchronous streaming pool for offline rendering and unit tests.
    pub fn new_sync(num_slots: usize, samples: Arc<[Arc<LoadedSample>]>) -> Self {
        let num_slots = num_slots.max(1);
        let shared = Arc::new(SharedPool {
            slots: (0..num_slots).map(|_| StreamSlot::new()).collect(),
            samples,
            stop_flag: AtomicBool::new(false),
        });
        let (cmd_tx, cmd_rx) = rtrb::RingBuffer::new(num_slots * 4);
        let sync_worker = WorkerState {
            shared: Arc::clone(&shared),
            cmd_rx,
            slots: (0..num_slots).map(|_| WorkerSlotState::default()).collect(),
            raw_scratch: Vec::with_capacity(STREAM_CHUNK_FRAMES * 8),
            pcm_scratch: Vec::with_capacity(STREAM_CHUNK_FRAMES * 2),
        };
        Self {
            shared,
            cmd_tx,
            next_gen: 1,
            worker_thread: None,
            sync_worker: Some(sync_worker),
        }
    }

    /// Pump the disk streamer synchronously (no-op in async mode).
    pub fn pump_sync(&mut self) {
        if let Some(w) = self.sync_worker.as_mut() {
            w.pump_once();
        }
    }

    pub fn num_slots(&self) -> usize {
        self.shared.slots.len()
    }

    pub fn active_slots(&self) -> usize {
        self.shared
            .slots
            .iter()
            .filter(|s| s.active.load(Ordering::Relaxed))
            .count()
    }

    /// Acquire a free slot and schedule asynchronous prefetch starting at `start_frame`.
    /// Strictly wait-free and allocation-free on the audio thread.
    pub fn open_stream(
        &mut self,
        sample_id: SampleId,
        start_frame: usize,
        end_frame: usize,
    ) -> Option<StreamHandle> {
        let idx = self
            .shared
            .slots
            .iter()
            .position(|s| !s.active.load(Ordering::Relaxed))?;

        let generation = self.next_gen;
        self.next_gen += 1;

        let slot = &self.shared.slots[idx];
        slot.generation.store(generation, Ordering::Release);
        slot.sample_id.store(sample_id.0, Ordering::Relaxed);
        slot.read_frame.store(start_frame, Ordering::Relaxed);
        slot.write_frame.store(start_frame, Ordering::Relaxed);
        slot.end_frame.store(end_frame, Ordering::Relaxed);
        slot.eof.store(false, Ordering::Relaxed);
        slot.active.store(true, Ordering::Release);

        let cmd = StreamOpenCmd {
            slot_idx: idx as u16,
            generation,
            sample_id,
            start_frame,
            end_frame,
        };
        if self.cmd_tx.push(cmd).is_err() {
            slot.active.store(false, Ordering::Release);
            return None;
        }

        Some(StreamHandle {
            slot_idx: idx as u16,
            generation,
        })
    }

    /// Release a slot back to the pool. Wait-free and allocation-free.
    #[inline]
    pub fn close_stream(&self, handle: StreamHandle) {
        if let Some(slot) = self.shared.slots.get(handle.slot_idx as usize)
            && slot.generation.load(Ordering::Relaxed) == handle.generation
        {
            slot.active.store(false, Ordering::Release);
        }
    }

    #[inline]
    pub fn slot(&self, handle: StreamHandle) -> Option<&StreamSlot> {
        let s = self.shared.slots.get(handle.slot_idx as usize)?;
        if s.generation.load(Ordering::Relaxed) == handle.generation {
            Some(s)
        } else {
            None
        }
    }
}

impl Drop for StreamPool {
    fn drop(&mut self) {
        self.shared.stop_flag.store(true, Ordering::Relaxed);
        if let Some(h) = self.worker_thread.take() {
            let _ = h.join();
        }
    }
}

//! Lock-free, real-time-safe 24-bit stereo WAV live audio recorder.
//!
//! The RT audio callback simply checks an `AtomicBool` and pushes interleaved
//! stereo `f32` samples into a pre-allocated `rtrb` SPSC ring buffer (zero
//! allocations, zero locks, zero syscalls). A background disk writer thread
//! drains the ring, quantizes to 24-bit signed PCM, writes continuously to
//! disk, and patches the RIFF/WAVE chunk sizes cleanly on stop.

use std::fs::File;
use std::io::{BufWriter, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::thread::{self, JoinHandle};
use std::time::Duration;

/// Ring capacity in floats (`262_144` floats = 131,072 stereo frames ≈ 2.7 s @ 48 kHz).
pub const RECORDER_RING_SAMPLES: usize = 262_144;

/// Audio-thread producer side (strictly wait-free & allocation-free).
pub struct RecorderTap {
    active: Arc<AtomicBool>,
    tx: rtrb::Producer<f32>,
}

impl RecorderTap {
    #[inline]
    pub fn push_stereo_block(&mut self, left: &[f32], right: &[f32]) {
        if !self.active.load(Ordering::Relaxed) {
            return;
        }
        let n = left.len().min(right.len());
        if let Ok(mut chunk) = self.tx.write_chunk_uninit(n * 2) {
            let (first, second) = chunk.as_mut_slices();
            let mut idx = 0usize;
            for s in first.iter_mut() {
                let frame = idx >> 1;
                let v = if idx & 1 == 0 { left[frame] } else { right[frame] };
                s.write(v);
                idx += 1;
            }
            for s in second.iter_mut() {
                let frame = idx >> 1;
                let v = if idx & 1 == 0 { left[frame] } else { right[frame] };
                s.write(v);
                idx += 1;
            }
            unsafe {
                chunk.commit_all();
            }
        }
    }
}

struct ActiveRecording {
    path: PathBuf,
    stop_flag: Arc<AtomicBool>,
    handle: Option<JoinHandle<Result<rtrb::Consumer<f32>, std::io::Error>>>,
}

/// Non-RT recorder controller owned by `ConsoleRouter`.
pub struct LiveRecorder {
    active_flag: Arc<AtomicBool>,
    frames_written: Arc<AtomicU64>,
    sample_rate: u32,
    rx: Option<rtrb::Consumer<f32>>,
    current: Option<ActiveRecording>,
}

impl LiveRecorder {
    pub fn new(sample_rate: u32) -> (Self, RecorderTap) {
        let (tx, rx) = rtrb::RingBuffer::<f32>::new(RECORDER_RING_SAMPLES);
        let active_flag = Arc::new(AtomicBool::new(false));
        let tap = RecorderTap {
            active: Arc::clone(&active_flag),
            tx,
        };
        let rec = Self {
            active_flag,
            frames_written: Arc::new(AtomicU64::new(0)),
            sample_rate: sample_rate.max(8000),
            rx: Some(rx),
            current: None,
        };
        (rec, tap)
    }

    pub fn is_recording(&self) -> bool {
        self.current.is_some()
    }

    pub fn recorded_seconds(&self) -> f64 {
        self.frames_written.load(Ordering::Relaxed) as f64 / self.sample_rate as f64
    }

    pub fn current_path(&self) -> Option<&Path> {
        self.current.as_ref().map(|c| c.path.as_path())
    }

    /// Start streaming live audio to a 24-bit stereo WAV file at `path`.
    pub fn start(&mut self, path: PathBuf) -> Result<(), String> {
        if self.current.is_some() {
            return Err("Already recording.".into());
        }
        let mut rx = self
            .rx
            .take()
            .ok_or_else(|| "Recorder consumer unavailable.".to_owned())?;
        // Drain any stale samples before starting.
        while rx.pop().is_ok() {}

        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Could not create recording folder: {e}"))?;
        }
        let file =
            File::create(&path).map_err(|e| format!("Could not create {}: {e}", path.display()))?;

        let sr = self.sample_rate;
        let stop_flag = Arc::new(AtomicBool::new(false));
        let w_stop = Arc::clone(&stop_flag);
        let w_frames = Arc::clone(&self.frames_written);
        w_frames.store(0, Ordering::Relaxed);
        self.active_flag.store(true, Ordering::Release);

        let handle = thread::Builder::new()
            .name("schwellwerk-wav-rec".into())
            .spawn(move || write_wav_stream_loop(file, sr, rx, w_stop, w_frames))
            .map_err(|e| format!("Could not spawn WAV writer thread: {e}"))?;

        self.current = Some(ActiveRecording {
            path,
            stop_flag,
            handle: Some(handle),
        });
        Ok(())
    }

    /// Stop recording, finalize the WAV header, and return `(path, duration_secs)`.
    pub fn stop(&mut self) -> Result<(PathBuf, f64), String> {
        self.active_flag.store(false, Ordering::Release);
        let Some(mut cur) = self.current.take() else {
            return Err("Not currently recording.".into());
        };
        cur.stop_flag.store(true, Ordering::Release);
        if let Some(h) = cur.handle.take() {
            match h.join() {
                Ok(Ok(rx)) => self.rx = Some(rx),
                Ok(Err(e)) => return Err(format!("WAV write error: {e}")),
                Err(_) => return Err("WAV writer thread panicked.".into()),
            }
        }
        let secs = self.recorded_seconds();
        Ok((cur.path, secs))
    }
}

impl Drop for LiveRecorder {
    fn drop(&mut self) {
        if self.current.is_some() {
            let _ = self.stop();
        }
    }
}

fn write_wav_stream_loop(
    file: File,
    sample_rate: u32,
    mut rx: rtrb::Consumer<f32>,
    stop_flag: Arc<AtomicBool>,
    frames_written: Arc<AtomicU64>,
) -> Result<rtrb::Consumer<f32>, std::io::Error> {
    let mut w = BufWriter::with_capacity(65_536, file);
    // 44-byte RIFF/WAVE 24-bit stereo PCM header placeholder
    let channels: u16 = 2;
    let bits: u16 = 24;
    let block_align: u16 = channels * (bits / 8);
    let byte_rate: u32 = sample_rate * block_align as u32;
    w.write_all(b"RIFF")?;
    w.write_all(&0u32.to_le_bytes())?;
    w.write_all(b"WAVE")?;
    w.write_all(b"fmt ")?;
    w.write_all(&16u32.to_le_bytes())?;
    w.write_all(&1u16.to_le_bytes())?; // PCM
    w.write_all(&channels.to_le_bytes())?;
    w.write_all(&sample_rate.to_le_bytes())?;
    w.write_all(&byte_rate.to_le_bytes())?;
    w.write_all(&block_align.to_le_bytes())?;
    w.write_all(&bits.to_le_bytes())?;
    w.write_all(b"data")?;
    w.write_all(&0u32.to_le_bytes())?;

    let mut total_frames: u64 = 0;
    let mut byte_buf: Vec<u8> = Vec::with_capacity(8192 * 6);

    loop {
        let avail = rx.slots();
        let pairs = avail / 2;
        if pairs > 0 {
            let take_samples = (pairs * 2).min(8192 * 2);
            if let Ok(chunk) = rx.read_chunk(take_samples) {
                byte_buf.clear();
                let (s1, s2) = chunk.as_slices();
                for &v in s1.iter().chain(s2.iter()) {
                    let q = (v.clamp(-1.0, 1.0) * 8_388_607.0).round() as i32;
                    byte_buf.push((q & 0xFF) as u8);
                    byte_buf.push(((q >> 8) & 0xFF) as u8);
                    byte_buf.push(((q >> 16) & 0xFF) as u8);
                }
                let got_frames = (s1.len() + s2.len()) as u64 / 2;
                chunk.commit_all();
                w.write_all(&byte_buf)?;
                total_frames += got_frames;
                frames_written.store(total_frames, Ordering::Relaxed);
            }
        } else if stop_flag.load(Ordering::Acquire) {
            break;
        } else {
            thread::sleep(Duration::from_millis(15));
        }
    }

    w.flush()?;
    let mut file = w.into_inner().map_err(|e| e.into_error())?;
    let data_bytes = (total_frames * block_align as u64).min(u32::MAX as u64) as u32;
    let riff_size = data_bytes.saturating_add(36);
    file.seek(SeekFrom::Start(4))?;
    file.write_all(&riff_size.to_le_bytes())?;
    file.seek(SeekFrom::Start(40))?;
    file.write_all(&data_bytes.to_le_bytes())?;
    file.flush()?;
    Ok(rx)
}

#[cfg(test)]
mod tests {
    use super::*;
    use schwellwerk_formats::wav::read_wav;

    #[test]
    fn live_recorder_writes_valid_24bit_stereo_wav() {
        let dir = std::env::temp_dir();
        let path = dir.join("sw_live_rec_test.wav");
        let (mut rec, mut tap) = LiveRecorder::new(48_000);
        rec.start(path.clone()).unwrap();

        let l = vec![0.25_f32; 4800];
        let r = vec![-0.5_f32; 4800];
        tap.push_stereo_block(&l, &r);
        thread::sleep(Duration::from_millis(40));

        let (out_path, secs) = rec.stop().unwrap();
        assert_eq!(out_path, path);
        assert!((secs - 0.1).abs() < 0.01);

        let wav = read_wav(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        assert_eq!(wav.sample_rate, 48_000);
        assert_eq!(wav.channels, 2);
        assert_eq!(wav.num_frames(), 4800);
        assert!((wav.samples[0] - 0.25).abs() < 1e-4);
        assert!((wav.samples[1] - (-0.5)).abs() < 1e-4);
    }
}

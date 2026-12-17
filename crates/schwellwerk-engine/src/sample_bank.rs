//! Hybrid attack-resident + async-streamable sample bank.
//!
//! Two residency policies:
//! - `LoadPolicy::HybridStream` (default):
//!   - **Attacks**: pins `[0 .. max(preload_frames, loop_end + 64)]` in RAM so
//!     attacks and sustain loops are 100% resident with zero disk stalls, while
//!     trimming unused post-loop audio from RAM.
//!   - **Releases**: pins ONLY `[cue_point .. cue_point + release_preload_frames]`
//!     (default 300 ms — plenty for instant 50 ms NCC alignment and zero-latency
//!     note-off playback), while retaining a `DiskSampleSource` so the background
//!     streaming worker fetches the remaining 3–6 s tail on demand.
//!   This cuts release RAM by ~10×–15× and speeds up organ load dramatically.
//! - `LoadPolicy::FullResident`: loads complete PCM into RAM (for small benchmarks
//!   or bit-exact comparisons).
//!
//! Every `LoadedSample` receives a compact `Copy` `SampleId(u32)` index so voices
//! never clone or drop `Arc` on the real-time audio thread.

use schwellwerk_core::{LoopRegion, OrganDefinition, PipeId, RankId, SampleRef};
use schwellwerk_formats::wav::{
    WavError, WavHeader, read_wav, read_wav_header, read_wav_prefix,
};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SampleBankError {
    #[error("WAV load error for '{path}': {source}")]
    Wav {
        path: String,
        #[source]
        source: WavError,
    },
}

/// Compact `Copy` handle into `SampleBank::samples` — zero atomic refcounting on RT thread.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SampleId(pub u32);

/// Residency policy controlling how much PCM is pinned in RAM vs streamed from disk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadPolicy {
    /// Load complete PCM for every attack and release into RAM.
    FullResident,
    /// Pin attacks through `loop_end + margin` (or `attack_preload_ms`) and pin only
    /// `release_preload_ms` after each release's cue point; stream the remainder from disk.
    HybridStream {
        attack_preload_ms: u32,
        release_preload_ms: u32,
    },
}

impl Default for LoadPolicy {
    fn default() -> Self {
        Self::HybridStream {
            attack_preload_ms: 400,
            release_preload_ms: 300,
        }
    }
}

/// Backing disk file descriptor for streaming frames past the resident prefix.
#[derive(Debug, Clone)]
pub struct DiskSampleSource {
    pub path: PathBuf,
    pub header: WavHeader,
}

/// Immutable decoded audio asset (fully resident or prefix-resident + disk-backed).
#[derive(Debug)]
pub struct LoadedSample {
    pub id: SampleId,
    pub sample_rate: u32,
    pub channels: u16,
    /// Interleaved `f32` resident PCM starting at source frame `resident_start_frame`.
    pub samples: Vec<f32>,
    /// Source frame index corresponding to `samples[0]`.
    pub resident_start_frame: usize,
    /// Number of resident frames stored in `samples`.
    pub resident_frames: usize,
    /// Total number of frames in the underlying WAV file.
    pub total_frames: usize,
    /// Present when `resident_start_frame + resident_frames < total_frames` and
    /// additional frames can be streamed asynchronously from disk.
    pub disk_source: Option<DiskSampleSource>,
    pub loops: Vec<LoopRegion>,
    pub cue_point_frame: usize,
    pub release_end_frame: usize,
    pub loop_crossfade_frames: usize,
    pub release_crossfade_ms: Option<f32>,
    pub max_key_press_time_ms: Option<u32>,
    pub min_velocity: u8,
    pub is_tremulant: Option<bool>,
    pub midi_unity_note: Option<u8>,
    pub midi_pitch_fraction_cents: Option<f64>,
}

impl LoadedSample {
    /// Exclusive source frame index marking the end of the resident RAM window.
    #[inline]
    pub fn resident_end_frame(&self) -> usize {
        self.resident_start_frame + self.resident_frames
    }

    /// True if playback past `resident_end_frame()` requires disk streaming.
    #[inline]
    pub fn needs_streaming(&self, end_frame: usize) -> bool {
        self.disk_source.is_some() && self.resident_end_frame() < end_frame.min(self.total_frames)
    }

    /// Slice of resident PCM starting at `frame_idx` (relative to source frame 0).
    #[inline]
    pub fn resident_slice_from(&self, frame_idx: usize) -> &[f32] {
        let ch = self.channels.max(1) as usize;
        let rel = frame_idx.saturating_sub(self.resident_start_frame);
        let start = (rel * ch).min(self.samples.len());
        &self.samples[start..]
    }
}

/// One loaded microphone perspective (`layer_index 0..8`) of a physical pipe.
#[derive(Debug, Default)]
pub struct LoadedPipeLayer {
    pub layer_index: u8,
    pub linear_gain: f32,
    pub pitch_cents: f64,
    pub attacks: Vec<SampleId>,
    pub releases: Vec<SampleId>,
}

/// All perspective layers loaded for one physical `PipeId`.
#[derive(Debug, Default)]
pub struct LoadedPipeSamples {
    pub layers: Vec<LoadedPipeLayer>,
}

/// Deduplicated sample bank keyed by physical `PipeId` and indexed by `SampleId`.
#[derive(Debug, Default)]
pub struct SampleBank {
    samples: Vec<Arc<LoadedSample>>,
    pipes: HashMap<PipeId, LoadedPipeSamples>,
    total_resident_bytes: usize,
    total_full_equivalent_bytes: usize,
    policy: LoadPolicy,
}

impl SampleBank {
    pub fn new() -> Self {
        Self {
            policy: LoadPolicy::default(),
            ..Default::default()
        }
    }

    pub fn with_policy(policy: LoadPolicy) -> Self {
        Self {
            policy,
            ..Default::default()
        }
    }

    pub fn policy(&self) -> LoadPolicy {
        self.policy
    }

    #[inline]
    pub fn get(&self, pipe: PipeId) -> Option<&LoadedPipeSamples> {
        self.pipes.get(&pipe)
    }

    #[inline]
    pub fn sample(&self, id: SampleId) -> Option<&LoadedSample> {
        self.samples.get(id.0 as usize).map(|a| a.as_ref())
    }

    #[inline]
    pub fn sample_arc(&self, id: SampleId) -> Option<Arc<LoadedSample>> {
        self.samples.get(id.0 as usize).cloned()
    }

    /// Snapshot of all sample `Arc`s (shared read-only with the disk-streaming worker).
    pub fn all_samples(&self) -> &[Arc<LoadedSample>] {
        &self.samples
    }

    pub fn loaded_pipe_count(&self) -> usize {
        self.pipes.len()
    }

    pub fn loaded_sample_count(&self) -> usize {
        self.samples.len()
    }

    pub fn resident_bytes(&self) -> usize {
        self.total_resident_bytes
    }

    /// Bytes that would have been required if every loaded sample were 100% resident in RAM.
    pub fn full_equivalent_bytes(&self) -> usize {
        self.total_full_equivalent_bytes
    }

    /// Load all samples for a single physical pipe (if not already loaded).
    pub fn load_pipe(
        &mut self,
        organ: &OrganDefinition,
        pipe_id: PipeId,
    ) -> Result<(), SampleBankError> {
        let Some(phys) = organ.resolve_physical_pipe(pipe_id) else {
            return Ok(());
        };
        if phys.is_dummy || self.pipes.contains_key(&phys.id) {
            return Ok(());
        }

        let mut loaded = LoadedPipeSamples::default();
        if !phys.attacks.is_empty() || !phys.releases.is_empty() {
            let mut l0 = LoadedPipeLayer {
                layer_index: 0,
                linear_gain: 1.0,
                pitch_cents: 0.0,
                attacks: Vec::new(),
                releases: Vec::new(),
            };
            for sref in &phys.attacks {
                l0.attacks.push(self.load_sample_ref(sref, false)?);
            }
            for sref in &phys.releases {
                l0.releases.push(self.load_sample_ref(sref, true)?);
            }
            loaded.layers.push(l0);
        }
        for extra in &phys.extra_layers {
            let mut lx = LoadedPipeLayer {
                layer_index: extra.layer_index.min(7),
                linear_gain: extra.voicing.linear_gain(),
                pitch_cents: extra.voicing.total_pitch_cents(),
                attacks: Vec::new(),
                releases: Vec::new(),
            };
            for sref in &extra.attacks {
                lx.attacks.push(self.load_sample_ref(sref, false)?);
            }
            for sref in &extra.releases {
                lx.releases.push(self.load_sample_ref(sref, true)?);
            }
            if !lx.attacks.is_empty() || !lx.releases.is_empty() {
                loaded.layers.push(lx);
            }
        }
        self.pipes.insert(phys.id, loaded);
        Ok(())
    }

    /// Load an entire rank (or a bounded MIDI range within a rank).
    pub fn load_rank(
        &mut self,
        organ: &OrganDefinition,
        rank_id: RankId,
        midi_range: Option<(u8, u8)>,
    ) -> Result<usize, SampleBankError> {
        let Some(rank) = organ.rank(rank_id) else {
            return Ok(0);
        };
        let mut count = 0;
        for pipe in &rank.pipes {
            if let Some((lo, hi)) = midi_range
                && (pipe.midi_note < lo || pipe.midi_note > hi)
            {
                continue;
            }
            self.load_pipe(organ, pipe.id)?;
            count += 1;
        }
        Ok(count)
    }

    /// Load all ranks in the organ according to `self.policy`.
    pub fn load_all_ranks(&mut self, organ: &OrganDefinition) -> Result<usize, SampleBankError> {
        let mut count = 0;
        for rank in &organ.ranks {
            count += self.load_rank(organ, rank.id, None)?;
        }
        Ok(count)
    }

    fn load_sample_ref(
        &mut self,
        sref: &SampleRef,
        is_release: bool,
    ) -> Result<SampleId, SampleBankError> {
        let id = SampleId(self.samples.len() as u32);
        let sample = match self.policy {
            LoadPolicy::FullResident => {
                let wav = read_wav(&sref.path).map_err(|source| SampleBankError::Wav {
                    path: sref.path.display().to_string(),
                    source,
                })?;
                let total_frames = wav.num_frames();
                let loops = if !sref.loop_overrides.is_empty() {
                    sref.loop_overrides.clone()
                } else {
                    wav.loops
                };
                let cue_point_frame = sref
                    .cue_point_frame
                    .or_else(|| wav.cue_points.first().copied())
                    .unwrap_or(0)
                    .min(total_frames.saturating_sub(1) as u64)
                    as usize;
                let release_end_frame = sref
                    .release_end_frame
                    .map(|e| (e as usize).min(total_frames))
                    .unwrap_or(total_frames);
                let loop_crossfade_frames =
                    ((sref.loop_crossfade_ms.max(0.0) * 0.001) * wav.sample_rate as f32).round()
                        as usize;

                LoadedSample {
                    id,
                    sample_rate: wav.sample_rate,
                    channels: wav.channels,
                    samples: wav.samples,
                    resident_start_frame: 0,
                    resident_frames: total_frames,
                    total_frames,
                    disk_source: None,
                    loops,
                    cue_point_frame,
                    release_end_frame,
                    loop_crossfade_frames,
                    release_crossfade_ms: sref.release_crossfade_ms,
                    max_key_press_time_ms: sref.max_key_press_time_ms,
                    min_velocity: sref.min_velocity,
                    is_tremulant: sref.is_tremulant,
                    midi_unity_note: wav.midi_unity_note,
                    midi_pitch_fraction_cents: wav.midi_pitch_fraction_cents,
                }
            }
            LoadPolicy::HybridStream {
                attack_preload_ms,
                release_preload_ms,
            } => {
                // Fast metadata scan first (never reads full PCM unnecessarily).
                let hdr = read_wav_header(&sref.path).map_err(|source| SampleBankError::Wav {
                    path: sref.path.display().to_string(),
                    source,
                })?;
                let total_frames = hdr.num_frames;
                let loops = if !sref.loop_overrides.is_empty() {
                    sref.loop_overrides.clone()
                } else {
                    hdr.loops.clone()
                };
                let cue_point_frame = sref
                    .cue_point_frame
                    .or_else(|| hdr.cue_points.first().copied())
                    .unwrap_or(0)
                    .min(total_frames.saturating_sub(1) as u64)
                    as usize;
                let release_end_frame = sref
                    .release_end_frame
                    .map(|e| (e as usize).min(total_frames))
                    .unwrap_or(total_frames);
                let loop_crossfade_frames =
                    ((sref.loop_crossfade_ms.max(0.0) * 0.001) * hdr.sample_rate as f32).round()
                        as usize;

                let (start_frame, want_frames) = if is_release {
                    let preload = ((release_preload_ms as f64 * 0.001) * hdr.sample_rate as f64)
                        .round() as usize;
                    // At least 4096 frames (~85 ms @ 48 kHz) so NCC alignment always has room.
                    let want = preload.max(4096).min(release_end_frame.saturating_sub(cue_point_frame));
                    (cue_point_frame, want)
                } else {
                    let preload = ((attack_preload_ms as f64 * 0.001) * hdr.sample_rate as f64)
                        .round() as usize;
                    // For looped attacks, pin through loop_end + 64 so sustained notes never hit disk.
                    let loop_need = loops
                        .first()
                        .map(|lp| (lp.end_inclusive as usize + 64).min(total_frames))
                        .unwrap_or(preload);
                    let want = loop_need.max(preload).min(total_frames);
                    (0usize, want)
                };

                let (hdr2, samples) = read_wav_prefix(&sref.path, start_frame, want_frames)
                    .map_err(|source| SampleBankError::Wav {
                        path: sref.path.display().to_string(),
                        source,
                    })?;
                let ch = hdr2.channels.max(1) as usize;
                let resident_frames = samples.len() / ch;
                let target_end = if is_release {
                    release_end_frame
                } else {
                    total_frames
                };
                let disk_source = if start_frame + resident_frames < target_end {
                    Some(DiskSampleSource {
                        path: sref.path.clone(),
                        header: hdr2,
                    })
                } else {
                    None
                };

                LoadedSample {
                    id,
                    sample_rate: hdr.sample_rate,
                    channels: hdr.channels,
                    samples,
                    resident_start_frame: start_frame,
                    resident_frames,
                    total_frames,
                    disk_source,
                    loops,
                    cue_point_frame,
                    release_end_frame,
                    loop_crossfade_frames,
                    release_crossfade_ms: sref.release_crossfade_ms,
                    max_key_press_time_ms: sref.max_key_press_time_ms,
                    min_velocity: sref.min_velocity,
                    is_tremulant: sref.is_tremulant,
                    midi_unity_note: hdr.midi_unity_note,
                    midi_pitch_fraction_cents: hdr.midi_pitch_fraction_cents,
                }
            }
        };

        self.total_resident_bytes += sample.samples.len() * size_of::<f32>();
        self.total_full_equivalent_bytes +=
            sample.total_frames * sample.channels as usize * size_of::<f32>();
        self.samples.push(Arc::new(sample));
        Ok(id)
    }
}

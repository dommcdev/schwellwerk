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

use schwellwerk_core::{LoopRegion, OrganDefinition, PipeFamily, PipeId, RankId, SampleRef};
use schwellwerk_dsp::coupling::is_celeste_rank_name;
use schwellwerk_dsp::spectral_sustain::{SpectralSustainModel, analyze_flue_loop};
use schwellwerk_formats::wav::{
    WavError, WavHeader, read_wav, read_wav_header_and_prefix_with,
};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SampleBankError {
    #[error("WAV load error for '{path}': {source}")]
    Wav {
        path: String,
        #[source]
        source: WavError,
    },
    #[error("organ loading cancelled")]
    Cancelled,
}

/// Coarse phase of an asynchronous organ load for composite progress reporting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadStage {
    ReadingOrgan,
    LoadingPipes,
    PreparingConsole,
    PreparingAudio,
    StartingAudio,
    Done,
}

/// Atomic, consistent point-in-time snapshot of organ loading progress.
#[derive(Debug, Clone)]
pub struct LoadSnapshot {
    pub stage: LoadStage,
    /// Primary human-readable phase text (e.g. `"Loading pipes…"`).
    pub label: String,
    /// Unit-specific progress counter (e.g. `"Rank 12 of 44 · 3,420 / 12,728 samples"`).
    pub detail: Option<String>,
    /// Monotonic composite fraction `0.0..=1.0`, or `None` while indeterminate (ODF parsing).
    pub fraction: Option<f32>,
    pub cancelling: bool,
}

#[derive(Debug)]
struct LoadState {
    stage: LoadStage,
    label: String,
    detail: Option<String>,
    indeterminate: bool,
    phase_start: f32,
    phase_end: f32,
    phase_done: usize,
    phase_total: usize,
    ranks_done: usize,
    ranks_total: usize,
    current_rank: Option<String>,
    cancelling: bool,
}

impl Default for LoadState {
    fn default() -> Self {
        Self {
            stage: LoadStage::ReadingOrgan,
            label: "Reading organ…".into(),
            detail: None,
            indeterminate: true,
            phase_start: 0.0,
            phase_end: 0.04,
            phase_done: 0,
            phase_total: 0,
            ranks_done: 0,
            ranks_total: 0,
            current_rank: None,
            cancelling: false,
        }
    }
}

/// Thread-safe composite progress & cooperative cancellation handle for organ loading.
#[derive(Debug, Default)]
pub struct LoadProgress {
    cancelled: AtomicBool,
    state: Mutex<LoadState>,
}

impl LoadProgress {
    pub fn new(initial_label: impl Into<String>) -> Arc<Self> {
        let mut st = LoadState::default();
        st.label = initial_label.into();
        Arc::new(Self {
            cancelled: AtomicBool::new(false),
            state: Mutex::new(st),
        })
    }

    /// Begin a determinate phase occupying `[weight_start..=weight_end]` of the composite bar.
    pub fn begin_phase(
        &self,
        stage: LoadStage,
        label: impl Into<String>,
        total: usize,
        weight_start: f32,
        weight_end: f32,
    ) {
        if let Ok(mut g) = self.state.lock() {
            g.stage = stage;
            g.label = label.into();
            g.detail = None;
            g.indeterminate = false;
            g.phase_start = weight_start.clamp(0.0, 1.0);
            g.phase_end = weight_end.clamp(g.phase_start, 1.0);
            g.phase_done = 0;
            g.phase_total = total;
            if stage != LoadStage::LoadingPipes {
                g.ranks_done = 0;
                g.ranks_total = 0;
                g.current_rank = None;
            }
        }
    }

    /// Begin a pipe-loading phase with both rank and sample totals.
    pub fn begin_pipes_phase(
        &self,
        ranks_total: usize,
        samples_total: usize,
        weight_start: f32,
        weight_end: f32,
    ) {
        if let Ok(mut g) = self.state.lock() {
            g.stage = LoadStage::LoadingPipes;
            g.label = "Loading pipes…".into();
            g.indeterminate = false;
            g.phase_start = weight_start.clamp(0.0, 1.0);
            g.phase_end = weight_end.clamp(g.phase_start, 1.0);
            g.phase_done = 0;
            g.phase_total = samples_total;
            g.ranks_done = 0;
            g.ranks_total = ranks_total;
            g.current_rank = None;
            g.detail = if ranks_total > 0 {
                Some(format!("0 of {ranks_total} ranks · 0 / {samples_total} samples"))
            } else {
                Some(format!("0 / {samples_total} samples"))
            };
        }
    }

    /// Record completed units inside the current phase, optionally updating completed ranks/label.
    pub fn advance_units(
        &self,
        delta: usize,
        unit_noun: &str,
        ranks_done_inc: usize,
        rank_name: Option<&str>,
    ) {
        if let Ok(mut g) = self.state.lock() {
            g.phase_done = (g.phase_done + delta).min(g.phase_total);
            if ranks_done_inc > 0 {
                g.ranks_done = (g.ranks_done + ranks_done_inc).min(g.ranks_total);
            }
            if let Some(rn) = rank_name {
                g.current_rank = Some(rn.to_owned());
            }
            g.detail = if g.stage == LoadStage::LoadingPipes && g.ranks_total > 0 {
                if let Some(ref rn) = g.current_rank {
                    Some(format!(
                        "{} of {} ranks · {}",
                        g.ranks_done.min(g.ranks_total),
                        g.ranks_total,
                        rn
                    ))
                } else {
                    Some(format!(
                        "{} of {} ranks · {} / {} {unit_noun}",
                        g.ranks_done, g.ranks_total, g.phase_done, g.phase_total
                    ))
                }
            } else if g.phase_total > 0 {
                Some(format!("{} of {} {unit_noun}", g.phase_done, g.phase_total))
            } else {
                None
            };
        }
    }

    /// Mark the current phase complete at its exact `phase_end` weight.
    pub fn finish_phase(&self) {
        if let Ok(mut g) = self.state.lock() {
            g.phase_done = g.phase_total;
        }
    }

    /// Read one consistent, atomic snapshot of all loading state for UI rendering.
    pub fn snapshot(&self) -> LoadSnapshot {
        let g = match self.state.lock() {
            Ok(g) => g,
            Err(e) => e.into_inner(),
        };
        let fraction = if g.indeterminate {
            None
        } else {
            let local = if g.phase_total == 0 {
                1.0
            } else {
                (g.phase_done as f32 / g.phase_total as f32).clamp(0.0, 1.0)
            };
            Some((g.phase_start + (g.phase_end - g.phase_start) * local).clamp(0.0, 1.0))
        };
        LoadSnapshot {
            stage: g.stage,
            label: g.label.clone(),
            detail: g.detail.clone(),
            fraction,
            cancelling: g.cancelling || self.cancelled.load(Ordering::Acquire),
        }
    }

    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Release);
        if let Ok(mut g) = self.state.lock() {
            g.cancelling = true;
        }
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Acquire)
    }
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
    pub attack_start_frame: usize,
    pub cue_point_frame: usize,
    pub release_end_frame: usize,
    pub loop_crossfade_frames: usize,
    pub release_crossfade_ms: Option<f32>,
    pub max_key_press_time_ms: Option<u32>,
    pub max_time_since_last_release_ms: Option<u32>,
    pub min_velocity: u8,
    pub is_tremulant: Option<bool>,
    pub load_release: bool,
    pub midi_unity_note: Option<u8>,
    pub midi_pitch_fraction_cents: Option<f64>,
    /// Optional offline-analyzed harmonic sustain model for well-behaved flue pipes.
    pub spectral_sustain: Option<SpectralSustainModel>,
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

    /// Analyze loaded flue attack loops in parallel across all CPU cores to build compact
    /// `SpectralSustainModel` harmonic tables (`~540 B` per pipe).
    ///
    /// Automatically skips reeds, percussion, celestes, and compound/mixture stops, and
    /// rejects any pipe whose steady-state loop harmonicity falls below `MIN_HARMONICITY`.
    /// Returns `(analyzed_count, eligible_count, mean_harmonicity)`.
    pub fn analyze_flue_spectral_sustains(&mut self, organ: &OrganDefinition) -> (usize, usize, f32) {
        let base_a4 = organ.metadata.base_pitch_hz;
        let mut jobs: Vec<(usize, f64)> = Vec::new();
        let mut seen = std::collections::HashSet::new();

        for rank in &organ.ranks {
            if rank.pipe_family != PipeFamily::Flue || is_celeste_rank_name(&rank.name) {
                continue;
            }
            let lower = rank.name.to_ascii_lowercase();
            // Skip multi-rank compound mixtures / sesquialtera / cornet (inharmonic clusters).
            if lower.contains("mixtur")
                || lower.contains("scharf")
                || lower.contains("zimbel")
                || lower.contains("cymbel")
                || lower.contains("plein jeu")
                || lower.contains("fourniture")
                || lower.contains("cornet")
                || lower.contains("sesquialter")
                || lower.contains("rausch")
                || lower.contains("progressio")
                || lower.contains("harmonia")
            {
                continue;
            }
            for pipe in &rank.pipes {
                if pipe.is_dummy || pipe.borrowed_from.is_some() {
                    continue;
                }
                let Some(loaded) = self.pipes.get(&pipe.id) else {
                    continue;
                };
                let harm_num = organ
                    .effective_pipe_voicing(pipe.id)
                    .map(|v| v.harmonic_number.max(1))
                    .unwrap_or(8);
                let approx_f0 = base_a4
                    * 2.0_f64.powf((pipe.midi_note as f64 - 69.0) / 12.0)
                    * (harm_num as f64 / 8.0);
                for layer in &loaded.layers {
                    for &sid in &layer.attacks {
                        let idx = sid.0 as usize;
                        if seen.insert(idx)
                            && let Some(samp) = self.samples.get(idx)
                            && samp.spectral_sustain.is_none()
                            && !samp.loops.is_empty()
                        {
                            jobs.push((idx, approx_f0));
                        }
                    }
                }
            }
        }

        let eligible = jobs.len();
        if eligible == 0 {
            return (0, 0, 0.0);
        }

        let workers = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(4)
            .clamp(1, 16)
            .min(eligible);
        let samples_ref = &self.samples;
        let next_job = std::sync::atomic::AtomicUsize::new(0);
        let results: std::sync::Mutex<Vec<(usize, SpectralSustainModel)>> =
            std::sync::Mutex::new(Vec::new());

        std::thread::scope(|scope| {
            for _ in 0..workers {
                let next_ref = &next_job;
                let jobs_ref = &jobs;
                let res_ref = &results;
                scope.spawn(move || {
                    let mut local = Vec::new();
                    loop {
                        let j = next_ref.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        if j >= jobs_ref.len() {
                            break;
                        }
                        let (s_idx, approx_f0) = jobs_ref[j];
                        let samp = &samples_ref[s_idx];
                        let Some(lp) = samp.loops.first() else {
                            continue;
                        };
                        let lp_start = lp.start as usize;
                        let lp_end = (lp.end_inclusive as usize + 1).min(samp.resident_end_frame());
                        if lp_start < samp.resident_start_frame || lp_end <= lp_start + 128 {
                            continue;
                        }
                        let ch = samp.channels.max(1) as usize;
                        let rel_s = (lp_start - samp.resident_start_frame) * ch;
                        let rel_e = ((lp_end - samp.resident_start_frame) * ch).min(samp.samples.len());
                        if rel_e <= rel_s + 128 * ch {
                            continue;
                        }
                        let f0_hint = samp
                            .midi_unity_note
                            .map(|mn| {
                                let frac = samp.midi_pitch_fraction_cents.unwrap_or(0.0);
                                440.0 * 2.0_f64.powf(((mn as f64 - 69.0) * 100.0 + frac) / 1200.0)
                            })
                            .unwrap_or(approx_f0);
                        if let Some(model) = analyze_flue_loop(
                            &samp.samples[rel_s..rel_e],
                            ch,
                            samp.sample_rate,
                            f0_hint,
                            lp_start,
                        ) {
                            local.push((s_idx, model));
                        }
                    }
                    if !local.is_empty()
                        && let Ok(mut g) = res_ref.lock()
                    {
                        g.extend(local);
                    }
                });
            }
        });

        let built = results.into_inner().unwrap_or_default();
        let analyzed = built.len();
        let mut sum_h = 0.0_f64;
        for (s_idx, model) in built {
            sum_h += model.harmonicity as f64;
            if let Some(arc) = self.samples.get_mut(s_idx)
                && let Some(samp_mut) = Arc::get_mut(arc)
            {
                samp_mut.spectral_sustain = Some(model);
            }
        }
        let mean_h = if analyzed > 0 {
            (sum_h / analyzed as f64) as f32
        } else {
            0.0
        };
        (analyzed, eligible, mean_h)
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
                linear_gain: phys.layer0_voicing.linear_gain(),
                pitch_cents: phys.layer0_voicing.total_pitch_cents(),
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

    /// Load all ranks in the organ according to `self.policy`, decoding WAV files
    /// in parallel across CPU cores with single-open header+prefix reads while
    /// preserving 100% deterministic `SampleId` assignment.
    pub fn load_all_ranks(&mut self, organ: &OrganDefinition) -> Result<usize, SampleBankError> {
        self.load_all_ranks_with_progress(organ, None)
    }

    /// Load all ranks in the organ while reporting per-sample progress and honouring
    /// cooperative cancellation via `LoadProgress`.
    pub fn load_all_ranks_with_progress(
        &mut self,
        organ: &OrganDefinition,
        progress: Option<&LoadProgress>,
    ) -> Result<usize, SampleBankError> {
        // 1. Collect all unloaded physical pipes and their sample jobs in deterministic order.
        struct PipePlan {
            pipe_id: PipeId,
            layers: Vec<LayerPlan>,
        }
        struct LayerPlan {
            layer_index: u8,
            linear_gain: f32,
            pitch_cents: f64,
            attack_jobs: Vec<usize>,
            release_jobs: Vec<usize>,
        }

        let mut seen_pipes = std::collections::HashSet::new();
        let mut pipe_plans: Vec<PipePlan> = Vec::new();
        let mut jobs: Vec<(&SampleRef, bool, usize)> = Vec::new();
        let mut rank_names: Vec<String> = Vec::new();
        let mut rank_job_totals: Vec<usize> = Vec::new();

        for rank in &organ.ranks {
            let r_slot = rank_names.len();
            let mut r_jobs = 0usize;
            for pipe in &rank.pipes {
                let Some(phys) = organ.resolve_physical_pipe(pipe.id) else {
                    continue;
                };
                if phys.is_dummy
                    || self.pipes.contains_key(&phys.id)
                    || !seen_pipes.insert(phys.id)
                {
                    continue;
                }
                let mut layers = Vec::new();
                if !phys.attacks.is_empty() || !phys.releases.is_empty() {
                    let mut attack_jobs = Vec::with_capacity(phys.attacks.len());
                    for sref in &phys.attacks {
                        attack_jobs.push(jobs.len());
                        jobs.push((sref, false, r_slot));
                        r_jobs += 1;
                    }
                    let mut release_jobs = Vec::with_capacity(phys.releases.len());
                    for sref in &phys.releases {
                        release_jobs.push(jobs.len());
                        jobs.push((sref, true, r_slot));
                        r_jobs += 1;
                    }
                    layers.push(LayerPlan {
                        layer_index: 0,
                        linear_gain: phys.layer0_voicing.linear_gain(),
                        pitch_cents: phys.layer0_voicing.total_pitch_cents(),
                        attack_jobs,
                        release_jobs,
                    });
                }
                for extra in &phys.extra_layers {
                    if extra.attacks.is_empty() && extra.releases.is_empty() {
                        continue;
                    }
                    let mut attack_jobs = Vec::with_capacity(extra.attacks.len());
                    for sref in &extra.attacks {
                        attack_jobs.push(jobs.len());
                        jobs.push((sref, false, r_slot));
                        r_jobs += 1;
                    }
                    let mut release_jobs = Vec::with_capacity(extra.releases.len());
                    for sref in &extra.releases {
                        release_jobs.push(jobs.len());
                        jobs.push((sref, true, r_slot));
                        r_jobs += 1;
                    }
                    layers.push(LayerPlan {
                        layer_index: extra.layer_index.min(7),
                        linear_gain: extra.voicing.linear_gain(),
                        pitch_cents: extra.voicing.total_pitch_cents(),
                        attack_jobs,
                        release_jobs,
                    });
                }
                pipe_plans.push(PipePlan {
                    pipe_id: phys.id,
                    layers,
                });
            }
            if r_jobs > 0 {
                rank_names.push(rank.name.clone());
                rank_job_totals.push(r_jobs);
            }
        }

        if jobs.is_empty() {
            return Ok(0);
        }
        if let Some(p) = progress {
            if p.is_cancelled() {
                return Err(SampleBankError::Cancelled);
            }
            p.begin_pipes_phase(rank_names.len(), jobs.len(), 0.04, 0.84);
        }

        // 2. Decode all samples in parallel across worker threads, short-circuiting immediately
        //    on cancellation OR first decode error.
        let base_id = self.samples.len() as u32;
        let policy = self.policy;
        let num_threads = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(4)
            .clamp(1, 8)
            .min(jobs.len());

        let mut results: Vec<Option<Result<LoadedSample, SampleBankError>>> =
            (0..jobs.len()).map(|_| None).collect();
        let rank_remaining: Vec<AtomicUsize> =
            rank_job_totals.iter().map(|&n| AtomicUsize::new(n)).collect();
        let abort_on_err = AtomicBool::new(false);

        std::thread::scope(|scope| {
            let chunk_size = jobs.len().div_ceil(num_threads);
            let mut handles = Vec::with_capacity(num_threads);
            let rank_names_ref = &rank_names;
            let rank_rem_ref = &rank_remaining;
            let abort_ref = &abort_on_err;
            for (t_idx, res_chunk) in results.chunks_mut(chunk_size).enumerate() {
                let start = t_idx * chunk_size;
                let jobs_slice = &jobs[start..start + res_chunk.len()];
                handles.push(scope.spawn(move || {
                    let mut batch_units = 0usize;
                    let mut batch_ranks = 0usize;
                    let mut last_rank: Option<usize> = None;
                    for (local_i, &(sref, is_release, r_slot)) in jobs_slice.iter().enumerate() {
                        if abort_ref.load(Ordering::Acquire)
                            || progress.is_some_and(|p| p.is_cancelled())
                        {
                            res_chunk[local_i] = Some(Err(SampleBankError::Cancelled));
                            return;
                        }
                        let id = SampleId(base_id + (start + local_i) as u32);
                        let decoded = decode_sample_ref(id, sref, is_release, policy);
                        if decoded.is_err() {
                            abort_ref.store(true, Ordering::Release);
                            res_chunk[local_i] = Some(decoded);
                            return;
                        }
                        res_chunk[local_i] = Some(decoded);
                        batch_units += 1;
                        last_rank = Some(r_slot);
                        if rank_rem_ref[r_slot].fetch_sub(1, Ordering::AcqRel) == 1 {
                            batch_ranks += 1;
                        }
                        if (batch_units >= 16 || batch_ranks > 0)
                            && let Some(p) = progress
                        {
                            let rname = last_rank.and_then(|i| rank_names_ref.get(i).map(|s| s.as_str()));
                            p.advance_units(batch_units, "samples", batch_ranks, rname);
                            batch_units = 0;
                            batch_ranks = 0;
                        }
                    }
                    if (batch_units > 0 || batch_ranks > 0)
                        && let Some(p) = progress
                    {
                        let rname = last_rank.and_then(|i| rank_names_ref.get(i).map(|s| s.as_str()));
                        p.advance_units(batch_units, "samples", batch_ranks, rname);
                    }
                }));
            }
            for h in handles {
                let _ = h.join();
            }
        });

        if let Some(p) = progress
            && p.is_cancelled()
        {
            return Err(SampleBankError::Cancelled);
        }

        // Surface real decode error ahead of secondary Cancelled slots from peer threads.
        let mut first_real_err: Option<SampleBankError> = None;
        let mut decoded_samples = Vec::with_capacity(jobs.len());
        for res in results {
            match res {
                Some(Ok(sample)) => decoded_samples.push(sample),
                Some(Err(SampleBankError::Cancelled)) | None => {}
                Some(Err(e)) => {
                    if first_real_err.is_none() {
                        first_real_err = Some(e);
                    }
                }
            }
        }
        if let Some(e) = first_real_err {
            return Err(e);
        }
        if decoded_samples.len() != jobs.len() {
            return Err(SampleBankError::Cancelled);
        }

        // 3. Commit decoded samples in deterministic order.
        let mut job_ids = Vec::with_capacity(jobs.len());
        for sample in decoded_samples {
            let id = sample.id;
            self.total_resident_bytes += sample.samples.len() * size_of::<f32>();
            self.total_full_equivalent_bytes +=
                sample.total_frames * sample.channels as usize * size_of::<f32>();
            self.samples.push(Arc::new(sample));
            job_ids.push(id);
        }
        if let Some(p) = progress {
            p.finish_phase();
        }

        let count = pipe_plans.len();
        for plan in pipe_plans {
            let mut loaded = LoadedPipeSamples::default();
            for lp in plan.layers {
                loaded.layers.push(LoadedPipeLayer {
                    layer_index: lp.layer_index,
                    linear_gain: lp.linear_gain,
                    pitch_cents: lp.pitch_cents,
                    attacks: lp.attack_jobs.into_iter().map(|j| job_ids[j]).collect(),
                    releases: lp.release_jobs.into_iter().map(|j| job_ids[j]).collect(),
                });
            }
            self.pipes.insert(plan.pipe_id, loaded);
        }
        Ok(count)
    }

    fn load_sample_ref(
        &mut self,
        sref: &SampleRef,
        is_release: bool,
    ) -> Result<SampleId, SampleBankError> {
        let id = SampleId(self.samples.len() as u32);
        let sample = decode_sample_ref(id, sref, is_release, self.policy)?;
        self.total_resident_bytes += sample.samples.len() * size_of::<f32>();
        self.total_full_equivalent_bytes +=
            sample.total_frames * sample.channels as usize * size_of::<f32>();
        self.samples.push(Arc::new(sample));
        Ok(id)
    }
}

fn decode_sample_ref(
    id: SampleId,
    sref: &SampleRef,
    is_release: bool,
    policy: LoadPolicy,
) -> Result<LoadedSample, SampleBankError> {
    match policy {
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
                .min(total_frames.saturating_sub(1) as u64) as usize;
            let release_end_frame = sref
                .release_end_frame
                .map(|e| (e as usize).min(total_frames))
                .unwrap_or(total_frames);
            let loop_crossfade_frames =
                ((sref.loop_crossfade_ms.max(0.0) * 0.001) * wav.sample_rate as f32).round()
                    as usize;

            Ok(LoadedSample {
                id,
                sample_rate: wav.sample_rate,
                channels: wav.channels,
                samples: wav.samples,
                resident_start_frame: 0,
                resident_frames: total_frames,
                total_frames,
                disk_source: None,
                loops,
                attack_start_frame: sref
                    .attack_start_frame
                    .unwrap_or(0)
                    .min(total_frames.saturating_sub(1) as u64)
                    as usize,
                cue_point_frame,
                release_end_frame,
                loop_crossfade_frames,
                release_crossfade_ms: sref.release_crossfade_ms,
                max_key_press_time_ms: sref.max_key_press_time_ms,
                max_time_since_last_release_ms: sref.max_time_since_last_release_ms,
                min_velocity: sref.min_velocity,
                is_tremulant: sref.is_tremulant,
                load_release: sref.load_release,
                midi_unity_note: wav.midi_unity_note,
                midi_pitch_fraction_cents: wav.midi_pitch_fraction_cents,
                spectral_sustain: None,
            })
        }
        LoadPolicy::HybridStream {
            attack_preload_ms,
            release_preload_ms,
        } => {
            // Single-open header scan + prefix decode (halves open/stat/close syscalls).
            let mut computed_start = 0usize;
            let mut computed_cue = 0usize;
            let mut computed_rel_end = 0usize;
            let mut computed_loops: Vec<LoopRegion> = Vec::new();
            let mut computed_loop_xf = 0usize;

            let (hdr, samples) = read_wav_header_and_prefix_with(&sref.path, |hdr| {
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
                    .min(total_frames.saturating_sub(1) as u64) as usize;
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
                    let want = preload
                        .max(4096)
                        .min(release_end_frame.saturating_sub(cue_point_frame));
                    (cue_point_frame, want)
                } else {
                    let preload = ((attack_preload_ms as f64 * 0.001) * hdr.sample_rate as f64)
                        .round() as usize;
                    // For looped attacks, pin through loop_end + 64 so sustained notes never hit disk.
                    let loop_need = loops
                        .iter()
                        .map(|lp| (lp.end_inclusive as usize + 64).min(total_frames))
                        .max()
                        .unwrap_or(preload);
                    let want = loop_need.max(preload).min(total_frames);
                    (0usize, want)
                };

                computed_start = start_frame;
                computed_cue = cue_point_frame;
                computed_rel_end = release_end_frame;
                computed_loops = loops;
                computed_loop_xf = loop_crossfade_frames;
                (start_frame, want_frames)
            })
            .map_err(|source| SampleBankError::Wav {
                path: sref.path.display().to_string(),
                source,
            })?;

            let total_frames = hdr.num_frames;
            let ch = hdr.channels.max(1) as usize;
            let resident_frames = samples.len() / ch;
            let target_end = if is_release {
                computed_rel_end
            } else {
                total_frames
            };
            let sample_rate = hdr.sample_rate;
            let channels = hdr.channels;
            let midi_unity_note = hdr.midi_unity_note;
            let midi_pitch_fraction_cents = hdr.midi_pitch_fraction_cents;
            let disk_source = if computed_start + resident_frames < target_end {
                Some(DiskSampleSource {
                    path: sref.path.clone(),
                    header: hdr,
                })
            } else {
                None
            };

            Ok(LoadedSample {
                id,
                sample_rate,
                channels,
                samples,
                resident_start_frame: computed_start,
                resident_frames,
                total_frames,
                disk_source,
                loops: computed_loops,
                attack_start_frame: sref
                    .attack_start_frame
                    .unwrap_or(0)
                    .min(total_frames.saturating_sub(1) as u64)
                    as usize,
                cue_point_frame: computed_cue,
                release_end_frame: computed_rel_end,
                loop_crossfade_frames: computed_loop_xf,
                release_crossfade_ms: sref.release_crossfade_ms,
                max_key_press_time_ms: sref.max_key_press_time_ms,
                max_time_since_last_release_ms: sref.max_time_since_last_release_ms,
                min_velocity: sref.min_velocity,
                is_tremulant: sref.is_tremulant,
                load_release: sref.load_release,
                midi_unity_note,
                midi_pitch_fraction_cents,
                spectral_sustain: None,
            })
        }
    }
}

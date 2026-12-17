# 16 — GrandOrgue sound engine: architecture deep dive and critical assessment

Research note for Schwellwerk. Written from the source, not from documentation.

**Source trees read**

- `~/dev/external/grandorgue` is upstream at v3.17.3, pinned to **`2bdd789c4672dfa61808ef98eb343c0582c515ae`**. It is the **baseline** for everything below. All `file:line` references in sections 2–8 are relative to `src/grandorgue/sound/` in this revision unless prefixed otherwise. The short SHA in source annotations plus the exact-revision links below make line references reproducible.
- `~/dev/projects/grandorgue-rune` is pinned to **`6a0a2cb4238d932c4d3c748ec9bdcc8420b7a55f`** (December 2026; past PR #2759). It contains the in-progress "issue #709" engine refactor: pitch-vibrato tremulant, sinc interpolation, windchest processing chains, enclosure shelf EQ. Section 9 covers it. I cite it explicitly as `[fork]`.

Wherever I say "typical", "estimated" or give a performance or size figure, it is my estimate from reading the code. I did not profile anything.

---

## 1. Summary

GrandOrgue (GO) is a 2006-era MyOrgan engine that has been maintained and cleaned up for twenty years. Its core design is sound and simple:

- **Voices.** One "sampler" (voice) per sounding pipe, plus one per release tail.
- **Storage.** Every sample is fully resident in RAM. Loops are pre-crossfaded into small "end segments", so the playback inner loop never needs a branch or crossfade.
- **Resampling.** Each voice is resampled on the fly with an 8-tap Lanczos-windowed-sinc polyphase table, 8192 phases.
- **Mixing.** Voices are summed per (windchest, audio group) into stereo float buffers. Worker threads pull voices from lock-free lists.
- **Windchest processing.** Tremulant and enclosure act as a single amplitude scalar per windchest, per audio period.
- **Reverb.** One global mono-IR zita-convolver per output channel.
- **Output.** The final mix is hard-clipped at ±1.

Release handling is the clever part:

1. A key-up crossfades the looping voice out and starts a **separate release voice**.
2. Optionally, the release voice's start position is **phase-aligned** to the looping voice by a tiny amplitude/slope lookup table.
3. The release is **detached** from the windchest, so it is immune to tremulant.
4. Its level is **scaled** by a heuristic that depends on how long the key was held.

Key facts:

| Item | Value |
|---|---|
| Channels per sample | max **2** (`GOSoundDefs.h:26`) |
| Max frame size | 2048 (`GOSoundDefs.h:23`) |
| Default sample rate / buffer | 48 kHz / 512 frames (`config/GOConfig.cpp:50-51`), about 10.7 ms |
| Default interpolation | 8-tap polyphase (`config/GOConfig.cpp:52`) |
| Default bit depth | 24-bit, uncompressed |
| Voice pool | 2048 default, `cpus*725` config default (`GOConfig.cpp:639`) |
| Voice management | soft limit at 75% |
| Memory | 100% RAM-resident, no disk streaming |
| Threading | N worker threads (default = all CPUs) at normal priority |
| MIDI timing | buffer-quantised (no sub-buffer scheduling) |

**Where it is weak** (details in section 7):

- Resampler: not band-limited when downsampling, only 8 taps.
- Release alignment: crude (2×32 table, first match, summed channels).
- Tremulant and enclosure: amplitude-only, one scalar per windchest per period, with no pitch modulation or frequency-dependent attenuation in upstream.
- Reverb: dual-mono and global.
- Bit-depth reduction: truncation without dither.
- Output: hard-clip, no limiter.
- No multi-microphone or surround sample support (2 channels per sample).
- Polyphony: the pool is exhausted silently; the "managed polyphony" step audibly truncates tails.
- RT hygiene: mutexes and condition variables in the audio callback, `rand()` in worker threads, no real-time scheduling or mlock.
- Latency: one extra period, plus jitter.
- Usability: ODF-bound, with a huge cache file and long load times.

None of this is fatal. It gives a clear list of where 10× is available, and a clear list of what the engine got right.

---

## 2. Data model and loading

### 2.1 Object hierarchy

```
GOOrganModel
 ├─ GOWindchest[]     (1-indexed in ODF; enclosures + tremulant ids attached)  model/GOWindchest.cpp
 ├─ GOTremulant[]     (Synth = generated, Wave = sample-based)                 model/GOTremulant.cpp
 ├─ GOEnclosure[]     (MIDI value → attenuation)                               model/GOEnclosure.cpp
 ├─ GORank[] → GOSoundingPipe[]   (one pipe per key per rank)                  model/GOSoundingPipe.cpp
 │     └─ GOSoundProviderWave : GOSoundProvider                                sound/providers/
 │            ├─ vector<GOSoundAudioSection*>  m_Attack  + AttackSelector[]
 │            └─ vector<GOSoundAudioSection*>  m_Release + ReleaseSelector[]
 └─ pipe config tree (GOPipeConfigNode: organ → rank → pipe overrides for gain, tuning, delay, audio group, bits, compress, loop-load…)
```

- A pipe is **one key of one rank**: one wave file plus optional extra attacks, loops and releases (`model/GOSoundingPipe.cpp:96-144`).
- There is **no per-voice instance model beyond "one at a time"**. `m_Instances` is incremented only if it was 0 (`GOSoundingPipe.cpp:347-363`). A re-strike while the previous note is still held is ignored. A re-strike during release is allowed, because the loop voice was handed to the release machinery.
- Stop → rank → pipe → manual/coupler wiring lives in `GOOrganModel`, `GOManual`, `GOStop` and `GOCoupler`, and is out of scope here.

### 2.2 ODF sample metadata

Per pipe, the ODF can declare (`GOSoundingPipe.cpp:96-144`):

- **Attacks:** `AttackCount` and `AttackNNN`, each with:
  - `AttackVelocity`: minimum velocity at which this attack is eligible.
  - `MaxTimeSinceLastRelease`: used for "repetition" attacks.
  - `IsTremulant`: tri-state, selecting a wave-tremulant variant.
  - `Loop###Start` / `Loop###End`, `LoopCrossfadeLength`.
  - `AttackStart`, `CuePoint`, `ReleaseEnd`, `ReleaseCrossfadeLength`, `LoadRelease`.
- **Releases:** `ReleaseCount` and `ReleaseNNN`, each with `MaxKeyPressTime`, `IsTremulant`, `CuePoint`, `ReleaseEnd`, `ReleaseCrossfadeLength`.
- **Pitch:** a MIDI note and pitch fraction, read from the WAV `smpl` chunk or overridden in the ODF.
- **Loops and release marker:** loops come from the WAV `smpl` chunk (`GOWave::GetLoop`). The release marker comes from the WAV `cue` chunk (`wave.GetReleaseMarkerPosition`).

Selection rules:

- **Attacks** are chosen by velocity and time since the last release.
- **Releases** are chosen by how long the key was held, plus tremulant state.
- **Alternatives** are chosen at random: `GOSoundProvider.cpp:192-243` start the scan at `rand() % N`, so equal-qualified candidates are picked uniformly.

### 2.3 Loading pipeline

- **Reading.** `GOSoundProviderWave::LoadFromOneFile` (`providers/GOSoundProviderWave.cpp:201-317`):
  - Reads the whole WAV and converts it to ≤24-bit fixed point.
  - Supported source formats: 8, 12, 16, 20, 24-bit, and IEEE float, which `core/GOWave.cpp:413` converts as `float * 2^23` to 24-bit.
  - Splits the file into an attack section (with loops) and an optional release section, at the cue marker.
  - Is run by `LoadConcurrency` threads (`GOOrganController.cpp:537`).
- **Selective loading.** `LoadFromMultipleFiles` (`GOSoundProviderWave.cpp:319-472`) implements the "AttackLoad / LoopLoad / ReleaseLoad" options. These choose "first attack only", "shortest/longest/all loops", and "only the longest release per tremulant state". They exist to save RAM and load time, at the expense of fidelity.
- **Memory pool.** `GOMemoryPool` (`core/GOMemoryPool.cpp`):
  - Serves "final" allocations from one growing region (`PoolAlloc`).
  - Never frees individually: `Free` of a pool pointer just erases it from `m_PoolAllocs`.
  - Honours a user memory limit (`Alloc`, line 52).
- **Cache.** After a first load, the organ's decoded data (all `GOSoundAudioSection`s) is written to a cache file:
  - The header is `GRANDORGUE_CACHE_MAGIC`. An uncompressed cache is `mmap`ed (`GOMemoryPool::SetCacheFile`). A zlib-compressed cache is not mappable and is read into RAM (`loader/cache/GOCache.cpp:21-60`).
  - `GOCache::ReadBlock` hands out pointers into the mmap (`GOMemoryPool::GetCacheData`), touching every page.
  - A hash of all relevant settings (`GOSoundingPipe::UpdateHash`, lines ~190-229) invalidates the cache when anything changes.
- **Residency.**
  - **No streaming.** The data is fully resident.
  - `GOSoundTouchTask` (`tasks/GOSoundTouchTask.cpp`) is a TOUCH-priority task that walks the pool or mapping, touching one byte per page (`GOMemoryPool::TouchMemory`, lines 422-437). Its purpose is to keep pages from being swapped out.
  - There is no `mlock`.

### 2.4 Sample sections: `GOSoundAudioSection`

A section is one contiguous PCM block with these parts (`playing/GOSoundAudioSection.h`):

- **Main data** `m_data`: interleaved 1 or 2 channels, stored as 8/16/24-bit integers (or compressed). `m_SampleFracBits = bits-1`, so `GetNormGain()` returns `2^-(bits-1)`.
- **Start segments** `m_StartSegments[]`:
  - Index 0 is the start of the sample. Index *i* ≥ 1 is the start of loop *i*.
  - Each stores `start_offset` and a `GOSoundCompressionCache` (decoder state snapshot) so a compressed stream can jump into the middle.
- **End segments** `m_EndSegments[]` (`GOSoundAudioSection.cpp:348-449`):
  - One per loop. Always stored **uncompressed**.
  - Holds the last samples of the loop. Before them it holds the crossfade transition, and **after `end_pos` it holds a copy of the loop start** (looped to a fixed length).
  - Its purpose is to give the resampler's 8-point window valid read-ahead data across the loop seam, and to carry the pre-baked crossfade.
  - `next_start_segment_index = i + 1` tells the stream where to continue.

Loop crossfade: `DoCrossfade` (`GOSoundAudioSection.cpp:289-309`).
- The last `fade_len` samples before the loop end, in the end segment, are mixed with the `fade_len` samples *before* the loop start. The weight is a half-cosine (equal-gain, `0.5·(cos(π(pos+½)/N)+1)`).
- A crossfade longer than the loop, or a start offset below `fade_len`, discards the loop with a warning (lines 372-380).
- A **short-loop** path (< 256 samples, `SHORT_LOOP_LENGTH`) replicates the loop into the end segment several times to reach ≥ 256 + read-ahead samples. That way a very short loop does not make the stream hop segments every few samples (lines 385-399).

No-loop (percussive/one-shot) path (lines 454-484): the end segment is the last 8 samples followed by zeros, with `next_start_segment_index = -1`. When the stream reaches it, it fills silence and returns `false` (end of sample).

The main blob after the last loop end is dropped (`total_alloc_samples = min_reqd_samples`, lines 451-453). The blob after the loop is never needed, because the end segment supplies the tail.

### 2.5 Compression (optional)

`GOSoundAudioSection::Compress` (`GOSoundAudioSection.cpp:505-562`) with `GOSoundCompressionCache` (`playing/GOSoundCompressionCache.h`):

- **Predictor:** second-order extrapolation `pred = prev + (prev − last)/2` (`DecompressionStep`, line 115). Each channel is independent, not mid/side.
- **Residual coding:** a self-describing 1–4 byte variable-length code (`writeCompressed8` is used for sections ≤16 bit, `writeCompressed16` for >16 bit), using the low 1–3 bits of the first byte as the length tag.
- **Abort rule:** the compressor gives up if the output would exceed the input (line 544).
- **Decoding** is strictly sequential. Random access is only through the saved decoder snapshots at each start segment, and `DecompressTo` rewinds to 0 if you ask for a position behind the cursor (`GOSoundCompressionCache.h:125-128`).
- **Default:** off. `LosslessCompression` defaults to `false` (`GOConfig.cpp:314`). The cache file can be zlib-compressed separately (`CompressCache`), but this only saves disk, not RAM.
- **Playback cost:** a compressed voice uses a ring read-ahead window, because the 8-tap polyphase needs 8 contiguous samples (`StreamCacheReadAheadWindow`, `playing/GOSoundStream.cpp:60-113`). Linear mode uses a 2-sample sliding window.
- **Estimated gain:** 20–40% on typical 24-bit organ samples. The predictor is weak (1.5, −0.5 coefficients, no adaptation) and the residual of noisy audio is large.

Bit-depth reduction (the "BitsPerSample" setting, default 24) is separate. It is done in `GOWave::ReadSamples` as an arithmetic right-shift (`core/GOWave.cpp:429-476`): plain truncation, no dither, no noise shaping.

### 2.6 Providers and the tremulant synthesizer

- `GOSoundProviderWave` (above) is the normal provider.
- `GOSoundProviderSynthedTrem::Create` (`providers/GOSoundProviderSynthedTrem.cpp:25-127`) builds a "Synth" tremulant as a **sample**. It is a 44.1 kHz, 16-bit, mono sine wave with attack, loop and release sections, which is fed through the normal sampler machinery. Its amplitude (`AmpModDepth`) is stored in the sample.
- The tremulant's output is read back as a **windchest volume multiplier** (§4.4), not mixed into audio.

---

## 3. The sampler: playing one voice

### 3.1 Per-voice state (`playing/GOSoundSampler.h`)

```cpp
struct GOSoundSampler {
  GOSoundSampler *next;                  // intrusive lock-free list link
  const GOSoundProvider *p_SoundProvider;
  int m_SamplerTaskId;                   // >=0 windchest, <0 tremulant, 0 = detached release
  GOSoundWindchestTask *p_WindchestTask;
  unsigned m_AudioGroupId;
  GOSoundStream stream;                  // section pointer, resampling position, decoder state, 128-byte read-ahead ring
  GOSoundFader fader;
  GOSoundFilter::FilterState toneBalanceFilterState;  // one-pole LP/HP
  uint64_t time; unsigned velocity, delay;
  volatile unsigned long stop, new_attack;   // "event at time T" flags set by MIDI thread
  GOBool3 m_WaveTremulantStateFor;
  bool is_release; unsigned drop_counter;
};
```

- The pool (`playing/GOSoundSamplerPool.cpp`) pre-allocates `usageLimit` samplers and hands them out through a lock-free list. `GetSampler` **memsets the whole struct** (line ~58).
- When the pool is exhausted, `GetSampler` returns `NULL` and the note is **silently not played** (`GOSoundOrganEngine.cpp:447-472` just leaves `sampler` null).
- Pool capacity: `m_SamplerPool.SetUsageLimit(2048)` (`GOSoundOrganEngine.cpp:52`), overridden by the `PolyphonyLimit` setting, whose default is `cpus * 725` (`GOConfig.cpp:639`).

### 3.2 `GOSoundStream`: reading, looping, resampling

`playing/GOSoundStream.{h,cpp}`:

- The stream holds `ptr` (main data), `end_ptr` (a *virtual* pointer: the end blob address minus `transition_offset`, so the same sample index works for both blobs), `transition_position`, `end_pos`, `m_NextStartSegmentIndex`, a `ResamplingPosition` (integer index plus 13-bit fraction plus increment), the compression cache and a ring read-ahead buffer.
- **Decoder selection:** `getDecodeBlockFunction` (lines 128-259) returns one of **~24 template instantiations**: {linear, polyphase} × {raw, compressed} × {1, 2 channels} × {8/16/24 bit or 16/24 compressed}. The function is stored as a pointer-to-member, called once per voice per period.
- **`ReadBlock`** (lines 351-411) is a small state machine run for `n_blocks` frames:
  1. `currSrcOffset < end_pos`:
     - if before `transition_position`, decode from the main blob;
     - otherwise from the end blob, up to `end_pos`.
     - The number of target samples is computed with `AvailableTargetSamples`, so the inner loop is branch-free.
  2. Otherwise, if `m_NextStartSegmentIndex ≥ 0`:
     - `GoToStartSegment` sets the stream up at the loop start plus `overflowOffset`. That overflow is the fractional-sample overrun, so loop timing is exact, not quantized to whole samples.
     - It also picks the *next* end segment with `PickEndSegment` (line 205), which is **`rand()`-based**, so a multi-loop pipe randomly chains its loops.
  3. Otherwise, zeros are written and `false` is returned (the voice ends).
- **Resampler** (`GOSoundResample.{h,cpp}`):
  - **Position:** 32-bit integer + `UPSAMPLE_BITS=13` fraction (8192 steps), advanced by `m_fraction += inc` per output sample (`Inc()`, lines 66-72 of the header region). The increment is `roundf(factor · 8192)`, so pitch is quantized to ±0.1 cent at unity ratio (`Init`, lines 34-40).
  - **Linear:** coefficient table `[8192][2]`.
  - **Polyphase** (default): `[8192][8]` float table (256 KB), built by `create_nyquist_filter` (`GOSoundResample.cpp:73-83`) — a plain `sinc(x/8192·π)` over 8 taps × 8192 phases — then multiplied by a Lanczos window (lines 66-71).
    - The table is **nearest-phase**: the 13-bit fraction indexes the row directly, with no interpolation between rows.
    - The sinc cutoff is **fixed at the source Nyquist** and is not scaled for the resampling ratio.
  - **Inner loop** (`ScalarProductionResampler::ResampleBlock`, header lines ~245-270): per output frame, for each of the 2 output channels, `Seek(index, ch)` then `Σ coef[j]·sample[j]` for *nPoints*. A mono source is computed once and duplicated.
  - The inner loop is **scalar, with a table gather per frame**. The compiler may auto-vectorize the 8-point dot product, but nothing is arranged for that.

### 3.3 Fader (`playing/GOSoundFader.cpp`)

- Total volume = `target(gain·norm) × velocityVolume × external(windchest·tremulant·enclosure)`.
- **Increasing:** a linear ramp from 0 to target over N frames (`Setup`, lines 12-26). It is used for the crossfade-in of a new attack.
- **Decreasing:** a linear ramp to 0 (`StartDecreasingVolume`, `GOSoundFader.h:73-90`). It is used for the crossfade-out of the loop voice at release, for the "ReleaseTail" limit, and for polyphony shedding.
- **External volume:** the target is applied as a per-buffer linear ramp. Per-buffer, the external-volume delta is `(target − last)·max(nFrames,1024)/1024` (lines 91-96), so a change takes about 1024 frames to complete.
- Every ramp is **linear in amplitude**, not exponential.
- The fader multiplies the temp buffer in place (lines 100-121).

### 3.4 Tone balance filter (`playing/GOSoundFilter.cpp`, `GOSoundToneBalanceFilter.cpp`)

A per-pipe one-pole filter. The `ToneBalance` value runs from −99 to +99:

- Negative values give a LPF whose frequency falls from 16 kHz down to 20 Hz.
- Positive values give an HPF from 20 Hz up to 16 kHz.

The state is per sampler. It is a bilinear first-order design (`GOSoundFilter.cpp:22-50`). It is applied after the fader, per voice, on a 6 dB/octave slope.

### 3.5 Voice life cycle (`GOSoundOrganEngine.cpp`)

**Key-down** (`CreateTaskSample`, lines 426-475):
1. `GetAttack(velocity, ms-since-last-release)` chooses the section.
2. A sampler is taken from the pool.
3. The stream is initialised with `factor = random(±1 cent) · pipe tuning / sampleRate`.
   - `GetRandomFactor` (lines 256-263) draws ±1 cent per note. It is a per-note constant, not a drift.
   - Pitch is therefore a pure playback-rate change, and the **source sample rate is converted in the same filter** (`sampleRateAdjustment * pSection->GetSampleRate()`, `GOSoundStream.cpp:322`).
4. The fader is set to `gain · NormGain` with `velocityVolume`.
5. `time = m_CurrentTime + delay`: the sampler starts playing at the first period after its start time. The start time is quantized to the period; there are no sub-buffer offsets.

**Key-up** (`StopSample`, lines 670-684): sets `handle->stop = currentTime + delay`. The *audio thread* notices this in `ProcessSampler` (lines 323-328) and hands the sampler to the release task. `GOSoundReleaseTask::Run` → `ProcessRelease` → `CreateReleaseSampler` (lines 522-668):

1. `GetRelease(tremState, ms-held)` picks the release section. The shortest sufficient `max_playback_time` wins, with random tie-break.
2. The loop voice's fader starts a linear fade-out over `crossFadeSamples`. That length is `ReleaseCrossfadeLength` from the ODF, or a pitch-based default (see below).
3. A **new sampler** is created for the release:
   - It is placed on windchest **0**, the "detached release" windchest (`DETACHED_RELEASE_TASK_ID`, line 656). This windchest has no enclosure and no tremulant.
   - Its gain is the sampler gain **times the windchest volume sampled at that moment** (lines 563-569). A later swell move does not change a tail that has already started.
4. **Scaled release** (`m_ScaledReleases`, lines 570-622, with hard-coded constants):
   - Attack-duration model: 50 ms above MIDI 96, 500 ms below MIDI 24, linear in between. The comment says "800 ms below 24". The code uses 500 − (key − 24)·6.25-style interpolation, so code and comment disagree.
   - If the key was held shorter than that, the tail gain is scaled by `0.2 + 0.8·(2t − t²)`, with t the fraction of the attack elapsed.
   - If held shorter than `time_to_full_reverb` (100–350 ms, derived from the release length), the tail receives a linear decay of length `time_to_full_reverb + 6000·time/time_to_full_reverb` ms.
   - The result is a linear fade (not exponential) applied to the whole release tail.
5. **Release alignment** (lines 639-650): if the section has an alignment table and the option is enabled, the release stream is started at an aligned position, using `InitAlignedStream` (see §3.6). Otherwise `InitStream` starts at index 0 with the section's own marker.
6. The pitch-based default crossfade is `get_fader_length(midiKey)` (`GOSoundProviderWave.cpp:195-199`): 184 ms below MIDI 42, falling linearly to 6 ms above MIDI 86.

**Attack switching** (`SwitchToAnotherAttack`, lines 477-520): used for wave-tremulant on/off. The old sampler is copied to a new one that fades out. The old object restarts with the new attack section, phase-aligned (`InitAlignedStream`), fading in over the pitch-based crossfade length.

**Polyphony management** (`ProcessSampler`, lines 293-300):
- If `m_PolyphonyLimiting` and used samplers ≥ `softLimit = 0.75 × pool`, **any release voice older than 172·16 samples (~62 ms at 44.1 kHz, ~57 ms at 48 kHz)** is faded linearly over 370 ms (`MsToSamples(370)`).
- Voices are dropped hard if `drop_counter > 1`. `drop_counter` is incremented by the group task when it notices old releases while `m_Stop` is set (§5, `GOSoundGroupTask.cpp:43-48`: `time + 2000 < now`, i.e. older than 2000 *samples*, ~42 ms).
- This is a shedding policy keyed on voice **age**, not **audibility**.

### 3.6 Release alignment (`playing/GOSoundReleaseAlignTable.cpp`)

The idea: when the release voice starts, its first sample should continue the waveform that the loop voice was producing. The table maps (*slope bin*, *amplitude bin*) → position in the release section.

- **Table dimensions:** `PHASE_ALIGN_DERIVATIVES = 2` × `PHASE_ALIGN_AMPLITUDES = 32` = **64 entries per release section** (`GOSoundReleaseAlignTable.h:16-18`). The slope axis has just two bins, i.e. the sign of the derivative.
- **Build** (`ComputeTable`, lines 53-175):
  - The first `sample_rate / 20 Hz` frames (≈ 50 ms; the lowest pipe is assumed to be ≥ 20 Hz) of the release section, starting at the release start segment, are scanned.
  - Channels are **summed to mono** (line 92-98).
  - The bins use `max_amplitude` and `max_derivative` taken as the maximum over the release *and* all of the pipe's attack sections (`SetupStreamAlignment`, `GOSoundAudioSection.cpp:564-595`).
  - Each bin records the **first** index it is seen at. Empty bins are filled from the nearest neighbour (lines 145-174).
  - If the section is shorter than the search window, or `required_search_len < 64·2`, no table is built.
- **Lookup** (`GetPositionFor`, lines 177-215): takes `history[2][ch]`, the last two output frames of the existing stream *before resampling*, sums channels, derives slope and amplitude, and indexes the table.
- **`GetHistory`** (`GOSoundStream.cpp:413-439`) reads those two frames from the current segment. **When the voice is in the end segment, line 424 indexes `end_ptr` with `pos − transition_position + i`**, but `end_ptr` is already offset by `transition_offset` (`GOSoundAudioSection.cpp:410`), so the read lands at the wrong place. The fork's commit "Fixed loop transitions, loop crossfade bounds and release alignment" (#2715) rewrote `GetHistory` to avoid this `[fork] playing/GOSoundStream.cpp:435-452`. I believe this was a real upstream bug, but did not run it.
- `InitAlignedStream` (lines 326-349) also **inherits the resampling fraction and increment** of the playing stream, `m_ResamplingPos.Init(factor, startOffset, &old)`, so both voices keep the same sub-sample phase and pitch.

What it does **not** do:
- It uses no phase information of the harmonics (only amplitude and the sign of the slope).
- It does no cross-correlation search.
- It takes the first match, not the best match.
- It does not look at the stereo channels separately.

For harmonically rich pipes (reeds, mixtures) a wrong alignment is audible as a click or a comb-filter dip over the first ~100 ms of the tail.

---

## 4. Windchests, tremulants, enclosures, audio groups, mixing

### 4.1 Task graph

`GOSoundOrganEngine::Setup` (lines 219-239) builds the tasks:

```
GOSoundTremulantTask[n]     priority  TREMULANT  10   (cost 0, no repeat)
GOSoundWindchestTask[1+W]   priority  WINDCHEST  20   (index 0 = detached releases)
GOSoundGroupTask[G]         priority  AUDIOGROUP 50   (cost = #samplers, repeated ReleaseConcurrency times)
GOSoundOutputTask[1+D]      priority  AUDIOOUTPUT 100 (index 0 = downmix/recorder)
GOSoundReleaseTask          priority  RELEASE    160  (repeated)
GOSoundTouchTask            priority  TOUCH      700
```

(Numbers from `GOSoundTask.h` and CLAUDE.md of the fork.)

- Samplers are routed: `PassSampler` (lines 265-272) adds a windchest-bound sampler to its **audio group task**. A tremulant sampler goes to its tremulant task.
- Per (windchest, audio group) there is no separate task in upstream. All windchests share one task list per audio group, and the windchest volume is read per sampler (`GOSoundGroupTask.cpp:50-55`: `windchest->GetVolume()` gives a single float). The fork introduces `GOSoundWindchestGroupTaskGrid` (a task per windchest × group pair) so that a windchest can have its own processing chain.

### 4.2 Windchest volume

`GOSoundWindchestTask::Run` (`tasks/GOSoundWindchestTask.cpp:37-52`):

```
volume = engineGain                       (10^(volumeDb/20), default −15 dB)
if windchest: volume *= windchest->GetVolume()        // product of its enclosures' attenuations
              for each tremulant: volume *= tremTask->GetVolume()
```

The `GOWindchest::UpdateVolume` product of `GOEnclosure::GetAttenuation()`, which is **linear in MIDI value**: `(value·(100−min) + 127·min) / 12700`, i.e. a linear amplitude law from `min%` to 100% (`model/GOEnclosure.cpp:86-90`). This is not perceptually or physically shaped.

The detached-release windchest (`p_windchest == NULL`) gets only the engine gain.

### 4.3 Audio groups and outputs

- **Audio groups** are named buses (config `m_AudioGroups`, `GOConfig.h:59`). A pipe's group comes from its config node (`GOSoundingPipe::UpdateAudioGroup`).
- Each group task renders **stereo** (`GOSoundBufferTaskBase(2, …)`, `GOSoundGroupTask.cpp:10`).
- `GOSoundOutputTask` (`tasks/GOSoundOutputTask.cpp:38-93`) mixes groups to device channels with a scale-factor matrix. Each device channel has, per group, a left and a right gain in dB (valid −120…+40, else muted, `GOSoundOrganEngine.cpp:106-110`).
- This is a **linear matrix mixer**. No delay, no EQ, no per-group effects, and nothing is nonlinear.
- Task 0 is a stereo downmix used by the recorder and by "meters".

### 4.4 Tremulant

**Upstream mechanism** (`tasks/GOSoundTremulantTask.cpp:30-60`, `GOSoundProviderSynthedTrem`):

1. Each tremulant is a *sampler* running through the normal stream/fader path (§2.6). It is routed to a tremulant task rather than an audio group.
2. The task fills a stereo buffer with zeros, writes `1.0` into the very last sample (`output_buffer[2·N − 1] = 1.0`, line 55 in the file), adds the tremulant sampler output, and takes **the last sample of the buffer** as the multiplier (`m_Volume = output_buffer[2·N−1]`, line 65).
3. Every windchest that lists that tremulant multiplies its volume by that one number (`GOSoundWindchestTask.cpp:37-52`).
4. The number is applied across the next buffer by the fader's linear ramp (§3.3).

Consequences:
- **Amplitude modulation only.** There is no pitch (Doppler) modulation in upstream. Real tremulants (a bellows-driven pressure wave) modulate pitch and amplitude, with a depth that differs per pipe.
- **One value per period.** The modulation is sampled at the buffer rate: 94 Hz at 512 frames / 48 kHz. Linear interpolation across each period is adequate for a 3–7 Hz tremulant, but the code relies on that.
- **Identical modulation for every pipe on the windchest.** No per-pipe depth or phase variation.
- **Wave tremulant** (`IsTremulant` attack/release variants): the *recorded* tremulated samples are used instead. This is the highest-quality path and has to be authored into the sample set, which doubles the memory. `GOSoundingPipe::SetWaveTremulant` triggers `SwitchSample` → `SwitchToAnotherAttack` when the tremulant engages (lines 333-343).
- The synthesized sine is **44.1 kHz / 16-bit** (`GOSoundProviderSynthedTrem.cpp:38`, `SF_SIGNEDSHORT_16`).
- Release samples never see the tremulant (they are detached), so the tail of a held note stops tremulating at key-up, abruptly, over the crossfade length.

### 4.5 Reverb

`reverb/GOSoundReverb.cpp:30-170`. It is a **zita-convolver** `Convproc` per output channel, wrapped in `GOSoundOutputTask::Run` (line 68 of `GOSoundOutputTask.cpp`).

- The **same mono impulse response** (one WAV channel, `config.channel`) is loaded for every output channel (lines 112-142). There is no stereo or multichannel IR, so left and right are decorrelated only by their dry content. This is **dual-mono** reverb.
- `ReverbDirect` adds a delta for the direct signal (line 135). `ReverbDelay`, `ReverbGain`, `ReverbStartOffset` and `ReverbLen` trim/scale the IR.
- The IR is resampled once to the session rate by the same polyphase kernel (`NewResampledMono`).
- The partition scheme follows `samplesPerBuffer`. `OPT_LATE_CONTIN` stops the convolver from shutting itself off under overload (line 52; `GOSoundReverb.cpp`).
- The reverb is **global**: it runs *after* all groups are summed (`GOSoundOutputTask.cpp:68`), so it cannot be switched per division or windchest, and a close-mic dry plus a rear-mic wet signal cannot be balanced independently except by using separate audio groups mapped to separate devices.
- There is also a hand-written partitioned convolver (`GOSoundReverbEngine` / `GOSoundReverbPartition`, FFTW-based). It is the **older code path**, not wired in (`GOSoundReverb` uses `Convproc`). It is dead weight.

### 4.6 Mixing and output stage

`GOSoundOutputTask::Run`:
- Zero the buffer, accumulate groups with matrix factors, run reverb, then **hard-clamp to [−1, +1]** (lines 74-90 of `GOSoundOutputTask.cpp`, `std::clamp`). Peak per channel is recorded for the meter.
- There is no limiter, soft clipping, dither or noise shaping. Float → device format conversion is done in the port code.

---

## 5. Scheduling, threading, latency

### 5.1 Threads

- `GOSoundSystem::StartThreads` (`GOSoundSystem.cpp:46-57`) creates `Concurrency` workers. The default is **all CPUs** (`GOConfig.cpp:636-638`).
- They are ordinary `GOThread`s. No real-time priority, CPU pinning or `mlock` appears anywhere under `sound/` or `core/threading` (I grepped for `SCHED_`, `priority`, `mlock`).
- `GOSoundThread::Entry` (`scheduler/GOSoundThread.cpp:23-52`): loop `GetNextGroup()` → `task->Run(this)`; when out of work, sleep on a condition variable until `Wakeup()`.

### 5.2 Scheduler

`scheduler/GOSoundScheduler.cpp`:
- `m_Work` is the list of tasks. `Update()` (lines 34-48) sorts them (`SortList` is a quirky O(n²) bubble/insertion hybrid; `CompareItem` puts higher group number first, with ties by lower cost) and **builds `m_Tasks`, repeating each repeatable group `m_RepeatCount` times** (`ReleaseConcurrency`).
- Threads claim work with one `fetch_add` on `m_NextItem` (lines 125-137).
- Because each group task appears several times in the list, several threads can enter the same group concurrently.

### 5.3 Parallelism inside a group task

`GOSoundGroupTask::Run` (`tasks/GOSoundGroupTask.cpp:75-125`):
- The first thread does `m_Active.Move()` / `m_Release.Move()` — merging the "put" list into the "get" list. After that, `Get()` is a CAS pop.
- **ABA safety comes from the two-list design:** a popped sampler is re-`Put` into the *other* list, so it cannot re-enter the "get" list until the next `Move`. The CAS-pop is therefore safe by construction.
- **Each thread processes samplers into its own thread-local `localBuffer`** (a stack VLA, `GO_DECLARE_LOCAL_SOUND_BUFFER`). It then locks the group mutex (try-lock) and copies (first finisher) or adds (the others) its result.
- The last thread signals `m_Condition.Broadcast()`.
- Parallel granularity is the **sampler**, so load balances well. Cost is one buffer-accumulate per thread per group, plus a mutex acquire.

### 5.4 Period life cycle, and why latency is what it is

`GOSoundSystem::AudioCallback` (lines 330-390):
1. The callback waits on `device.condition` while `device.wait` is set (a mutex plus condition variable inside the audio callback).
2. `GetAudioOutput` → `GOSoundOutputTask::Finish(isLast)`: it runs *any not-yet-done task on the callback thread itself* and waits for the worker threads' group tasks.
3. The output buffer is copied. When all devices have fetched, `NextPeriod()` runs: `m_Scheduler.Exec()` (calls `Exec()` on every task, i.e. "finish pending work"), `m_CurrentTime += samplesPerBuffer`, meter publication, then `m_Scheduler.Reset()` re-arms the tasks and the worker threads are woken.

So **the workers compute the *next* period's buffer during the current period.** The audio callback only collects it. The result: a note triggered by MIDI between two callbacks is picked up when `ProcessSampler` runs for the next period (sampler `time ≤ m_CurrentTime`), so it sounds at the end of the following callback. Added latency from GO's internal pipeline is therefore one period plus 0–1 period of jitter, on top of the driver/hardware buffering.

- `GOSoundPort::SetActualLatency` (`ports/GOSoundPort.cpp:42-47`) reports at least one period, plus one more if under two periods. That matches this model.
- Default 512 frames @ 48 kHz = 10.67 ms per period → typical key-to-sound ≈ 11–32 ms *before* hardware latency.

**MIDI timestamps are not used.** `GOMidiEvent` carries a `GOTime` (`midi/events/GOMidiEvent.h:55`), but `GOSoundingPipe::VelocityChanged` → `StartPipeSample` creates the sampler with `start_time = m_CurrentTime + delay_samples` (`CreateTaskSample`, lines 435-437). Events have **no sub-buffer position**. Two notes that arrive 3 ms apart in a chord sound simultaneously, and a fast trill is quantized to the period.

### 5.5 Output ports

`ports/`: PortAudio, RtAudio (ALSA, JACK, ASIO, CoreAudio, WASAPI) and native JACK. `GOSoundSystem::OpenSoundSystem` requires `samplesPerBuffer ≤ 2048` (`MAX_FRAME_SIZE`). If the driver changes the buffer size under it, the system logs an error and outputs silence (`GOSoundSystem.cpp:344-351`).

---

## 6. MIDI handling (brief)

- `midi/GOMidiSystem` is the central hub. Input arrives from RtMidi or JACK MIDI into `GOMidiListener` threads. `GOMidiReceiver` objects (per stop, manual, coupler, etc.) match patterns and call model methods **directly on the MIDI thread**, which ends in `GOSoundingPipe::VelocityChanged`.
- Velocity: attack selection uses `min_attack_velocity` (`GOSoundProvider.cpp:192-218`). Gain uses a linear interpolation `min + v·(max−min)/127` (`SetVelocityParameter`, `GetVelocityVolume`, lines 178-190). `UpdateVelocity` (engine, lines 701-714) changes it mid-note (aftertouch-like, for coupled keys). Release velocity is ignored.
- The sound engine is mutated from the MIDI thread through atomics and lock-free lists (`stop`/`new_attack` are `volatile unsigned long`, not atomics, `GOSoundSampler.h:32-33`). Races are tolerated by design, with comments (`UpdateVelocity`, lines 701-714: "concurrent update is acceptable").
- A MIDI player and recorder exist (`GOMidiPlayer`, `GOMidiRecorder`) and are out of scope.

---

## 7. Critical assessment: weaknesses

Numbered by impact. "SQ" = sound quality, "PERF" = performance, "UX" = usability, "RT" = real-time robustness.

### SQ-1. The resampler is not band-limited, and is only 8 taps
`playing/GOSoundResample.cpp:73-103`, `GOSoundResample.h` (`POLYPHASE_POINTS = 8`).
- The kernel is a fixed 8-tap Lanczos-windowed sinc with cutoff at the **source** Nyquist. It is never scaled for the ratio. When a voice is played faster than its native rate (e.g. 96 kHz samples at a 48 kHz session, or pitch-up retuning), content above the *output* Nyquist is **aliased**, not filtered.
- An 8-tap window gives a gentle roll-off starting at roughly half Nyquist and limited stopband rejection (my estimate: on the order of 50–60 dB). That is below 24-bit sample resolution. Since **every pipe is resampled** (tuning is almost never exactly ratio 1.0, because the pitch correction is applied through the playback ratio), every pipe's top octave is shaped by this kernel at its own fractional phase. The result is phase-dependent HF droop and a slight timbre difference between pipes.
- The table is **nearest-phase** (`m_PolyphaseCoefs[fraction]`, 13-bit), without interpolation between phases. The phase error is ≤ 1/16384 sample, which is equivalent to roughly −85 dB at 10 kHz at 48 kHz. That is fine for 16 bits, but is a noise floor above 24-bit ideals.
- The fork's answer is a 96-point Kaiser sinc in several cutoff banks (`[fork] dsp-kernels/GOSoundResample.h:44`, `.cpp:97-165`). That is proof the upstream kernel was recognised as limiting.

### SQ-2. Release alignment is crude and, upstream, partly buggy
`playing/GOSoundReleaseAlignTable.cpp`, `playing/GOSoundStream.cpp:413-439`.
- 2 slope bins × 32 amplitude bins; a first-hit table over only 50 ms; channels summed; the full-scale reference is shared across all of a pipe's sections (lines 576-585 of `GOSoundAudioSection.cpp`), so a quiet release gets coarse amplitude bins.
- `GetHistory` index bug at `GOSoundStream.cpp:424` (§3.6).
- Alignment only matches **instantaneous value and slope sign**, not the phase of each partial. For a pipe with strong harmonics, two waveforms can have identical (value, slope sign) at different phase relationships. An audible click or dip results.
- `ReleaseAlignmentEnabled` is a boolean in the engine, `m_ReleaseAlignmentEnabled(true)` in the constructor (`GOSoundOrganEngine.cpp:33`). It is not tied to evidence that it helps on a given sample set.

### SQ-3. Release model is heuristic and mostly linear
`GOSoundOrganEngine.cpp:522-668`, `GOSoundFader.cpp:31-122`.
- Scaled release, attack duration, time-to-full-reverb: all hard-coded constants (lines 570-622), with a code/comment mismatch (comment says 800 ms, code says 500).
- `GetMidiKeyNumber() > 133 || 0` falls back to key 60 (lines 579-580).
- The `FIXME` at line 548 (`vol && release_section`): "this is wrong… comparison against a double. We should test against a minimum level".
- Every fade is linear in amplitude. A natural release decay is exponential (constant dB/s), and a linear fade has an audible "cliff" at the end. The `ReleaseTail` limit uses the same linear ramp.
- The loop-voice fade-out and the release-voice fade-in use independent linear ramps over the same length. For phase-aligned sources this is acceptable; for misaligned ones it dips by up to 6 dB mid-fade (the sum of two linear ramps is constant only if the signals are coherent).
- A tail's level is **frozen at release time** (gain × windchest volume at that instant, line 569). Closing the swell box after a release does not damp the tail, and opening it does not brighten it. In a real organ the tail lives in the room and the pipe is still in the box.

### SQ-4. Tremulant and enclosure are minimal (upstream)
`tasks/GOSoundTremulantTask.cpp`, `model/GOEnclosure.cpp:86-90`, `tasks/GOSoundWindchestTask.cpp:37-52`.
- Amplitude-only tremulant, one number per period, identical for all pipes of the windchest; the modulation source is a 16-bit 44.1 kHz sampled sine.
- Enclosure = a single linear gain. Real swell boxes act as a **low-pass whose cutoff drops as the shutters close**, with the wet/dry ratio changing. The fork recognises this and adds shelf EQ (`[fork]` CHANGELOG, "swell-box shelf equalizer", #717).
- The windchest is not a **wind supply**: no shared reservoir, no pressure sag when many notes play, and no detune of the held notes when the tremulant bellows moves.

### SQ-5. Reverb is global and dual-mono
`reverb/GOSoundReverb.cpp:112-142`, `tasks/GOSoundOutputTask.cpp:68`.
- One mono IR for all output channels. No true-stereo, surround or ambisonic IR.
- Applied only at the final output. Per-division reverb, per-rank wet/dry, a distance model, and a separate "close mic" path are impossible without abusing audio groups and external routing.
- IRs are loaded from one WAV with start offset, length, delay and gain. There is no IR set per perspective.
- Dead code: `GOSoundReverbEngine` / `GOSoundReverbPartition` still ship in the tree (§4.5).

### SQ-6. No multi-microphone or surround samples
`GOSoundDefs.h:26` `MAX_OUTPUT_CHANNELS (2)`; `GOSoundAudioSection::Setup` rejects `channels > 2` (line 324); `LoadChannels` setting is 0/1/2; `load_channels < 0` picks a single channel of the WAV (`GOSoundProviderWave.cpp:258-261`).
- Sample sets recorded with several perspectives (close / mid / rear / surround) cannot be played as one set with independent perspective mixing. They are usually distributed as separate sets or the author collapses them to stereo.
- Hauptwerk supports multiple perspectives per sample; this is a gap that Schwellwerk can close at design time.

### SQ-7. Bit reduction and output stage are not audio-clean
`core/GOWave.cpp:429-476`, `GOSoundOutputTask.cpp:83`.
- `BitsPerSample < 24` truncates with `>>`: DC bias of −½ LSB and signal-correlated quantisation distortion, with no dither.
- Float samples are converted to 24-bit fixed (`GOWave.cpp:413`), losing the dynamic-range headroom of the source. That is harmless for 24-bit sources, but it caps the design at 24 bits.
- The output hard-clips (`std::clamp`). On a full organ with many sets of stops, the summed mix is not bounded. Gain is a global dB trim (default −15 dB) with no automatic gain, limiter or soft-knee.

### SQ-8. Loop quality depends entirely on the sample set's loop points
`playing/GOSoundAudioSection.cpp:289-309, 348-449`.
- The crossfade is a **single fixed half-cosine, baked at load time**, between the end of the loop and the samples before the loop start. Any non-coherent material (noise, chiff, reed buzz) gets a level dip in the middle of the crossfade: a half-cosine is equal-*amplitude*, not equal-*power*.
- For the very short loops common in older sample sets (< 256 samples), the whole loop is replicated in the end segment. The result is a periodic, buzzy sustain with no decorrelation.
- Every note of a rank restarts its loop at **the same phase relationship** to the attack, so a chord of the same rank gets deterministic beating. The ±1-cent random pitch (`GetRandomFactor`) is the only decorrelation, and it is constant per note.
- `PickEndSegment` picks the next loop with `rand()` (`GOSoundAudioSection.cpp:207`), so loop choice is non-reproducible, and `rand()` is called from worker threads (see RT-3).

### PERF-1. Everything lives in RAM, and cache and load times are big
`core/GOMemoryPool.cpp`, `loader/cache/GOCache.cpp`, `GOOrganController.cpp:485-571`.
- At 24-bit stereo 48 kHz a sample costs 288 KB/s. A 5000-pipe organ with 4–6 s per pipe is **several GB to tens of GB** (my estimate). There is no disk streaming with a pre-loaded head, as Hauptwerk and Jeux can do.
- The cache is a second full copy of the data on disk, rebuilt on any setting change that affects the hash (bits, channels, loop-load, compress…, `GOSoundingPipe::UpdateHash`). If the cache is zlib-compressed it cannot be `mmap`ed, so loading means decompressing everything into RAM.
- Page residency relies on a "touch" task (§2.3). There is no `mlock`, so a swapping system will glitch.

### PERF-2. Per-voice per-period cost is high, and not vectorised
`GOSoundOrganEngine.cpp:285-338`, `playing/GOSoundResample.h` (`ResampleBlock`).
- Each voice, each period: **(1)** decode+resample into `float temp[n·2]` on the stack (the VLA at line 290); **(2)** `fader.Process` (a multiply pass); **(3)** an optional tone filter pass; **(4)** an accumulate pass into the group's buffer. That is 3–4 passes over the voice's data per period.
- The resampling dot product is per output frame and per output channel, with a table gather by fraction: **256 KB** polyphase table, so accesses miss L1 and sometimes L2. `Seek` is re-evaluated per channel per frame.
- A mono source is resampled once and duplicated to both channels. That saves cycles, but the voice then moves through the whole stereo path (fader, filter, accumulate) at stereo width.
- The decoder templates (`getDecodeBlockFunction`) multiply to ~24 instantiations, each with scalar integer→float conversion in the inner loop.
- `GetSampler` `memset`s the whole struct per note (`GOSoundSamplerPool.cpp:~58`). That is cheap but is run on the MIDI thread.
- Parallelism overhead: each thread has a private mix buffer per group task, merged under a mutex. At G groups × T threads the merge traffic is G·T buffers per period.
- Voices keep being processed in silence until their fader reaches zero (`fader.IsSilent()`); there is no "voice is inaudible below −90 dB, free it" test. The 24-bit noise floor makes a decaying tail occupy a voice long after it is inaudible, unless polyphony management steps in.

### PERF-3. Voice management is blunt
`GOSoundOrganEngine.cpp:293-300`, `GOSoundGroupTask.cpp:43-48`, `GOSoundSamplerPool.cpp`.
- **Soft limit** at 75% of the pool: release voices older than ~62 ms are given a fixed 370 ms linear fade. The choice is by *age*, not by loudness or perceptual masking.
- **Hard limit:** exhaust the pool and new notes are silently dropped. There is no "steal the quietest voice" step, and no report to the user other than the polyphony meter.
- A single full-organ chord with long tails (5 s releases) can exceed 2048 voices: each held pipe is 1 voice, each released pipe 1–2 voices (loop fade-out plus release tail), and each coupler/unison/mixture rank adds more.

### RT-1. Locks and condition variables in the audio callback
`GOSoundSystem.cpp:330-390`, `tasks/GOSoundGroupTask.cpp:75-139`, `tasks/GOSoundOutputTask.cpp:38-61`.
- `AudioCallback` takes `GOMutexLocker(device.mutex)` and waits on `device.condition`. The group and output tasks lock mutexes and `Broadcast` condition variables.
- Priority inversion between a normal-priority worker thread (holding a task mutex) and the RT audio thread is possible. No thread has RT scheduling, so the audio thread is exposed to scheduler jitter.

### RT-2. Exposure of unsafe shared state
`playing/GOSoundSampler.h:32-33`.
- `stop` and `new_attack` are `volatile unsigned long`, not `std::atomic`, written by the MIDI thread and read by the audio thread. It is x86-safe in practice but is a data race by the C++ memory model.
- The same applies to `UpdateVelocity` (`GOSoundOrganEngine.cpp:701-714`), where a comment explicitly accepts the race.

### RT-3. `rand()` in the render path
`playing/GOSoundAudioSection.cpp:207` (called through `GOSoundStream::GoToStartSegment`, i.e. at every loop wrap on a worker thread), `providers/GOSoundProvider.cpp:194,222`, `GOSoundOrganEngine.cpp:259`.
- glibc `rand()` takes a lock. Every loop wrap of every voice on every worker thread contends on it. With dozens of short-loop voices at ~100–1000 wraps per second, this is a measurable shared-lock hot spot in the audio path. It is also a hidden source of non-determinism.

### RT-4. Latency and timing
§5.4. Pipeline depth of one period plus quantization jitter of one period; MIDI timestamps dropped; default 512-frame buffers.
- Combined with the pre-baked pitch/time handling, a fast repeated note (a trill) is not played with sub-buffer accuracy.

### UX-1. The ODF/cache workflow
- The ODF is a text INI format for which the organ is both the "database" and the "UI" (panels, buttons). An organ load of multi-GB sample sets takes minutes, with progress UI that was only recently decoupled from the GUI (commit `fa7d7d9a`, `GOProgressMonitor`).
- A ~20-option "Sound" settings tree (interpolation, loop load, attack load, release load, channels, bits, compress, polyphony limit, managed polyphony, scaled release, randomise speaking, concurrency, release concurrency, load concurrency, reverb…) exposes engine internals to the user. Several of these (`ReleaseConcurrency`, `LoopLoad`) are workarounds for the engine's costs.
- Single global sample rate; every sample is resampled at playback, even when the set's rate equals the session rate, because pitch correction uses the same filter path.

### UX-2. No per-pipe voicing at runtime other than static trims
- Per-rank/pipe tuning, gain, delay, tone balance, audio group, release tail, and bit/compress overrides exist (`GOPipeConfigNode`). Everything else (wind, speech, chiff, attack timing, regulation, temperature) is absent or baked into samples.

---

## 8. What GrandOrgue got right (worth keeping)

1. **Pre-baked loop seams.** The "end segment" approach (`GOSoundAudioSection.cpp:348-449`) turns loops into straight-line playback. The crossfade is computed once and the loop wrap is a single branch per segment, not per sample. The read-ahead for the resampler is part of the data, not a special case at runtime.
2. **A virtual end pointer.** `end_ptr = end_data − offset·bytes` (`GOSoundAudioSection.cpp:410`) lets the same index addressing work for both blobs.
3. **Exact fractional loop wrap.** `overflowOffset` carries the sub-sample overrun into the next loop (`GOSoundStream.cpp:384`), so loops keep sample-accurate pitch.
4. **Voice-level release model.** A separate release voice, detached from tremulant, crossfaded from a looping voice, with alignment and the shared resampling fraction/increment (`InitAlignedStream`, lines 326-349).
5. **Compression with state snapshots.** The compressor stores a decoder state per start segment, so a looping compressed stream can jump back cheaply.
6. **Lock-free voice lists** with the two-list `Put`/`Move`/`Get` design (`GOSoundSamplerList.h`). It is simple and ABA-safe by construction.
7. **Work distribution at voice granularity**, with per-thread private accumulation buffers, and a main thread that helps finish the period (`Finish`).
8. **Zita-convolver** for the reverb: a proven partitioned FFT convolver.
9. **Selection by (velocity, time since last release, key-press time, tremulant state)** is a good expressive model, and the ODF vocabulary is rich enough to carry real multi-attack sample sets.
10. **Scheduling by cost.** Sorting by the number of voices (`GetCost` = list sizes) puts the heaviest group first.
11. **The cache hash** keyed on every setting that affects decoded data is the right invalidation model.

---

## 9. The fork: what the newest upstream is changing

`~/dev/projects/grandorgue-rune` tracks upstream development well past v3.17.3. Its CHANGELOG and tree show the maintainers working on several of the weaknesses above:

| Upstream weakness | Newer upstream (fork) | Evidence |
|---|---|---|
| 8-tap resampler | 96-point Kaiser sinc with several cutoff banks, "High-quality sinc interpolation mode" | `dsp-kernels/GOSoundResample.h:44`, `.cpp:97-165`, CHANGELOG |
| Amplitude-only tremulant, per-period | Task-driven wave-form engine with amplitude and pitch (Doppler) modulation; `GOSoundVibratoProcessor` | `tasks/GOSoundTremulantWaveForm.h`, `effects/GOSoundVibratoProcessor.cpp`, #709, #2707, #2738 |
| Scalar enclosure | `GOSoundShelfFilterProcessor` and `GOSoundEnclosureShelfMapper`: low/high shelf EQ driven by the enclosure | `effects/`, `mappers/`, CHANGELOG #717 |
| Reverb only at output | Windchest processing chain, with a reverb processor available per windchest | `processing/GOSoundProcessingChain*`, `effects/GOSoundReverbProcessor*`, commit `6f5de9a8` |
| Single windchest task per group | Windchest × group task grid | `GOSoundWindchestGroupTaskGrid.h` |
| Release-alignment bugs | Rewritten `GetHistory`; "Fixed loop transitions, loop crossfade bounds and release alignment" (#2715) | `GOSoundStream.cpp:435-452`, commit `d8a207fc` |
| 24-bit cap, no float | 32-bit float wave file support (#2730); 8-bit distortion fix (#2725) | CHANGELOG |
| Rate rounding | `ChunkedIncrements` spreads source frames over target frames "without accumulating the rounding error" (#2727) | commit `01183709` |
| Live gain/tuning | Playing samplers follow provider gain/tuning changes live (#2698) | commit `747eab9a` |
| Monolithic tasks | `dsp-kernels/` → `processing/` → `effects/` → `mappers/` layering | fork CLAUDE.md |

Important: the **fork is not a different engine**. It is the same engine model (samplers, pre-baked end segments, polyphase/sinc kernels, the same cache) with a new layer of "processing chains". That is further evidence that the base architecture holds up, and also that every improvement bolts on top of a design that is amplitude-only and 2-channel at its root.

---

## 10. Implications for Schwellwerk

### 10.1 Copy

1. **The sampler model.** Attack → loop → release as separate voices, with a fader crossfade and a detached-release path. It maps to how a real pipe starts, sustains and stops, and is a proven way to use real recordings.
2. **Pre-baked loop seams with read-ahead.** Keep the "loop = straight line + a small baked seam" concept. Extend it: generate the seam with an *offline* optimiser (best crossfade length, equal-power vs equal-gain chosen by coherence) and store it in the converted sample format.
3. **Exact fractional loop-wrap and shared fractional phase between crossfading voices.**
4. **Lock-free hand-off lists and cost-sorted work distribution** at *voice* granularity, with per-thread accumulators. The two-list `Put`/`Move`/`Get` trick is worth copying.
5. **Zita-convolver or equivalent partitioned convolution** for rooms.
6. **Rich attack/release selection** by velocity, inter-onset time, key-hold time and tremulant state. Treat this as a first-class sample-set feature.
7. **A cache keyed by a hash of everything that influences decoded data.**
8. **Audio groups as buses with a routing matrix.** Keep that and add what is missing (delay, EQ, send levels).

### 10.2 Do differently

**Sample format and memory**
- A native Schwellwerk sample container with **mmap-able, page-aligned, random-access blocks**, with *no* second copy on disk (the cache *is* the converted format). Use predictable, block-based lossless coding (FLAC-like, block LPC with seek tables) so that streaming and RAM-resident modes share one format, plus an optional lossy tier (e.g. a transform codec at 192+ kbps/channel) for low-memory machines.
- A **head-in-RAM, tail-streamed** option for large sets, with `mlock` of the heads and prefetch of tails, so a 40 GB set is playable on 16 GB machines.
- **More than two channels per sample** (N microphone perspectives, each independently routed and convolved). Do not hard-code `MAX_OUTPUT_CHANNELS = 2`.
- **Float32 internal path**, with sample data kept in its native bit depth and converted in SIMD. When reducing bit depth, use dither and, if possible, noise shaping.

**Resampling and pitch**
- **Band-limited resampling with cutoff scaled to the ratio** (Kaiser-windowed sinc, ≥ 32 taps for reeds/mixtures; fewer taps allowed for the bass). Interpolate between phase rows, or compute coefficients directly in SIMD.
- Prefer **pre-conversion of sample rate at load/convert time**, so the session rate equals the sample rate for the common case. Then in-engine resampling is only fine-pitch correction, which is a short-kernel job with a very small ratio.
- Resampling-based tuning is fine. **Add pitch modulation as a first-class input** (tremulant, wind sag, "speech" drift) through the same variable-rate resampler.

**Physics and expression**
- A **wind-supply model**: a shared reservoir per windchest, with drop in pressure and slight pitch/amplitude change as notes are added; the tremulant acts on that pressure, so its effect is *per pipe* (depends on pipe type and pitch, as it does in a real organ).
- A **swell box model**: frequency-dependent attenuation (low-pass/shelf), plus wet/dry change. Apply it to the **release tails too** while the pipe is still in the box.
- **Release tail follows the box.** Do not freeze the tail gain at key-up (`GOSoundOrganEngine.cpp:569`).
- Exponential release curves and **measured, per-sample-set release scaling** (computed offline by comparing short vs long note recordings), instead of the hard-coded attack-duration table at `GOSoundOrganEngine.cpp:570-622`.
- Better release alignment: offline-computed alignment per pair of (loop position, release position), using **cross-correlation of the first N ms of loop and release** (or a phase-vocoder-based alignment on the first partials), stored in the sample format. Use equal-power crossfade when correlation is low.
- Loop **decorrelation**: random loop start phase per voice instance (seed from a per-engine PRNG, not `rand()`), and multiple alternative loops per pipe.

**Engine structure**
- **Sample-accurate MIDI.** Timestamp events at the MIDI driver, convert to frame offsets inside the next period, and have voices start at an offset inside the block. Also consider rendering at small internal blocks (e.g. 64 frames) with a larger device buffer, so event timing resolution is independent of buffer size.
- **Real-time-safe audio path.** No mutexes or condition variables in the callback. Use a wait-free work-stealing pool with pinned, SCHED_FIFO/RT-priority workers (via JACK/PipeWire real-time threads or `rtkit`), spin-then-futex barriers, `mlock`ed memory, preallocated everything, and a PRNG that is thread-local.
- **SoA, SIMD-first voice processing.** Process voices in groups of 4/8/16 with the same resampler ratio class, to run the inner loop in AVX2/AVX-512/NEON. Fuse decode → resample → gain → filter → accumulate into one pass over a cache-resident block, instead of 3–4 passes over `temp[]`.
- **Voice management by audibility.** Track an envelope estimate per voice, free voices below −90 dBFS (given the active reverb tail), and steal by lowest *masked* loudness. Make the polyphony ceiling a function of CPU headroom measured at runtime, not a static pool size.
- **Output stage:** a true-peak limiter (or at least a soft clipper) before the converter, and TPDF dither when the device format is below 24 bits.
- **Reverb:** true-stereo or N-channel convolution with per-perspective IRs, and per-division or per-windchest sends. Allow IR-switching on stop/mic-perspective changes without glitches (cross-fade two convolvers).

**Usability**
- No multi-minute rebuilding of a second copy of the samples. Convert once into the native format; open instantly (mmap) with background warm-up.
- Replace the ~20-option engine-internals settings dialog with a small number of **goals** (latency, quality tier, memory budget) from which the engine derives interpolation, bit depth, polyphony and thread settings.
- Make engine parameters **live-adjustable**. The fork's "playing samplers follow provider gain and tuning changes live" (#2698) is the right direction.
- Report the **real** end-to-end latency, and expose a "voices dropped / underruns" log, since silent voice drops are invisible in GO.

### 10.3 Anti-patterns to avoid

- One global scalar standing in for a physical subsystem (windchest volume = enclosure × tremulant × gain).
- A two-channel limit baked into the types.
- Using truncating integer shifts for bit-depth reduction.
- Using libc `rand()` anywhere on a render thread.
- "Polyphony management" that does not know what is audible.
- Heuristic constants buried in the engine (release scaling) rather than carried in sample-set metadata.

---

## 11. Sources

### Source files (upstream tree `~/dev/external/grandorgue/src/`)

**Pinned revision:** [`2bdd789c4672dfa61808ef98eb343c0582c515ae`](https://github.com/GrandOrgue/grandorgue/tree/2bdd789c4672dfa61808ef98eb343c0582c515ae). The paths and line numbers cited throughout this report refer to this immutable revision, not a moving branch.
- `grandorgue/sound/GOSoundDefs.h`
- `grandorgue/sound/GOSoundOrganEngine.{h,cpp}`
- `grandorgue/sound/GOSoundSystem.{h,cpp}`
- `grandorgue/sound/playing/GOSoundAudioSection.{h,cpp}`
- `grandorgue/sound/playing/GOSoundCompressionCache.h`
- `grandorgue/sound/playing/GOSoundStream.{h,cpp}`
- `grandorgue/sound/playing/GOSoundResample.{h,cpp}`
- `grandorgue/sound/playing/GOSoundReleaseAlignTable.{h,cpp}`
- `grandorgue/sound/playing/GOSoundFader.{h,cpp}`
- `grandorgue/sound/playing/GOSoundSampler.h`, `GOSoundSamplerPool.cpp`, `GOSoundSamplerList.h`
- `grandorgue/sound/playing/GOSoundFilter.cpp`, `GOSoundToneBalanceFilter.cpp`
- `grandorgue/sound/providers/GOSoundProvider.cpp`, `GOSoundProviderWave.cpp`, `GOSoundProviderSynthedTrem.cpp`
- `grandorgue/sound/tasks/GOSoundWindchestTask.cpp`, `GOSoundTremulantTask.cpp`, `GOSoundGroupTask.cpp`, `GOSoundOutputTask.cpp`, `GOSoundReleaseTask.cpp`, `GOSoundTouchTask.cpp`
- `grandorgue/sound/scheduler/GOSoundScheduler.cpp`, `GOSoundThread.cpp`
- `grandorgue/sound/reverb/GOSoundReverb.cpp`, `GOSoundReverbEngine.cpp`, `GOSoundReverbPartition.cpp`
- `grandorgue/sound/ports/GOSoundPort.cpp` (latency reporting), `GOSoundPortaudioPort.cpp`, `GOSoundRtPort.cpp`, `GOSoundJackPort.cpp`
- `grandorgue/model/GOSoundingPipe.cpp`, `GOWindchest.cpp`, `GOEnclosure.cpp`, `GOTremulant.cpp`
- `grandorgue/config/GOConfig.cpp` (defaults)
- `grandorgue/loader/cache/GOCache.cpp`, `grandorgue/GOOrganController.cpp` (cache load/save)
- `grandorgue/midi/events/GOMidiEvent.h`
- `core/GOMemoryPool.cpp`, `core/GOWave.cpp`

### Fork (`~/dev/projects/grandorgue-rune`)

**Pinned revision:** [`6a0a2cb4238d932c4d3c748ec9bdcc8420b7a55f`](https://github.com/dommcdev/grandorgue-rune/tree/6a0a2cb4238d932c4d3c748ec9bdcc8420b7a55f). Fork references use `src/` paths and are explicitly marked `[fork]`.
- `CLAUDE.md` (architecture and the `dsp-kernels/processing/effects/mappers` layering)
- `CHANGELOG.md`
- `src/grandorgue/sound/dsp-kernels/GOSoundResample.{h,cpp}`
- `src/grandorgue/sound/effects/GOSoundVibratoProcessor.{h,cpp}`, `GOSoundShelfFilterProcessor.*`, `GOSoundReverbProcessor.*`
- `src/grandorgue/sound/tasks/GOSoundTremulantWaveForm.h`, `GOSoundWindchestGroupTask.cpp`
- `src/grandorgue/sound/GOSoundWindchestGroupTaskGrid.h`
- `src/grandorgue/sound/playing/GOSoundStream.cpp` (`GetHistory` rewrite, lines 435-452)
- Git history of `src/grandorgue/sound` (key commits: `d8a207fc`, `82d598c7`, `255284a3`, `a8dbaaf0`, `2d91a476`, `6f5de9a8`, `01183709`, `747eab9a`, `cff57dca`)

### Web
- https://github.com/GrandOrgue/grandorgue/issues/709 (tremulant rework), https://github.com/GrandOrgue/grandorgue/issues/717 (swell-box EQ), https://github.com/GrandOrgue/grandorgue/discussions/1559 (high-quality interpolation)
- https://github.com/GrandOrgue/grandorgue/wiki (checked; the wiki is thin and contains no engine internals, so the code is the authoritative source)
- zita-convolver (Fons Adriaensen), the reverb library GO links against.

— from 𝕺𝖕𝖊𝖓𝕮𝖔𝖉𝖊

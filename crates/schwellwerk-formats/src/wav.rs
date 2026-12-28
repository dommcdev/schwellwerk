//! Strict chunk-validated RIFF/WAVE reader, header-only scanner, frame-range
//! streamer, and 24-bit PCM writer.
//!
//! Supports PCM 8/16/24/32-bit, IEEE 32-bit float, and `WAVE_FORMAT_EXTENSIBLE`,
//! extracting `smpl` loop tuples + MIDI pitch metadata and `cue ` release points.

use schwellwerk_core::LoopRegion;
use std::fs::File;
use std::io::{BufWriter, Read, Seek, SeekFrom, Write};
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum WavError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("not a valid RIFF/WAVE file")]
    NotWave,
    #[error("chunk extends past RIFF boundary")]
    TruncatedChunk,
    #[error("missing required '{0}' chunk")]
    MissingChunk(&'static str),
    #[error("unsupported WAV audio format tag {0:#06x} ({1}-bit)")]
    UnsupportedFormat(u16, u16),
}

/// Parsed WAV metadata & `data` byte offset — obtained without reading PCM data.
#[derive(Debug, Clone)]
pub struct WavHeader {
    pub audio_format: u16,
    pub sample_rate: u32,
    pub channels: u16,
    pub bits_per_sample: u16,
    /// Byte offset of the first sample byte inside the file.
    pub data_offset: u64,
    /// Total byte length of the `data` chunk.
    pub data_bytes: u64,
    /// Total number of audio frames in the file.
    pub num_frames: usize,
    pub midi_unity_note: Option<u8>,
    pub midi_pitch_fraction_cents: Option<f64>,
    pub loops: Vec<LoopRegion>,
    pub cue_points: Vec<u64>,
}

impl WavHeader {
    #[inline]
    pub fn bytes_per_sample(&self) -> usize {
        (self.bits_per_sample / 8) as usize
    }

    #[inline]
    pub fn frame_bytes(&self) -> usize {
        self.channels as usize * self.bytes_per_sample()
    }
}

/// Decoded audio buffer + preserved RIFF metadata (`smpl` and `cue `).
#[derive(Debug, Clone)]
pub struct WavSample {
    pub sample_rate: u32,
    pub channels: u16,
    pub bits_per_sample: u16,
    /// Interleaved normalized `f32` samples (`len == num_frames * channels`).
    pub samples: Vec<f32>,
    /// MIDI unity note from `smpl` chunk (0..=127), if present.
    pub midi_unity_note: Option<u8>,
    /// MIDI pitch fraction from `smpl` chunk in cents (`0.0..100.0`), if present.
    pub midi_pitch_fraction_cents: Option<f64>,
    /// Loop regions from `smpl` chunk.
    pub loops: Vec<LoopRegion>,
    /// Cue-point frame offsets from `cue ` chunk.
    pub cue_points: Vec<u64>,
}

impl WavSample {
    pub fn num_frames(&self) -> usize {
        if self.channels == 0 {
            0
        } else {
            self.samples.len() / self.channels as usize
        }
    }

    pub fn duration_seconds(&self) -> f64 {
        if self.sample_rate == 0 {
            0.0
        } else {
            self.num_frames() as f64 / self.sample_rate as f64
        }
    }
}

#[inline]
fn read_u16_le(b: &[u8]) -> u16 {
    u16::from_le_bytes([b[0], b[1]])
}

#[inline]
fn read_u32_le(b: &[u8]) -> u32 {
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

fn parse_smpl_chunk(
    payload: &[u8],
    midi_unity_note: &mut Option<u8>,
    midi_pitch_fraction_cents: &mut Option<f64>,
    loops: &mut Vec<LoopRegion>,
) {
    if payload.len() < 36 {
        return;
    }
    let unity = read_u32_le(&payload[12..16]);
    let frac = read_u32_le(&payload[16..20]);
    let num_loops = read_u32_le(&payload[28..32]) as usize;
    if unity <= 127 {
        *midi_unity_note = Some(unity as u8);
    }
    *midi_pitch_fraction_cents = Some((frac as f64 / (1u64 << 32) as f64) * 100.0);

    for i in 0..num_loops {
        let base = 36 + i * 24;
        if base + 24 > payload.len() {
            break;
        }
        let start = read_u32_le(&payload[base + 8..base + 12]) as u64;
        let end_inclusive = read_u32_le(&payload[base + 12..base + 16]) as u64;
        let play_count = read_u32_le(&payload[base + 20..base + 24]);
        if end_inclusive > start {
            loops.push(LoopRegion {
                start,
                end_inclusive,
                play_count,
            });
        }
    }
}

fn parse_cue_chunk(payload: &[u8], cue_points: &mut Vec<u64>) {
    if payload.len() < 4 {
        return;
    }
    let count = read_u32_le(&payload[0..4]) as usize;
    for i in 0..count {
        let base = 4 + i * 24;
        if base + 24 > payload.len() {
            break;
        }
        let sample_offset = read_u32_le(&payload[base + 20..base + 24]) as u64;
        cue_points.push(sample_offset);
    }
}

/// Decode raw PCM/float bytes directly into `out` (returns number of decoded scalar samples).
pub fn decode_pcm_into(
    raw: &[u8],
    tag: u16,
    bits_per_sample: u16,
    out: &mut Vec<f32>,
) -> Result<(), WavError> {
    out.clear();
    match (tag, bits_per_sample) {
        (1, 8) => {
            out.reserve(raw.len());
            for &b in raw {
                out.push((b as f32 - 128.0) / 128.0);
            }
        }
        (1, 16) => {
            out.reserve(raw.len() / 2);
            for c in raw.chunks_exact(2) {
                out.push(i16::from_le_bytes([c[0], c[1]]) as f32 / 32768.0);
            }
        }
        (1, 24) => {
            out.reserve(raw.len() / 3);
            for c in raw.chunks_exact(3) {
                let v = ((c[0] as i32) | ((c[1] as i32) << 8) | ((c[2] as i32) << 16)) << 8 >> 8;
                out.push(v as f32 / 8_388_608.0);
            }
        }
        (1, 32) => {
            out.reserve(raw.len() / 4);
            for c in raw.chunks_exact(4) {
                out.push(i32::from_le_bytes([c[0], c[1], c[2], c[3]]) as f32 / 2_147_483_648.0);
            }
        }
        (3, 32) => {
            out.reserve(raw.len() / 4);
            for c in raw.chunks_exact(4) {
                out.push(f32::from_le_bytes([c[0], c[1], c[2], c[3]]));
            }
        }
        _ => return Err(WavError::UnsupportedFormat(tag, bits_per_sample)),
    }
    Ok(())
}

/// Decode raw PCM/float bytes directly into a pre-sized slice without any allocation.
pub fn decode_pcm_into_slice(
    raw: &[u8],
    tag: u16,
    bits_per_sample: u16,
    out: &mut [f32],
) -> Result<usize, WavError> {
    let mut written = 0usize;
    match (tag, bits_per_sample) {
        (1, 8) => {
            let n = raw.len().min(out.len());
            for i in 0..n {
                out[i] = (raw[i] as f32 - 128.0) / 128.0;
            }
            written = n;
        }
        (1, 16) => {
            for (dst, c) in out.iter_mut().zip(raw.chunks_exact(2)) {
                *dst = i16::from_le_bytes([c[0], c[1]]) as f32 / 32768.0;
                written += 1;
            }
        }
        (1, 24) => {
            for (dst, c) in out.iter_mut().zip(raw.chunks_exact(3)) {
                let v = ((c[0] as i32) | ((c[1] as i32) << 8) | ((c[2] as i32) << 16)) << 8 >> 8;
                *dst = v as f32 / 8_388_608.0;
                written += 1;
            }
        }
        (1, 32) => {
            for (dst, c) in out.iter_mut().zip(raw.chunks_exact(4)) {
                *dst = i32::from_le_bytes([c[0], c[1], c[2], c[3]]) as f32 / 2_147_483_648.0;
                written += 1;
            }
        }
        (3, 32) => {
            for (dst, c) in out.iter_mut().zip(raw.chunks_exact(4)) {
                *dst = f32::from_le_bytes([c[0], c[1], c[2], c[3]]);
                written += 1;
            }
        }
        _ => return Err(WavError::UnsupportedFormat(tag, bits_per_sample)),
    }
    Ok(written)
}

/// Fast chunk-header scanner: seeks past the `data` chunk without reading PCM bytes,
/// returning exact format metadata, `smpl` loops, `cue ` markers, and `data_offset`.
pub fn read_wav_header(path: impl AsRef<Path>) -> Result<WavHeader, WavError> {
    let mut file = File::open(path)?;
    read_wav_header_from_file(&mut file)
}

pub fn read_wav_header_from_file(file: &mut File) -> Result<WavHeader, WavError> {
    let file_len = file.metadata()?.len();
    file.seek(SeekFrom::Start(0))?;
    let mut head = [0u8; 12];
    file.read_exact(&mut head).map_err(|_| WavError::NotWave)?;
    if &head[0..4] != b"RIFF" || &head[8..12] != b"WAVE" {
        return Err(WavError::NotWave);
    }
    let riff_end = (8u64 + read_u32_le(&head[4..8]) as u64).min(file_len);

    let mut fmt_tag: Option<u16> = None;
    let mut channels: u16 = 0;
    let mut sample_rate: u32 = 0;
    let mut bits_per_sample: u16 = 0;
    let mut data_offset: Option<u64> = None;
    let mut data_bytes: u64 = 0;

    let mut midi_unity_note: Option<u8> = None;
    let mut midi_pitch_fraction_cents: Option<f64> = None;
    let mut loops: Vec<LoopRegion> = Vec::new();
    let mut cue_points: Vec<u64> = Vec::new();

    let mut pos = 12u64;
    let mut chunk_hdr = [0u8; 8];
    let mut meta_buf = Vec::new();

    while pos + 8 <= riff_end {
        file.seek(SeekFrom::Start(pos))?;
        file.read_exact(&mut chunk_hdr)?;
        let id = &chunk_hdr[0..4];
        let size = read_u32_le(&chunk_hdr[4..8]) as u64;
        let payload_start = pos + 8;
        let payload_end = payload_start
            .checked_add(size)
            .ok_or(WavError::TruncatedChunk)?;
        if payload_end > file_len {
            return Err(WavError::TruncatedChunk);
        }

        match id {
            b"fmt " if size >= 16 && size <= 1024 => {
                meta_buf.resize(size as usize, 0);
                file.read_exact(&mut meta_buf)?;
                let raw_tag = read_u16_le(&meta_buf[0..2]);
                channels = read_u16_le(&meta_buf[2..4]);
                sample_rate = read_u32_le(&meta_buf[4..8]);
                bits_per_sample = read_u16_le(&meta_buf[14..16]);
                if raw_tag == 0xFFFE && meta_buf.len() >= 40 {
                    fmt_tag = Some(read_u16_le(&meta_buf[24..26]));
                } else {
                    fmt_tag = Some(raw_tag);
                }
            }
            b"data" => {
                data_offset = Some(payload_start);
                data_bytes = size;
            }
            b"smpl" if size >= 36 && size <= 65536 => {
                meta_buf.resize(size as usize, 0);
                file.read_exact(&mut meta_buf)?;
                parse_smpl_chunk(
                    &meta_buf,
                    &mut midi_unity_note,
                    &mut midi_pitch_fraction_cents,
                    &mut loops,
                );
            }
            b"cue " if size >= 4 && size <= 65536 => {
                meta_buf.resize(size as usize, 0);
                file.read_exact(&mut meta_buf)?;
                parse_cue_chunk(&meta_buf, &mut cue_points);
            }
            _ => {}
        }

        pos = payload_end + (size & 1);
    }

    let tag = fmt_tag.ok_or(WavError::MissingChunk("fmt "))?;
    let data_offset = data_offset.ok_or(WavError::MissingChunk("data"))?;
    // Validate format support early.
    if !matches!((tag, bits_per_sample), (1, 8 | 16 | 24 | 32) | (3, 32)) {
        return Err(WavError::UnsupportedFormat(tag, bits_per_sample));
    }

    let frame_bytes = (channels as usize * (bits_per_sample / 8) as usize).max(1);
    let num_frames = (data_bytes as usize) / frame_bytes;

    Ok(WavHeader {
        audio_format: tag,
        sample_rate,
        channels,
        bits_per_sample,
        data_offset,
        data_bytes,
        num_frames,
        midi_unity_note,
        midi_pitch_fraction_cents,
        loops,
        cue_points,
    })
}

/// Read only a bounded frame range `[start_frame, start_frame + frame_count)` from an
/// open WAV file directly into `out_samples` (reusing `raw_scratch`).
/// Returns the actual number of frames read.
pub fn read_wav_frame_range(
    file: &mut File,
    header: &WavHeader,
    start_frame: usize,
    frame_count: usize,
    raw_scratch: &mut Vec<u8>,
    out_samples: &mut [f32],
) -> Result<usize, WavError> {
    if start_frame >= header.num_frames || frame_count == 0 || header.channels == 0 {
        return Ok(0);
    }
    let ch = header.channels as usize;
    let avail = header.num_frames - start_frame;
    let max_out_frames = out_samples.len() / ch;
    let to_read = frame_count.min(avail).min(max_out_frames);
    if to_read == 0 {
        return Ok(0);
    }

    let fb = header.frame_bytes();
    let byte_off = header.data_offset + (start_frame as u64) * (fb as u64);
    let byte_len = to_read * fb;
    raw_scratch.resize(byte_len, 0);
    file.seek(SeekFrom::Start(byte_off))?;
    file.read_exact(raw_scratch)?;

    let decoded = decode_pcm_into_slice(
        raw_scratch,
        header.audio_format,
        header.bits_per_sample,
        &mut out_samples[..to_read * ch],
    )?;
    Ok(decoded / ch)
}

/// Read a WAV (or lossless FLAC / WavPack) header plus a prefix range computed from the parsed
/// header, in a single `File::open` (halves filesystem syscalls during parallel organ loading).
pub fn read_wav_header_and_prefix_with<F>(
    path: impl AsRef<Path>,
    compute_range: F,
) -> Result<(WavHeader, Vec<f32>), WavError>
where
    F: FnOnce(&WavHeader) -> (usize, usize),
{
    let path = path.as_ref();
    if is_flac_path(path) || is_wavpack_path(path) {
        let full = if is_wavpack_path(path) {
            read_wavpack(path)?
        } else {
            read_flac(path)?
        };
        let num_frames = full.num_frames();
        let hdr = WavHeader {
            audio_format: 3,
            channels: full.channels,
            sample_rate: full.sample_rate,
            bits_per_sample: full.bits_per_sample,
            data_offset: 0,
            data_bytes: 0,
            num_frames,
            midi_unity_note: full.midi_unity_note,
            midi_pitch_fraction_cents: full.midi_pitch_fraction_cents,
            loops: full.loops,
            cue_points: full.cue_points,
        };
        let _ = compute_range(&hdr);
        return Ok((hdr, full.samples));
    }
    let mut file = File::open(path)?;
    let header = read_wav_header_from_file(&mut file)?;
    let (start_frame, max_frames) = compute_range(&header);
    let ch = header.channels as usize;
    let actual_start = start_frame.min(header.num_frames);
    let to_read = max_frames.min(header.num_frames.saturating_sub(actual_start));
    let mut out = vec![0.0_f32; to_read * ch];
    let mut raw = Vec::new();
    let read_frames =
        read_wav_frame_range(&mut file, &header, actual_start, to_read, &mut raw, &mut out)?;
    out.truncate(read_frames * ch);
    Ok((header, out))
}

/// Read a WAV header plus only the prefix frames `[start_frame .. start_frame + max_frames]`
/// (for hybrid attack-resident / release-prefix loading).
pub fn read_wav_prefix(
    path: impl AsRef<Path>,
    start_frame: usize,
    max_frames: usize,
) -> Result<(WavHeader, Vec<f32>), WavError> {
    read_wav_header_and_prefix_with(path, |_| (start_frame, max_frames))
}

/// Read an entire WAV (or lossless FLAC / WavPack) file from disk, validating all chunk boundaries
/// and extracting `fmt `, `data`, `smpl`, and `cue ` metadata.
pub fn read_wav(path: impl AsRef<Path>) -> Result<WavSample, WavError> {
    let path = path.as_ref();
    if is_flac_path(path) {
        return read_flac(path);
    }
    if is_wavpack_path(path) {
        return read_wavpack(path);
    }
    let mut file = File::open(path)?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    parse_wav_bytes(&bytes)
}

#[inline]
fn is_flac_path(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("flac"))
}

#[inline]
fn is_wavpack_path(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("wv"))
}

/// Scan raw RIFF chunks (`smpl`, `cue `) embedded inside WavPack wrapper metadata sub-blocks
/// (`ID_RIFF_HEADER = 0x21`, `ID_RIFF_TRAILER = 0x22`).
fn scan_riff_wrapper_metadata(
    data: &[u8],
    midi_unity_note: &mut Option<u8>,
    midi_pitch_fraction_cents: &mut Option<f64>,
    loops: &mut Vec<LoopRegion>,
    cue_points: &mut Vec<u64>,
) {
    let mut pos = if data.len() >= 12 && &data[0..4] == b"RIFF" && &data[8..12] == b"WAVE" {
        12usize
    } else {
        0usize
    };
    while pos + 8 <= data.len() {
        let id = &data[pos..pos + 4];
        let size = read_u32_le(&data[pos + 4..pos + 8]) as usize;
        let p0 = pos + 8;
        let p1 = p0.saturating_add(size).min(data.len());
        match id {
            b"smpl" => parse_smpl_chunk(&data[p0..p1], midi_unity_note, midi_pitch_fraction_cents, loops),
            b"cue " => parse_cue_chunk(&data[p0..p1], cue_points),
            _ => {}
        }
        pos = p1.saturating_add(size & 1);
        if p1 == data.len() {
            break;
        }
    }
}

/// Decode a lossless WavPack (`.wv`) sample file (16/24/32-bit int or 32-bit float,
/// mono or stereo) into `WavSample`, preserving embedded RIFF `smpl` loops and `cue ` markers.
pub fn read_wavpack(path: impl AsRef<Path>) -> Result<WavSample, WavError> {
    let bytes = std::fs::read(path.as_ref())?;
    let decoded = wavicle::decode_stream(&bytes)
        .map_err(|e| WavError::Io(std::io::Error::other(format!("WavPack decode: {e}"))))?;

    let channels = decoded.channels as u16;
    let sample_rate = decoded.sample_rate;
    let bits = decoded.bits_per_sample as u16;

    let mut samples = Vec::with_capacity(decoded.samples.len());
    if decoded.is_float {
        for s in decoded.samples {
            samples.push(f32::from_bits(s as u32));
        }
    } else {
        let scale = 1.0_f32 / (1u64 << (bits.saturating_sub(1).max(1))) as f32;
        for s in decoded.samples {
            samples.push((s as f32) * scale);
        }
    }

    // Extract preserved RIFF `smpl` and `cue ` chunks from WavPack RIFF wrapper sub-blocks.
    let mut midi_unity_note = None;
    let mut midi_pitch_fraction_cents = None;
    let mut loops = Vec::new();
    let mut cue_points = Vec::new();
    for blk in wavicle::Blocks::new(&bytes).flatten() {
        for sub in wavicle::metadata::SubBlocks::new(blk.metadata).flatten() {
            // WavPack spec: 0x21 = ID_RIFF_HEADER, 0x22 = ID_RIFF_TRAILER
            if sub.id == 0x21 || sub.id == 0x22 {
                scan_riff_wrapper_metadata(
                    sub.data,
                    &mut midi_unity_note,
                    &mut midi_pitch_fraction_cents,
                    &mut loops,
                    &mut cue_points,
                );
            }
        }
    }

    Ok(WavSample {
        sample_rate,
        channels,
        bits_per_sample: bits,
        samples,
        midi_unity_note,
        midi_pitch_fraction_cents,
        loops,
        cue_points,
    })
}

/// Decode a lossless FLAC sample file (16-bit or 24-bit mono/stereo) into `WavSample`.
pub fn read_flac(path: impl AsRef<Path>) -> Result<WavSample, WavError> {
    let mut reader = claxon::FlacReader::open(path.as_ref())
        .map_err(|e| WavError::Io(std::io::Error::other(format!("FLAC error: {e}"))))?;
    let info = reader.streaminfo();
    let channels = info.channels as u16;
    let sample_rate = info.sample_rate;
    let bits = info.bits_per_sample as u16;
    let scale = 1.0_f32 / (1u64 << (bits.saturating_sub(1).max(1))) as f32;

    let est_samples = info.samples.unwrap_or(0) as usize * channels as usize;
    let mut samples = Vec::with_capacity(est_samples);
    for s in reader.samples() {
        let v = s.map_err(|e| WavError::Io(std::io::Error::other(format!("FLAC decode: {e}"))))?;
        samples.push((v as f32) * scale);
    }
    Ok(WavSample {
        sample_rate,
        channels,
        bits_per_sample: bits,
        samples,
        midi_unity_note: None,
        midi_pitch_fraction_cents: None,
        loops: Vec::new(),
        cue_points: Vec::new(),
    })
}

pub fn parse_wav_bytes(bytes: &[u8]) -> Result<WavSample, WavError> {
    if bytes.len() < 12 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err(WavError::NotWave);
    }
    let riff_end = (8usize + read_u32_le(&bytes[4..8]) as usize).min(bytes.len());

    let mut fmt_tag: Option<u16> = None;
    let mut channels: u16 = 0;
    let mut sample_rate: u32 = 0;
    let mut bits_per_sample: u16 = 0;
    let mut data_slice: Option<&[u8]> = None;

    let mut midi_unity_note: Option<u8> = None;
    let mut midi_pitch_fraction_cents: Option<f64> = None;
    let mut loops: Vec<LoopRegion> = Vec::new();
    let mut cue_points: Vec<u64> = Vec::new();

    let mut pos = 12usize;
    while pos + 8 <= riff_end {
        let id = &bytes[pos..pos + 4];
        let size = read_u32_le(&bytes[pos + 4..pos + 8]) as usize;
        let payload_start = pos + 8;
        let payload_end = payload_start
            .checked_add(size)
            .ok_or(WavError::TruncatedChunk)?;
        if payload_end > bytes.len() {
            return Err(WavError::TruncatedChunk);
        }
        let payload = &bytes[payload_start..payload_end];

        match id {
            b"fmt " if payload.len() >= 16 => {
                let raw_tag = read_u16_le(&payload[0..2]);
                channels = read_u16_le(&payload[2..4]);
                sample_rate = read_u32_le(&payload[4..8]);
                bits_per_sample = read_u16_le(&payload[14..16]);
                if raw_tag == 0xFFFE && payload.len() >= 40 {
                    fmt_tag = Some(read_u16_le(&payload[24..26]));
                } else {
                    fmt_tag = Some(raw_tag);
                }
            }
            b"data" => {
                data_slice = Some(payload);
            }
            b"smpl" => {
                parse_smpl_chunk(
                    payload,
                    &mut midi_unity_note,
                    &mut midi_pitch_fraction_cents,
                    &mut loops,
                );
            }
            b"cue " => {
                parse_cue_chunk(payload, &mut cue_points);
            }
            _ => {}
        }

        pos = payload_end + (size & 1);
    }

    let tag = fmt_tag.ok_or(WavError::MissingChunk("fmt "))?;
    let raw = data_slice.ok_or(WavError::MissingChunk("data"))?;
    let mut samples = Vec::new();
    decode_pcm_into(raw, tag, bits_per_sample, &mut samples)?;

    Ok(WavSample {
        sample_rate,
        channels,
        bits_per_sample,
        samples,
        midi_unity_note,
        midi_pitch_fraction_cents,
        loops,
        cue_points,
    })
}

/// Write interleaved `f32` samples as a clean 24-bit PCM WAV file (clamped to `[-1, 1]`).
pub fn write_wav_pcm24(
    path: impl AsRef<Path>,
    sample_rate: u32,
    channels: u16,
    samples: &[f32],
) -> Result<(), WavError> {
    let file = File::create(path)?;
    let mut w = BufWriter::new(file);

    let bytes_per_sample = 3u16;
    let block_align = channels * bytes_per_sample;
    let byte_rate = sample_rate * block_align as u32;
    let data_bytes = (samples.len() * 3) as u32;
    let riff_size = 36 + data_bytes;

    w.write_all(b"RIFF")?;
    w.write_all(&riff_size.to_le_bytes())?;
    w.write_all(b"WAVE")?;

    // fmt chunk
    w.write_all(b"fmt ")?;
    w.write_all(&16u32.to_le_bytes())?;
    w.write_all(&1u16.to_le_bytes())?; // PCM
    w.write_all(&channels.to_le_bytes())?;
    w.write_all(&sample_rate.to_le_bytes())?;
    w.write_all(&byte_rate.to_le_bytes())?;
    w.write_all(&block_align.to_le_bytes())?;
    w.write_all(&24u16.to_le_bytes())?;

    // data chunk
    w.write_all(b"data")?;
    w.write_all(&data_bytes.to_le_bytes())?;

    for &s in samples {
        let clamped = s.clamp(-1.0, 0.99999988);
        let q = (clamped * 8_388_607.0).round() as i32;
        let b = q.to_le_bytes();
        w.write_all(&b[0..3])?;
    }
    w.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_pcm24_and_frame_range_streaming_match_exact() {
        let path = std::env::temp_dir().join("schwellwerk_test_pcm24_stream.wav");
        let orig: Vec<f32> = (0..2000)
            .map(|i| ((i as f32 * 0.037).sin()) * 0.85)
            .collect();
        write_wav_pcm24(&path, 48_000, 2, &orig).unwrap();

        let full = read_wav(&path).unwrap();
        let (hdr, prefix) = read_wav_prefix(&path, 0, 200).unwrap();
        assert_eq!(hdr.num_frames, 1000);
        assert_eq!(prefix.len(), 400);
        for (a, b) in prefix.iter().zip(&full.samples[..400]) {
            assert!((a - b).abs() < 1e-6);
        }

        // Stream middle range [200..450) directly from disk.
        let mut f = File::open(&path).unwrap();
        let mut raw = Vec::new();
        let mut slice = vec![0.0_f32; 250 * 2];
        let got = read_wav_frame_range(&mut f, &hdr, 200, 250, &mut raw, &mut slice).unwrap();
        assert_eq!(got, 250);
        for (a, b) in slice.iter().zip(&full.samples[400..900]) {
            assert!((a - b).abs() < 1e-6);
        }
        let _ = std::fs::remove_file(&path);
    }
}

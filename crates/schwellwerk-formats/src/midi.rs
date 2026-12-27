//! Zero-dependency Standard MIDI File (SMF Format 0 & 1) parser for live organ
//! playback and hands-free registration/voicing auditioning.

use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum MidiFileError {
    #[error("I/O error reading '{path}': {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("Invalid Standard MIDI File: {0}")]
    Invalid(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MidiTrackMsg {
    NoteOn { channel: u8, note: u8, velocity: u8 },
    NoteOff { channel: u8, note: u8 },
    ControlChange { channel: u8, cc: u8, value: u8 },
    ProgramChange { channel: u8, program: u8 },
}

/// Timestamped MIDI event ready for real-time playback (`time_secs` from start).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimedMidiEvent {
    pub time_secs: f64,
    pub msg: MidiTrackMsg,
}

#[derive(Debug, Clone)]
pub struct MidiSong {
    pub name: String,
    pub duration_secs: f64,
    pub events: Vec<TimedMidiEvent>,
}

fn read_u16_be(b: &[u8]) -> u16 {
    u16::from_be_bytes([b[0], b[1]])
}

fn read_u32_be(b: &[u8]) -> u32 {
    u32::from_be_bytes([b[0], b[1], b[2], b[3]])
}

fn read_vlq(data: &[u8], pos: &mut usize) -> Result<u32, MidiFileError> {
    let mut val = 0u32;
    for _ in 0..4 {
        if *pos >= data.len() {
            return Err(MidiFileError::Invalid("truncated VLQ".into()));
        }
        let byte = data[*pos];
        *pos += 1;
        val = (val << 7) | (byte & 0x7F) as u32;
        if byte & 0x80 == 0 {
            return Ok(val);
        }
    }
    Err(MidiFileError::Invalid("VLQ exceeds 4 bytes".into()))
}

/// Parse a Standard MIDI File (`.mid` / `.midi`, Format 0 or 1) into sorted,
/// tempo-mapped `TimedMidiEvent`s.
pub fn parse_midi_file(path: impl AsRef<Path>) -> Result<MidiSong, MidiFileError> {
    let path = path.as_ref();
    let bytes = std::fs::read(path).map_err(|source| MidiFileError::Io {
        path: path.display().to_string(),
        source,
    })?;
    let name = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("MIDI Song")
        .to_owned();
    parse_midi_bytes(&bytes, name)
}

pub fn parse_midi_bytes(bytes: &[u8], name: String) -> Result<MidiSong, MidiFileError> {
    if bytes.len() < 14 || &bytes[0..4] != b"MThd" {
        return Err(MidiFileError::Invalid("missing MThd header".into()));
    }
    let hdr_len = read_u32_be(&bytes[4..8]) as usize;
    if hdr_len < 6 || 8 + hdr_len > bytes.len() {
        return Err(MidiFileError::Invalid("invalid MThd length".into()));
    }
    let _format = read_u16_be(&bytes[8..10]);
    let num_tracks = read_u16_be(&bytes[10..12]) as usize;
    let division = read_u16_be(&bytes[12..14]);
    if division & 0x8000 != 0 || division == 0 {
        return Err(MidiFileError::Invalid(
            "SMPTE timecode division not supported".into(),
        ));
    }
    let ticks_per_quarter = division as f64;

    // Collect `(abs_tick, order, msg)` and tempo changes `(abs_tick, us_per_quarter)`.
    let mut raw_events: Vec<(u64, usize, MidiTrackMsg)> = Vec::new();
    let mut tempos: Vec<(u64, u32)> = vec![(0, 500_000)]; // default 120 BPM

    let mut pos = 8 + hdr_len;
    let mut order_seq = 0usize;

    for _ in 0..num_tracks {
        if pos + 8 > bytes.len() {
            break;
        }
        if &bytes[pos..pos + 4] != b"MTrk" {
            let chunk_len = read_u32_be(&bytes[pos + 4..pos + 8]) as usize;
            pos = (pos + 8).saturating_add(chunk_len);
            continue;
        }
        let trk_len = read_u32_be(&bytes[pos + 4..pos + 8]) as usize;
        pos += 8;
        let trk_end = (pos + trk_len).min(bytes.len());
        let trk = &bytes[pos..trk_end];
        pos = trk_end;

        let mut tp = 0usize;
        let mut abs_tick = 0u64;
        let mut running_status: u8 = 0;

        while tp < trk.len() {
            let Ok(delta) = read_vlq(trk, &mut tp) else {
                break;
            };
            abs_tick += delta as u64;
            if tp >= trk.len() {
                break;
            }

            let status = if trk[tp] & 0x80 != 0 {
                let b = trk[tp];
                tp += 1;
                if b < 0xF0 {
                    running_status = b;
                }
                b
            } else {
                running_status
            };

            if status == 0xFF {
                // Meta event
                if tp >= trk.len() {
                    break;
                }
                let meta_type = trk[tp];
                tp += 1;
                let Ok(len) = read_vlq(trk, &mut tp) else {
                    break;
                };
                let len = len as usize;
                if tp + len > trk.len() {
                    break;
                }
                if meta_type == 0x51 && len == 3 {
                    let us = ((trk[tp] as u32) << 16)
                        | ((trk[tp + 1] as u32) << 8)
                        | (trk[tp + 2] as u32);
                    if us > 0 {
                        tempos.push((abs_tick, us));
                    }
                }
                tp += len;
            } else if status == 0xF0 || status == 0xF7 {
                // SysEx
                let Ok(len) = read_vlq(trk, &mut tp) else {
                    break;
                };
                tp = (tp + len as usize).min(trk.len());
            } else {
                let kind = status & 0xF0;
                let ch = status & 0x0F;
                match kind {
                    0x80 | 0x90 | 0xA0 | 0xB0 | 0xE0 => {
                        if tp + 2 > trk.len() {
                            break;
                        }
                        let d1 = trk[tp] & 0x7F;
                        let d2 = trk[tp + 1] & 0x7F;
                        tp += 2;
                        let msg = match kind {
                            0x80 => Some(MidiTrackMsg::NoteOff {
                                channel: ch,
                                note: d1,
                            }),
                            0x90 if d2 == 0 => Some(MidiTrackMsg::NoteOff {
                                channel: ch,
                                note: d1,
                            }),
                            0x90 => Some(MidiTrackMsg::NoteOn {
                                channel: ch,
                                note: d1,
                                velocity: d2,
                            }),
                            0xB0 => Some(MidiTrackMsg::ControlChange {
                                channel: ch,
                                cc: d1,
                                value: d2,
                            }),
                            _ => None,
                        };
                        if let Some(m) = msg {
                            raw_events.push((abs_tick, order_seq, m));
                            order_seq += 1;
                        }
                    }
                    0xC0 | 0xD0 => {
                        if tp + 1 > trk.len() {
                            break;
                        }
                        let d1 = trk[tp] & 0x7F;
                        tp += 1;
                        if kind == 0xC0 {
                            raw_events.push((
                                abs_tick,
                                order_seq,
                                MidiTrackMsg::ProgramChange {
                                    channel: ch,
                                    program: d1,
                                },
                            ));
                            order_seq += 1;
                        }
                    }
                    _ => break,
                }
            }
        }
    }

    raw_events.sort_by_key(|&(t, seq, _)| (t, seq));
    tempos.sort_by_key(|&(t, _)| t);

    // Build tempo map segments `(start_tick, start_secs, secs_per_tick)`.
    let mut segments: Vec<(u64, f64, f64)> = Vec::new();
    let mut cur_tick = 0u64;
    let mut cur_secs = 0.0_f64;
    let mut cur_spt = 0.5 / ticks_per_quarter;
    segments.push((0, 0.0, cur_spt));
    for &(t_tick, us_per_q) in &tempos {
        if t_tick > cur_tick {
            cur_secs += (t_tick - cur_tick) as f64 * cur_spt;
            cur_tick = t_tick;
        }
        cur_spt = (us_per_q as f64 * 1e-6) / ticks_per_quarter;
        if let Some(last) = segments.last_mut()
            && last.0 == cur_tick
        {
            last.2 = cur_spt;
        } else {
            segments.push((cur_tick, cur_secs, cur_spt));
        }
    }

    let tick_to_secs = |tick: u64| -> f64 {
        let idx = segments
            .partition_point(|&(st, _, _)| st <= tick)
            .saturating_sub(1);
        let (st, ss, spt) = segments[idx];
        ss + (tick - st) as f64 * spt
    };

    let events: Vec<TimedMidiEvent> = raw_events
        .into_iter()
        .map(|(t, _, msg)| TimedMidiEvent {
            time_secs: tick_to_secs(t),
            msg,
        })
        .collect();
    let duration_secs = events.last().map(|e| e.time_secs).unwrap_or(0.0);

    Ok(MidiSong {
        name,
        duration_secs,
        events,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_minimal_smf_with_tempo_change() {
        // MThd: format 0, 1 track, 480 TPQ
        let mut smf: Vec<u8> = Vec::new();
        smf.extend_from_slice(b"MThd");
        smf.extend_from_slice(&6u32.to_be_bytes());
        smf.extend_from_slice(&0u16.to_be_bytes());
        smf.extend_from_slice(&1u16.to_be_bytes());
        smf.extend_from_slice(&480u16.to_be_bytes());

        // MTrk: NoteOn C4 @ t=0, NoteOff C4 @ t=480 (0.5 s @ 120 BPM)
        let mut trk: Vec<u8> = Vec::new();
        trk.extend_from_slice(&[0x00, 0x90, 60, 100]); // delta 0, NoteOn ch0 C4 vel 100
        trk.extend_from_slice(&[0x83, 0x60, 0x80, 60, 0]); // delta 480 (VLQ 0x83 0x60), NoteOff
        trk.extend_from_slice(&[0x00, 0xFF, 0x2F, 0x00]); // End of Track

        smf.extend_from_slice(b"MTrk");
        smf.extend_from_slice(&(trk.len() as u32).to_be_bytes());
        smf.extend_from_slice(&trk);

        let song = parse_midi_bytes(&smf, "Test".into()).unwrap();
        assert_eq!(song.events.len(), 2);
        assert!((song.events[0].time_secs - 0.0).abs() < 1e-6);
        assert!((song.events[1].time_secs - 0.5).abs() < 1e-6);
        assert_eq!(
            song.events[0].msg,
            MidiTrackMsg::NoteOn {
                channel: 0,
                note: 60,
                velocity: 100
            }
        );
    }
}

//! Organ sample-set and audio file format readers/writers for Schwellwerk.
//!
//! - [`wav`]: strict chunk-validated RIFF/WAVE reader (`fmt `, `data`, `smpl`
//!   loops & MIDI pitch metadata, `cue ` markers) and 24-bit/f32 WAV writer.
//! - [`odf`]: GrandOrgue `.organ` ODF importer -> typed [`schwellwerk_core::OrganDefinition`]
//!   with explicit [`odf::ImportReport`] (zero silent drops).

pub mod odf;
pub mod wav;

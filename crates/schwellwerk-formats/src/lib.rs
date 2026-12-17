//! Organ sample-set and audio file format readers/writers for Schwellwerk.
//!
//! - [`wav`]: strict chunk-validated RIFF/WAVE reader, header-only scanner,
//!   frame-range streamer, and 24-bit WAV writer.
//! - [`odf`]: GrandOrgue `.organ` ODF importer -> typed [`schwellwerk_core::OrganDefinition`]
//!   with explicit [`odf::ImportReport`] (zero silent drops).
//! - [`hauptwerk`]: Unencrypted Hauptwerk XML importer (expanded, compact, and CODM)
//!   with strict encrypted `.hbx`/`.hbw` refusal and 3D position preservation.

pub mod hauptwerk;
pub mod odf;
pub mod wav;

use hauptwerk::{HauptwerkError, import_hauptwerk_xml};
use odf::{ImportReport, OdfError, import_grandorgue_odf};
use schwellwerk_core::OrganDefinition;
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum OrganImportError {
    #[error(transparent)]
    GrandOrgue(#[from] OdfError),
    #[error(transparent)]
    Hauptwerk(#[from] HauptwerkError),
}

/// Auto-detect and import either a GrandOrgue `.organ` ODF or an unencrypted
/// Hauptwerk XML definition (`.Organ_Hauptwerk_xml`, `.CustomOrgan_Hauptwerk_xml`, `.xml`).
pub fn import_organ(
    path: impl AsRef<Path>,
) -> Result<(OrganDefinition, ImportReport), OrganImportError> {
    let p = path.as_ref();
    let is_xml = p
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|ext| {
            let l = ext.to_ascii_lowercase();
            l == "xml" || l.contains("hauptwerk") || l == "hbx"
        });
    if is_xml {
        Ok(import_hauptwerk_xml(p)?)
    } else {
        Ok(import_grandorgue_odf(p)?)
    }
}

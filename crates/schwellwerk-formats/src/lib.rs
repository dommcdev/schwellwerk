//! Organ sample-set and audio file format readers/writers for Schwellwerk.
//!
//! Supports:
//! - Unencrypted **Hauptwerk XML** (`.Organ_Hauptwerk_xml` expanded/compact/composite
//!   `_Include` and `.CustomOrgan_Hauptwerk_xml` CODM),
//! - **GrandOrgue ODF** (`.organ`) and **GrandOrgue Packages** (`.orgue` ZIP archives),
//! - Strict chunk-validated RIFF/WAVE header scanning & frame-range streaming,
//! - Native lossless **FLAC** (`.flac`) and **WavPack** (`.wv`) decoding.

pub mod grandorgue;
pub mod hauptwerk;
pub mod midi;
pub mod orgue;
pub mod wav;

pub use grandorgue::import_grandorgue_organ;
pub use hauptwerk::{HauptwerkError, ImportReport, import_hauptwerk_xml};
pub use orgue::import_orgue_package;
use schwellwerk_core::OrganDefinition;
use std::path::Path;

/// Import an unencrypted Hauptwerk XML organ definition, a GrandOrgue `.organ` ODF,
/// or a compressed GrandOrgue `.orgue` package into Schwellwerk's canonical `OrganDefinition`.
pub fn import_organ(
    path: impl AsRef<Path>,
) -> Result<(OrganDefinition, ImportReport), HauptwerkError> {
    let p = path.as_ref();
    if let Some(ext) = p.extension().and_then(|e| e.to_str()) {
        if ext.eq_ignore_ascii_case("organ") {
            return import_grandorgue_organ(p);
        }
        if ext.eq_ignore_ascii_case("orgue") {
            return import_orgue_package(p);
        }
    }
    import_hauptwerk_xml(p)
}

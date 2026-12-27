//! Organ sample-set and audio file format readers/writers for Schwellwerk.
//!
//! Supports:
//! - Unencrypted **Hauptwerk XML** (`.Organ_Hauptwerk_xml` expanded/compact/composite
//!   `_Include` and `.CustomOrgan_Hauptwerk_xml` CODM),
//! - **GrandOrgue ODF** (`.organ`),
//! - Strict chunk-validated RIFF/WAVE header scanning & frame-range streaming.

pub mod grandorgue;
pub mod hauptwerk;
pub mod midi;
pub mod wav;

pub use grandorgue::import_grandorgue_organ;
pub use hauptwerk::{HauptwerkError, ImportReport, import_hauptwerk_xml};
use schwellwerk_core::OrganDefinition;
use std::path::Path;

/// Import either an unencrypted Hauptwerk XML organ definition or a GrandOrgue `.organ` ODF
/// into Schwellwerk's canonical `OrganDefinition`.
pub fn import_organ(
    path: impl AsRef<Path>,
) -> Result<(OrganDefinition, ImportReport), HauptwerkError> {
    let p = path.as_ref();
    if p.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("organ"))
    {
        return import_grandorgue_organ(p);
    }
    import_hauptwerk_xml(p)
}

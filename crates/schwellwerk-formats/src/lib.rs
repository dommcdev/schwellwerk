//! Organ sample-set and audio file format readers/writers for Schwellwerk.
//!
//! Primary organ format: unencrypted **Hauptwerk XML** (`.Organ_Hauptwerk_xml`
//! expanded/compact/composite `_Include` and `.CustomOrgan_Hauptwerk_xml` CODM)
//! plus strict chunk-validated RIFF/WAVE header scanning & frame-range streaming.

pub mod hauptwerk;
pub mod wav;

pub use hauptwerk::{HauptwerkError, ImportReport, import_hauptwerk_xml};
use schwellwerk_core::OrganDefinition;
use std::path::Path;

/// Import an unencrypted Hauptwerk XML organ definition into `OrganDefinition`.
pub fn import_organ(
    path: impl AsRef<Path>,
) -> Result<(OrganDefinition, ImportReport), HauptwerkError> {
    import_hauptwerk_xml(path)
}

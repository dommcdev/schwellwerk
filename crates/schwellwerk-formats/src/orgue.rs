//! GrandOrgue `.orgue` organ package importer (ZIP archive with `organindex.ini` + `.organ` ODF).
//!
//! Extracts packages once into a content-addressed cache directory under
//! `$XDG_CACHE_HOME/schwellwerk/packages/` so subsequent loads are instant and the
//! real-time hybrid disk streamer (`StreamPool`) reads unpacked files directly with
//! zero ZIP decompression on the audio or streaming thread.

use crate::grandorgue::import_grandorgue_organ;
use crate::hauptwerk::{HauptwerkError, ImportReport};
use schwellwerk_core::OrganDefinition;
use std::fs::{self, File};
use std::io;
use std::path::{Component, Path, PathBuf};
use zip::ZipArchive;

fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325_u64;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

fn packages_cache_root() -> PathBuf {
    if let Ok(xdg) = std::env::var("XDG_CACHE_HOME")
        && !xdg.trim().is_empty()
    {
        return PathBuf::from(xdg).join("schwellwerk").join("packages");
    }
    if let Ok(home) = std::env::var("HOME")
        && !home.trim().is_empty()
    {
        return PathBuf::from(home)
            .join(".cache")
            .join("schwellwerk")
            .join("packages");
    }
    std::env::temp_dir().join("schwellwerk-packages")
}

/// Sanitize a ZIP entry path (converting Windows backslashes and rejecting `..` traversal).
fn sanitize_zip_relpath(raw: &str) -> Option<PathBuf> {
    let normalized = raw.replace('\\', "/");
    let mut out = PathBuf::new();
    for comp in Path::new(&normalized).components() {
        match comp {
            Component::Normal(seg) => out.push(seg),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    if out.as_os_str().is_empty() {
        None
    } else {
        Some(out)
    }
}

/// Parse `organindex.ini` (`[Organ001] Filename=...`) to locate the primary `.organ` ODF.
fn parse_organindex_primary_odf(root: &Path) -> Option<PathBuf> {
    let entries = fs::read_dir(root).ok()?;
    let mut index_path = None;
    for e in entries.flatten() {
        if e.file_name()
            .to_str()
            .is_some_and(|n| n.eq_ignore_ascii_case("organindex.ini"))
        {
            index_path = Some(e.path());
            break;
        }
    }
    let text = fs::read_to_string(index_path?).ok()?;
    let mut in_organ_sec = false;
    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.starts_with('[') && line.ends_with(']') {
            let sec = line[1..line.len() - 1].trim().to_ascii_lowercase();
            in_organ_sec = sec.starts_with("organ");
        } else if in_organ_sec
            && let Some((k, v)) = line.split_once('=')
            && k.trim().eq_ignore_ascii_case("Filename")
        {
            if let Some(rel) = sanitize_zip_relpath(v.trim()) {
                let cand = root.join(rel);
                if cand.is_file() {
                    return Some(cand);
                }
            }
        }
    }
    None
}

/// Recursively find the first `.organ` file in `dir` (sorted deterministically).
fn find_first_organ_file(dir: &Path) -> Option<PathBuf> {
    let mut stack = vec![dir.to_path_buf()];
    let mut found = Vec::new();
    while let Some(cur) = stack.pop() {
        let Ok(rd) = fs::read_dir(&cur) else {
            continue;
        };
        for entry in rd.flatten() {
            let p = entry.path();
            if p.is_dir() {
                stack.push(p);
            } else if p
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("organ"))
            {
                found.push(p);
            }
        }
    }
    found.sort();
    found.into_iter().next()
}

/// Import a GrandOrgue `.orgue` ZIP archive package into `OrganDefinition`.
pub fn import_orgue_package(
    path: impl AsRef<Path>,
) -> Result<(OrganDefinition, ImportReport), HauptwerkError> {
    let path = path.as_ref();
    let meta = fs::metadata(path).map_err(|source| HauptwerkError::Io {
        path: path.display().to_string(),
        source,
    })?;
    let mtime_secs = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let key_str = format!("{}|{}|{}", path.display(), meta.len(), mtime_secs);
    let hash = fnv1a_64(key_str.as_bytes());
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("organ")
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect::<String>();

    let cache_dir = packages_cache_root().join(format!("{stem}_{hash:016x}"));
    let sentinel = cache_dir.join(".extracted_ok");

    if !sentinel.is_file() {
        fs::create_dir_all(&cache_dir).map_err(|source| HauptwerkError::Io {
            path: cache_dir.display().to_string(),
            source,
        })?;
        let file = File::open(path).map_err(|source| HauptwerkError::Io {
            path: path.display().to_string(),
            source,
        })?;
        let mut archive = ZipArchive::new(file)
            .map_err(|e| HauptwerkError::Xml(format!("Invalid .orgue ZIP archive: {e}")))?;

        for i in 0..archive.len() {
            let mut entry = archive
                .by_index(i)
                .map_err(|e| HauptwerkError::Xml(format!("Failed reading .orgue entry {i}: {e}")))?;
            let Ok(entry_name) = entry.name() else {
                continue;
            };
            let Some(rel) = sanitize_zip_relpath(&entry_name) else {
                continue;
            };
            let out_path = cache_dir.join(rel);
            if entry.is_dir() {
                fs::create_dir_all(&out_path).map_err(|source| HauptwerkError::Io {
                    path: out_path.display().to_string(),
                    source,
                })?;
            } else {
                if let Some(parent) = out_path.parent() {
                    fs::create_dir_all(parent).map_err(|source| HauptwerkError::Io {
                        path: parent.display().to_string(),
                        source,
                    })?;
                }
                let mut out_file = File::create(&out_path).map_err(|source| HauptwerkError::Io {
                    path: out_path.display().to_string(),
                    source,
                })?;
                io::copy(&mut entry, &mut out_file).map_err(|source| HauptwerkError::Io {
                    path: out_path.display().to_string(),
                    source,
                })?;
            }
        }
        let _ = fs::write(&sentinel, b"ok");
    }

    let odf_path = parse_organindex_primary_odf(&cache_dir)
        .or_else(|| find_first_organ_file(&cache_dir))
        .ok_or_else(|| {
            HauptwerkError::Xml(format!(
                "No .organ ODF definition found inside package '{}'",
                path.display()
            ))
        })?;

    let (mut organ, report) = import_grandorgue_organ(&odf_path)?;
    organ.metadata.source_format = "GrandOrgue Package (.orgue)".into();
    Ok((organ, report))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wav::read_wav;
    use std::io::Write;

    #[test]
    fn imports_orgue_zip_package_with_wavpack_pipe_sample() {
        let dir = std::env::temp_dir().join("sw_orgue_pkg_test");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let pkg_path = dir.join("MiniBaroque.orgue");

        // Encode a 24-bit stereo WavPack (.wv) pipe sample using wavicle.
        let sr = 48_000u32;
        let frames = 1024usize;
        let mut pcm_i32 = Vec::with_capacity(frames * 2);
        for i in 0..frames {
            let v = ((2.0 * std::f64::consts::PI * 440.0 * i as f64 / sr as f64).sin()
                * 4_000_000.0)
                .round() as i32;
            pcm_i32.push(v);
            pcm_i32.push(-v / 2);
        }
        let wv_bytes = wavicle::encode_int(
            wavicle::EncodeParams {
                channels: 2,
                sample_rate: sr,
                bits_per_sample: 24,
            },
            &pcm_i32,
        )
        .expect("encode wavpack");

        let index_ini = "[Organ001]\nFilename=MiniBaroque.organ\n";
        let odf = r#"
[Organ]
ChurchName=Mini Baroque Package
NumberOfManuals=1
HasPedals=N
NumberOfWindchestGroups=1
NumberOfRanks=1

[WindchestGroup001]
Name=Main

[Rank001]
Name=Principal 8'
NumberOfLogicalPipes=1
FirstMidiNoteNumber=60
WindchestGroup=1
Pipe001=pipes\060-C.wv

[Manual001]
Name=Manual I
NumberOfLogicalKeys=61
FirstAccessibleKeyLogicalKeyNumber=1
FirstAccessibleKeyMIDINoteNumber=36
NumberOfAccessibleKeys=61
NumberOfStops=1
Stop001=001

[Stop001]
Name=Principal 8'
NumberOfRanks=1
Rank001=001
"#;

        {
            let f = File::create(&pkg_path).unwrap();
            let mut zw = zip::ZipWriter::new(f);
            let opts = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Deflated);
            zw.start_file("organindex.ini", opts).unwrap();
            zw.write_all(index_ini.as_bytes()).unwrap();
            zw.start_file("MiniBaroque.organ", opts).unwrap();
            zw.write_all(odf.as_bytes()).unwrap();
            zw.start_file("pipes/060-C.wv", opts).unwrap();
            zw.write_all(&wv_bytes).unwrap();
            zw.finish().unwrap();
        }

        let (organ, report) = crate::import_organ(&pkg_path).expect("import .orgue");
        assert_eq!(organ.metadata.name, "Mini Baroque Package");
        assert_eq!(organ.metadata.source_format, "GrandOrgue Package (.orgue)");
        assert_eq!(report.stops_imported, 1);

        let pipe_path = &organ.ranks[0].pipes[0].attacks[0].path;
        let decoded = read_wav(pipe_path).expect("decode .wv from extracted .orgue");
        assert_eq!(decoded.sample_rate, sr);
        assert_eq!(decoded.channels, 2);
        assert_eq!(decoded.num_frames(), frames);
        let expected_0 = pcm_i32[0] as f32 / (1u64 << 23) as f32;
        assert!((decoded.samples[0] - expected_0).abs() < 1e-6);

        let _ = fs::remove_dir_all(&dir);
    }
}

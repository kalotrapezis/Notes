//! Whole-vault backup: zips the entire data directory (`notes/`, `notes-md/`,
//! and anything else living beside them) into a single `.zip` the user can
//! stash somewhere safe. Read-only over the vault — it never touches the
//! originals.

use anyhow::{Context, Result};
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;
use zip::write::SimpleFileOptions;

/// A suggested backup filename, e.g. `notes-backup-2026-07-21.zip`. The date is
/// passed in rather than read from the clock so the caller stays in control
/// (and so this is testable).
pub fn suggested_filename(date: &str) -> String {
    format!("notes-backup-{date}.zip")
}

/// Writes a `.zip` of everything under `data_dir` to `dest`. Entry paths inside
/// the archive are relative to `data_dir`, so unzipping reproduces the vault
/// layout directly. Returns how many files were written.
pub fn export(data_dir: &Path, dest: &Path) -> Result<usize> {
    let file = File::create(dest)
        .with_context(|| format!("creating backup file {}", dest.display()))?;
    let mut zip = zip::ZipWriter::new(file);
    let options = SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);

    let mut count = 0;
    let mut buf = Vec::new();
    let mut stack = vec![data_dir.to_path_buf()];
    // Iterative walk so a deeply-nested vault can't blow the stack, and so a
    // single unreadable entry is skipped rather than aborting the whole backup.
    while let Some(dir) = stack.pop() {
        let entries = match std::fs::read_dir(&dir) {
            Ok(e) => e,
            Err(e) => {
                eprintln!("backup: skipping unreadable dir {}: {e}", dir.display());
                continue;
            }
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(rel) = path.strip_prefix(data_dir) else { continue };
            // Zip paths are always forward-slashed, regardless of platform.
            let name = rel.to_string_lossy().replace('\\', "/");
            let is_dir = entry.file_type().map(|t| t.is_dir()).unwrap_or(false);
            if is_dir {
                stack.push(path);
                continue;
            }
            let mut f = match File::open(&path) {
                Ok(f) => f,
                Err(e) => {
                    eprintln!("backup: skipping unreadable file {}: {e}", path.display());
                    continue;
                }
            };
            buf.clear();
            if let Err(e) = f.read_to_end(&mut buf) {
                eprintln!("backup: skipping file {} after read error: {e}", path.display());
                continue;
            }
            zip.start_file(&name, options)
                .with_context(|| format!("adding {name} to backup"))?;
            zip.write_all(&buf).with_context(|| format!("writing {name} to backup"))?;
            count += 1;
        }
    }
    zip.finish().context("finalising backup archive")?;
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(tag: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("sn-bk-{tag}-{}", crate::model::new_uuid()))
    }

    #[test]
    fn suggested_filename_uses_the_date() {
        assert_eq!(suggested_filename("2026-07-21"), "notes-backup-2026-07-21.zip");
    }

    #[test]
    fn export_captures_the_whole_tree_and_round_trips() {
        let src = tmp("src");
        std::fs::create_dir_all(src.join("notes/Work")).unwrap();
        std::fs::create_dir_all(src.join("notes-md")).unwrap();
        std::fs::write(src.join("notes/a.json"), b"{\"id\":\"a\"}").unwrap();
        std::fs::write(src.join("notes/Work/b.json"), "τίτλος".as_bytes()).unwrap();
        std::fs::write(src.join("notes-md/a.md"), b"# hi").unwrap();

        let dest = tmp("out").with_extension("zip");
        let n = export(&src, &dest).unwrap();
        assert_eq!(n, 3);

        // Re-open the archive and confirm every file survived with its bytes and
        // its vault-relative path — a backup that silently drops or corrupts a
        // note is worse than none.
        let mut zip = zip::ZipArchive::new(File::open(&dest).unwrap()).unwrap();
        let mut got = std::collections::BTreeMap::new();
        for i in 0..zip.len() {
            let mut e = zip.by_index(i).unwrap();
            let mut s = Vec::new();
            e.read_to_end(&mut s).unwrap();
            got.insert(e.name().to_string(), s);
        }
        assert_eq!(got.get("notes/a.json").map(|v| v.as_slice()), Some(&b"{\"id\":\"a\"}"[..]));
        assert_eq!(got.get("notes/Work/b.json").map(|v| v.as_slice()), Some("τίτλος".as_bytes()));
        assert_eq!(got.get("notes-md/a.md").map(|v| v.as_slice()), Some(&b"# hi"[..]));
        assert_eq!(got.len(), 3);
    }

    #[test]
    fn export_of_an_empty_vault_makes_a_valid_empty_zip() {
        let src = tmp("empty");
        std::fs::create_dir_all(&src).unwrap();
        let dest = tmp("emptyout").with_extension("zip");
        assert_eq!(export(&src, &dest).unwrap(), 0);
        // A zero-entry archive must still be a readable zip, not a truncated file.
        let zip = zip::ZipArchive::new(File::open(&dest).unwrap()).unwrap();
        assert_eq!(zip.len(), 0);
    }
}

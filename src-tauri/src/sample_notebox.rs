//! The bundled sample notebox.
//!
//! A small, complete notebox that shows InkyCap's features in use, for people
//! to explore and practise on. Its source is in
//! `documentation/sample-notebox/InkyCap-Sample-Notebox/` and it is embedded in
//! the binary with [`include_dir!`], like the user manual (see
//! [`crate::docs_manual`]). Unlike the manual, the copy written out belongs to
//! the user: it is an ordinary notebox, and edits to it are saved.

use std::path::{Path, PathBuf};

use include_dir::{include_dir, Dir};

static SAMPLE: Dir<'static> =
    include_dir!("$CARGO_MANIFEST_DIR/../documentation/sample-notebox/InkyCap-Sample-Notebox");

/// The note the sample opens on, relative to its root.
pub const START_NOTE: &str = "Start Here.typ";

/// A notebox's working folder.
const WORKING_DIR: &str = ".inkycap";

/// Entries in a notebox's `.inkycap/` folder that belong to one computer. They
/// exist in the source folder only if it was opened in InkyCap, and must not
/// reach anyone else's copy. The same entries are kept out of a collaborative
/// notebox's git history (see `git::backend`).
const PER_MACHINE_ENTRIES: &[&str] = &["local.json", "incoming"];

/// Write a copy of the sample notebox into `dest`, which must not exist yet.
/// Its parent folder must exist.
pub fn write_sample(dest: &Path) -> std::io::Result<()> {
    std::fs::create_dir(dest)?;
    extract(&SAMPLE, dest)
}

/// `parent/name`, or `parent/name 2`, `parent/name 3` and so on, whichever is
/// the first that doesn't exist, so creating the sample twice never writes
/// into an earlier copy.
pub fn unused_folder(parent: &Path, name: &str) -> PathBuf {
    let first = parent.join(name);
    if !first.exists() {
        return first;
    }
    (2u32..)
        .map(|n| parent.join(format!("{name} {n}")))
        .find(|candidate| !candidate.exists())
        .unwrap_or(first)
}

/// Whether an embedded path is per-machine state to leave out.
fn is_per_machine(path: &Path) -> bool {
    let mut parts = path.components();
    let in_working_dir = parts.next().is_some_and(|c| c.as_os_str() == WORKING_DIR);
    in_working_dir
        && parts
            .next()
            .is_some_and(|c| PER_MACHINE_ENTRIES.iter().any(|e| c.as_os_str() == *e))
}

/// Write every embedded file under `dest_root`, recursing into folders.
fn extract(dir: &Dir<'static>, dest_root: &Path) -> std::io::Result<()> {
    for file in dir.files() {
        if is_per_machine(file.path()) {
            continue;
        }
        let target = dest_root.join(file.path());
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(target, file.contents())?;
    }
    for sub in dir.dirs() {
        if is_per_machine(sub.path()) {
            continue;
        }
        extract(sub, dest_root)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_the_sample_with_its_start_note_and_setup() {
        let tmp = tempfile::tempdir().unwrap();
        let dest = tmp.path().join("Sample");
        write_sample(&dest).unwrap();

        assert!(dest.join(START_NOTE).is_file());
        assert!(dest.join("references.yml").is_file());
        assert!(dest.join(".inkycap").join("settings.json").is_file());
        assert!(dest.join(".inkycap").join("collections").is_dir());
    }

    #[test]
    fn refuses_to_write_into_an_existing_folder() {
        let tmp = tempfile::tempdir().unwrap();
        assert!(write_sample(tmp.path()).is_err());
    }

    #[test]
    fn picks_a_numbered_name_when_the_first_is_taken() {
        let tmp = tempfile::tempdir().unwrap();
        assert_eq!(
            unused_folder(tmp.path(), "Sample"),
            tmp.path().join("Sample")
        );
        std::fs::create_dir(tmp.path().join("Sample")).unwrap();
        std::fs::create_dir(tmp.path().join("Sample 2")).unwrap();
        assert_eq!(
            unused_folder(tmp.path(), "Sample"),
            tmp.path().join("Sample 3")
        );
    }

    #[test]
    fn leaves_out_per_machine_state() {
        assert!(is_per_machine(Path::new(".inkycap/local.json")));
        assert!(is_per_machine(Path::new(".inkycap/incoming/abc")));
        assert!(!is_per_machine(Path::new(".inkycap/settings.json")));
        assert!(!is_per_machine(Path::new("Notes/local.json")));
    }
}

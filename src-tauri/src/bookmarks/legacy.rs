//! One-time move of the bookmarks earlier versions kept for the whole app, in
//! `$CONFIG_DIR/inkycap/bookmarks.json`, into the `local.json` of the notebox
//! each one belongs to. Remove in late 2027, once everyone has run a version
//! with per-notebox bookmarks.
//!
//! A note, heading or collection bookmark goes to the notebox holding its file,
//! a saved Agenda view to the notebox it records, and a saved search, which
//! belongs to no notebox, to every notebox the app knows. The old file is then
//! renamed to `bookmarks.json.migrated`, which keeps any bookmark whose notebox
//! the app no longer knows. If a notebox can't be written, the old file stays
//! and the move is tried again at the next start; bookmarks already moved are
//! not added twice.

use std::path::{Path, PathBuf};

use super::{add_bookmark, relative_string, Bookmark, BookmarkKind};
use crate::storage::canonicalize_root;

/// Move the app-wide bookmarks into their noteboxes, if that hasn't happened
/// yet. Called once at startup.
pub fn migrate_app_wide_bookmarks() {
    let legacy = crate::app_paths::config_dir().join("bookmarks.json");
    if !legacy.exists() {
        return;
    }
    let roots: Vec<PathBuf> = crate::config::load_config()
        .notebox_registry
        .iter()
        .filter_map(|entry| canonicalize_root(Path::new(&entry.path)).ok())
        .collect();
    migrate_at(&legacy, &roots);
}

/// [`migrate_app_wide_bookmarks`] with the file and canonical notebox roots
/// passed in, for tests.
fn migrate_at(legacy: &Path, roots: &[PathBuf]) {
    let Ok(text) = std::fs::read_to_string(legacy) else {
        return;
    };
    // Read as plain JSON first: the old Agenda view entries carry a `notebox`
    // field that `BookmarkKind` no longer has.
    let entries: Vec<serde_json::Value> = serde_json::from_str(&text).unwrap_or_else(|e| {
        log::warn!("bookmarks: the app-wide bookmark file could not be read ({e})");
        Vec::new()
    });

    let mut all_written = true;
    for root in roots {
        let kinds: Vec<BookmarkKind> = entries
            .iter()
            .filter_map(|entry| bookmark_for(root, entry))
            .collect();
        if kinds.is_empty() {
            continue;
        }
        let written = crate::notebox_settings::update_local_state(root, |local| {
            for kind in kinds {
                add_bookmark(&mut local.bookmarks, kind);
            }
        });
        if let Err(e) = written {
            log::warn!("bookmarks: could not move bookmarks into a notebox ({e})");
            all_written = false;
        }
    }

    if all_written {
        let done = legacy.with_file_name("bookmarks.json.migrated");
        if let Err(e) = std::fs::rename(legacy, &done) {
            log::warn!("bookmarks: could not rename the app-wide bookmark file ({e})");
        }
    }
}

/// The old entry in its stored form for the notebox at `root`, or `None` when
/// it belongs to another notebox (or can't be read).
fn bookmark_for(root: &Path, entry: &serde_json::Value) -> Option<BookmarkKind> {
    let Bookmark { mut kind, .. } = serde_json::from_value(entry.clone()).ok()?;
    match &mut kind {
        BookmarkKind::Note { path, .. }
        | BookmarkKind::Heading { path, .. }
        | BookmarkKind::Collection { path, .. } => {
            *path = relative_string(root, Path::new(&*path))?;
        }
        BookmarkKind::AgendaView { .. } => {
            let notebox = entry.pointer("/data/notebox")?.as_str()?;
            if Path::new(notebox) != root {
                return None;
            }
        }
        BookmarkKind::Search { .. } => {}
    }
    Some(kind)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::to_frontend_string;

    fn stored(root: &Path) -> Vec<BookmarkKind> {
        crate::notebox_settings::load_local_state(root)
            .bookmarks
            .into_iter()
            .map(|b| b.kind)
            .collect()
    }

    fn path_of(kind: &BookmarkKind) -> Option<&str> {
        match kind {
            BookmarkKind::Note { path, .. }
            | BookmarkKind::Heading { path, .. }
            | BookmarkKind::Collection { path, .. } => Some(path),
            _ => None,
        }
    }

    #[test]
    fn each_bookmark_moves_to_its_own_notebox() {
        let config = tempfile::tempdir().unwrap();
        let a_dir = tempfile::tempdir().unwrap();
        let b_dir = tempfile::tempdir().unwrap();
        let a = canonicalize_root(a_dir.path()).unwrap();
        let b = canonicalize_root(b_dir.path()).unwrap();
        let fs = |p: &Path| to_frontend_string(p);

        let legacy = config.path().join("bookmarks.json");
        let entries = serde_json::json!([
            { "id": "bm-1", "type": "Note",
              "data": { "path": fs(&a.join("Daily/one.typ")), "name": "One" } },
            { "id": "bm-2", "type": "Collection",
              "data": { "path": fs(&b.join("Reading.collection")), "name": "Reading" } },
            { "id": "bm-3", "type": "AgendaView",
              "data": { "name": "Due", "notebox": fs(&b), "filter": "{}" } },
            { "id": "bm-4", "type": "Search", "data": { "query": "draft" } },
            { "id": "bm-5", "type": "Note",
              "data": { "path": "/somewhere/else/x.typ", "name": "X" } },
        ]);
        std::fs::write(&legacy, entries.to_string()).unwrap();

        migrate_at(&legacy, &[a.clone(), b.clone()]);

        let in_a = stored(&a);
        assert_eq!(in_a.len(), 2, "A gets its note and the search: {in_a:?}");
        assert_eq!(path_of(&in_a[0]), Some("Daily/one.typ"));
        assert!(matches!(&in_a[1], BookmarkKind::Search { query } if query == "draft"));

        let in_b = stored(&b);
        assert_eq!(
            in_b.len(),
            3,
            "B gets its collection, view and the search: {in_b:?}"
        );
        assert_eq!(path_of(&in_b[0]), Some("Reading.collection"));
        assert!(matches!(&in_b[1], BookmarkKind::AgendaView { name, .. } if name == "Due"));

        assert!(!legacy.exists(), "the old file is renamed once moved");
        assert!(config.path().join("bookmarks.json.migrated").exists());
    }

    #[test]
    fn running_again_adds_nothing_twice() {
        let config = tempfile::tempdir().unwrap();
        let a_dir = tempfile::tempdir().unwrap();
        let a = canonicalize_root(a_dir.path()).unwrap();
        let legacy = config.path().join("bookmarks.json");
        let entries = serde_json::json!([
            { "id": "bm-1", "type": "Note",
              "data": { "path": to_frontend_string(&a.join("one.typ")), "name": "One" } },
        ])
        .to_string();

        std::fs::write(&legacy, &entries).unwrap();
        migrate_at(&legacy, std::slice::from_ref(&a));
        // As after a start where another notebox couldn't be written.
        std::fs::write(&legacy, &entries).unwrap();
        migrate_at(&legacy, std::slice::from_ref(&a));

        assert_eq!(stored(&a).len(), 1);
    }
}

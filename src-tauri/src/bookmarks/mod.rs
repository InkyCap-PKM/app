//! Bookmarks: the user's quick-access list for one notebox.
//!
//! Each notebox keeps its own list in the per-machine `.inkycap/local.json`
//! ([`crate::notebox_settings::NoteboxLocalState::bookmarks`]), since which
//! notes someone bookmarks is their own choice and not shared with
//! collaborators. Paths are stored relative to the notebox root, with forward
//! slashes, so the list survives the notebox being moved; they cross IPC as
//! absolute paths ([`to_frontend`], [`to_stored`]).

mod legacy;

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::errors::{InkyCapError, Result};
use crate::storage::{to_frontend_string, validate_notebox_path};

pub use legacy::migrate_app_wide_bookmarks;

/// A single bookmark entry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bookmark {
    /// Unique identifier.
    pub id: String,
    /// The bookmark type and its associated data.
    #[serde(flatten)]
    pub kind: BookmarkKind,
}

impl BookmarkKind {
    /// The stored path for kinds that have one (`Note`, `Heading`,
    /// `Collection`), or `None` (`Search`, `AgendaView`). Mutable so a rename
    /// or move can update it.
    fn path_mut(&mut self) -> Option<&mut String> {
        match self {
            BookmarkKind::Note { path, .. }
            | BookmarkKind::Heading { path, .. }
            | BookmarkKind::Collection { path, .. } => Some(path),
            BookmarkKind::Search { .. } | BookmarkKind::AgendaView { .. } => None,
        }
    }

    /// Identity for keeping bookmarks unique: kinds with the same key point at
    /// the same target. Display fields (e.g. a note's `name`) are left out, so
    /// bookmarking the same file again is the same bookmark. `\u{1}` separates
    /// fields so values can't run together.
    fn dedupe_key(&self) -> String {
        match self {
            BookmarkKind::Note { path, .. } => format!("note\u{1}{path}"),
            BookmarkKind::Collection { path, .. } => format!("collection\u{1}{path}"),
            BookmarkKind::Heading { path, heading, .. } => {
                format!("heading\u{1}{path}\u{1}{heading}")
            }
            BookmarkKind::Search { query } => format!("search\u{1}{query}"),
            BookmarkKind::AgendaView { name, filter } => {
                format!("agenda\u{1}{name}\u{1}{filter}")
            }
        }
    }
}

/// The different kinds of bookmarks.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum BookmarkKind {
    /// A bookmarked note file.
    Note { path: String, name: String },
    /// A saved search query.
    Search { query: String },
    /// A specific heading within a note.
    Heading {
        path: String,
        name: String,
        heading: String,
    },
    /// A bookmarked collection (.collection file).
    Collection { path: String, name: String },
    /// A saved Agenda view: a named filter. `filter` is a JSON
    /// `AgendaFilterSnapshot`, whose shape is up to the frontend.
    AgendaView { name: String, filter: String },
}

/// The bookmarks as the frontend sees them: stored notebox-relative paths
/// turned into absolute paths under `canonical_root`.
pub fn to_frontend(canonical_root: &Path, bookmarks: &[Bookmark]) -> Vec<Bookmark> {
    bookmarks
        .iter()
        .cloned()
        .map(|mut bookmark| {
            if let Some(path) = bookmark.kind.path_mut() {
                *path = to_frontend_string(&canonical_root.join(&*path));
            }
            bookmark
        })
        .collect()
}

/// A bookmark from the frontend in its stored form: an absolute path turned
/// into one relative to `canonical_root`. Fails for a path outside the notebox.
pub fn to_stored(canonical_root: &Path, mut kind: BookmarkKind) -> Result<BookmarkKind> {
    if let Some(path) = kind.path_mut() {
        let resolved = validate_notebox_path(canonical_root, Path::new(&*path))?;
        *path = relative_string(canonical_root, &resolved).ok_or_else(|| {
            InkyCapError::InvalidPath("bookmark path is outside the notebox".to_string())
        })?;
    }
    Ok(kind)
}

/// `path` relative to `root` in stored form (forward slashes), or `None` when
/// it isn't inside `root`.
pub(crate) fn relative_string(root: &Path, path: &Path) -> Option<String> {
    path.strip_prefix(root).ok().map(to_frontend_string)
}

/// Add a bookmark and return its id. If an equivalent one exists (same path for
/// a note or collection, same query for a search, …), its id is returned and
/// nothing is added.
pub fn add_bookmark(bookmarks: &mut Vec<Bookmark>, kind: BookmarkKind) -> String {
    let key = kind.dedupe_key();
    if let Some(existing) = bookmarks.iter().find(|b| b.kind.dedupe_key() == key) {
        return existing.id.clone();
    }
    let id = format!("bm-{}", uuid_simple());
    bookmarks.push(Bookmark {
        id: id.clone(),
        kind,
    });
    id
}

/// Update bookmarks pointing at `old` to `new` after a file or folder is
/// renamed or moved: the file itself, or notes inside a moved folder. `old` and
/// `new` are in the stored form (notebox-relative, forward slashes). Returns
/// true if any changed.
pub fn rewrite_paths_for_rename(bookmarks: &mut [Bookmark], old: &str, new: &str) -> bool {
    let mut changed = false;
    for bookmark in bookmarks.iter_mut() {
        if let Some(path) = bookmark.kind.path_mut() {
            if let Some(rebased) = rebase_path(path, old, new) {
                *path = rebased;
                changed = true;
            }
        }
    }
    changed
}

/// `path` moved onto `new` if it equals `old` or is inside the `old/` folder,
/// otherwise `None`. Trailing slashes are ignored.
fn rebase_path(path: &str, old: &str, new: &str) -> Option<String> {
    let old = old.trim_end_matches('/');
    let new = new.trim_end_matches('/');
    if path == old {
        return Some(new.to_string());
    }
    path.strip_prefix(&format!("{old}/"))
        .map(|rest| format!("{new}/{rest}"))
}

/// Remove a bookmark by id. Returns true if found and removed.
pub fn remove_bookmark(bookmarks: &mut Vec<Bookmark>, id: &str) -> bool {
    let len = bookmarks.len();
    bookmarks.retain(|b| b.id != id);
    bookmarks.len() < len
}

/// Reorder a bookmark from one position to another.
pub fn reorder_bookmark(bookmarks: &mut Vec<Bookmark>, from: usize, to: usize) {
    if from >= bookmarks.len() || to >= bookmarks.len() {
        return;
    }
    let item = bookmarks.remove(from);
    bookmarks.insert(to, item);
}

/// Generate a simple unique id (timestamp + random suffix).
fn uuid_simple() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    format!("{:x}{:04x}", ts, rand_u16())
}

fn rand_u16() -> u16 {
    // Simple random using system time nanoseconds
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .subsec_nanos();
    (nanos & 0xFFFF) as u16
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(path: &str, name: &str) -> BookmarkKind {
        BookmarkKind::Note {
            path: path.to_string(),
            name: name.to_string(),
        }
    }

    #[test]
    fn re_bookmarking_same_file_is_a_silent_no_op() {
        let mut bookmarks = Vec::new();
        let first = add_bookmark(&mut bookmarks, note("a.typ", "A"));
        // Same path, even a different display name, must not create a second entry.
        let second = add_bookmark(&mut bookmarks, note("a.typ", "A renamed"));
        assert_eq!(bookmarks.len(), 1, "duplicate bookmark should not be added");
        assert_eq!(first, second, "should return the existing bookmark's id");
    }

    #[test]
    fn distinct_targets_still_add() {
        let mut bookmarks = Vec::new();
        add_bookmark(&mut bookmarks, note("a.typ", "A"));
        add_bookmark(&mut bookmarks, note("b.typ", "B"));
        add_bookmark(
            &mut bookmarks,
            BookmarkKind::Search {
                query: "todo".into(),
            },
        );
        assert_eq!(bookmarks.len(), 3);
    }

    #[test]
    fn heading_dedupe_is_per_heading() {
        let mut bookmarks = Vec::new();
        let mk = |heading: &str| BookmarkKind::Heading {
            path: "a.typ".into(),
            name: "A".into(),
            heading: heading.to_string(),
        };
        add_bookmark(&mut bookmarks, mk("Intro"));
        add_bookmark(&mut bookmarks, mk("Intro")); // duplicate
        add_bookmark(&mut bookmarks, mk("Methods")); // different heading, distinct
        assert_eq!(bookmarks.len(), 2);
    }

    #[test]
    fn rename_rebases_exact_match() {
        let mut bookmarks = vec![Bookmark {
            id: "bm-1".into(),
            kind: note("old.typ", "Old"),
        }];
        let changed = rewrite_paths_for_rename(&mut bookmarks, "old.typ", "new.typ");
        assert!(changed);
        assert_eq!(bookmarks[0].kind.path_mut().unwrap(), "new.typ");
    }

    #[test]
    fn folder_rename_rebases_children() {
        let mut bookmarks = vec![
            Bookmark {
                id: "bm-1".into(),
                kind: note("dir/child.typ", "Child"),
            },
            Bookmark {
                id: "bm-2".into(),
                kind: note("dir-sibling/other.typ", "Other"),
            },
        ];
        let changed = rewrite_paths_for_rename(&mut bookmarks, "dir", "renamed");
        assert!(changed);
        assert_eq!(bookmarks[0].kind.path_mut().unwrap(), "renamed/child.typ");
        // A sibling folder sharing the prefix `dir` must not be rebased.
        assert_eq!(
            bookmarks[1].kind.path_mut().unwrap(),
            "dir-sibling/other.typ"
        );
    }

    #[test]
    fn paths_are_stored_relative_and_shown_absolute() {
        let dir = tempfile::tempdir().unwrap();
        let root = crate::storage::canonicalize_root(dir.path()).unwrap();
        std::fs::create_dir(root.join("Literature")).unwrap();
        std::fs::write(root.join("Literature/a.typ"), "").unwrap();
        let absolute = to_frontend_string(&root.join("Literature/a.typ"));

        let stored = to_stored(&root, note(&absolute, "A")).unwrap();
        let BookmarkKind::Note { path, .. } = &stored else {
            panic!("kind changed");
        };
        assert_eq!(path, "Literature/a.typ");

        let shown = to_frontend(
            &root,
            &[Bookmark {
                id: "bm-1".into(),
                kind: stored,
            }],
        );
        let BookmarkKind::Note { path, .. } = &shown[0].kind else {
            panic!("kind changed");
        };
        assert_eq!(path, &absolute);
    }

    #[test]
    fn a_path_outside_the_notebox_is_refused() {
        let notebox = tempfile::tempdir().unwrap();
        let elsewhere = tempfile::tempdir().unwrap();
        let root = crate::storage::canonicalize_root(notebox.path()).unwrap();
        let outside = elsewhere.path().join("x.typ");
        std::fs::write(&outside, "").unwrap();
        assert!(to_stored(&root, note(&to_frontend_string(&outside), "X")).is_err());
    }

    #[test]
    fn rename_leaves_unrelated_and_pathless_bookmarks_alone() {
        let mut bookmarks = vec![
            Bookmark {
                id: "bm-1".into(),
                kind: note("keep.typ", "Keep"),
            },
            Bookmark {
                id: "bm-2".into(),
                kind: BookmarkKind::Search {
                    query: "old.typ".into(),
                },
            },
        ];
        let changed = rewrite_paths_for_rename(&mut bookmarks, "old.typ", "new.typ");
        assert!(!changed, "no bookmark points at the renamed path");
        assert_eq!(bookmarks[0].kind.path_mut().unwrap(), "keep.typ");
    }
}

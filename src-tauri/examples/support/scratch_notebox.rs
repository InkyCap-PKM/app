//! Throwaway copies of a notebox for developer tools, so a tool can open and
//! index a real notebox without touching it or the user's own settings and
//! caches. Shared by the examples through `#[path]`.

use std::path::Path;

/// Point InkyCap's config, cache and data folders at folders inside `scratch`,
/// so nothing is read from or written to the user's real ones. Call at the top
/// of `main`, before any other thread starts.
pub fn isolate_app_folders(scratch: &Path) {
    for (var, name) in [
        ("XDG_CONFIG_HOME", "config"),
        ("XDG_CACHE_HOME", "cache"),
        ("XDG_DATA_HOME", "data"),
    ] {
        let dir = scratch.join(name);
        std::fs::create_dir_all(&dir).expect("scratch folder");
        // Set before any thread starts, so no other code is reading the
        // environment at the same time.
        std::env::set_var(var, &dir);
    }
}

/// Copy every non-hidden file and folder from `from` into `to`, returning the
/// number of `.typ` notes copied. With `with_settings`, the notebox's own
/// `.inkycap` folder (stopwords, exclusion rules, templates) is copied too;
/// other hidden folders such as `.git` never are.
pub fn copy_notebox(from: &Path, to: &Path, with_settings: bool) -> usize {
    let mut notes = 0;
    let walker = walkdir::WalkDir::new(from).into_iter().filter_entry(|e| {
        let name = e.file_name().to_string_lossy();
        e.depth() == 0
            || !name.starts_with('.')
            || (with_settings && e.depth() == 1 && name == ".inkycap")
    });
    for entry in walker.filter_map(Result::ok) {
        let rel = entry.path().strip_prefix(from).expect("inside the notebox");
        let target = to.join(rel);
        if entry.file_type().is_dir() {
            std::fs::create_dir_all(&target).expect("create folder");
        } else if entry.file_type().is_file() {
            std::fs::copy(entry.path(), &target).expect("copy file");
            if target.extension().is_some_and(|e| e == "typ") && !rel.starts_with(".inkycap") {
                notes += 1;
            }
        }
    }
    notes
}

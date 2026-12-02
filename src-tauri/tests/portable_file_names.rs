//! Fails CI if a file in the repository has a name Windows can't create.
//!
//! Git refuses to check such a file out on Windows, which stops the Windows
//! installer build before it starts. Files under `documentation/` (the user
//! manual and the sample notebox) also reach users' noteboxes, where the same
//! name would break a copy on Windows.
//!
//! The rules are the ones the notebox name audit reports
//! (`commands::name_audit`), from the same helpers: no `< > : " | ? * \` or
//! control characters, no trailing dot or space, and no Windows device name
//! such as `CON` or `LPT1`.
//!
//! Only files git tracks are checked, since those are what a checkout writes.

use std::process::Command;

use inkycap_lib::backup::filename::{
    has_trailing_dot_or_space, is_windows_illegal_char, is_windows_reserved_stem,
};

/// Why Windows rejects `part` (one folder or file name), or `None` if it
/// doesn't.
fn windows_problem(part: &str) -> Option<String> {
    let illegal: Vec<String> = part
        .chars()
        .filter(|&ch| is_windows_illegal_char(ch))
        .map(|ch| format!("{ch:?}"))
        .collect();
    if !illegal.is_empty() {
        return Some(format!("contains {}", illegal.join(" ")));
    }
    if has_trailing_dot_or_space(part) {
        return Some("ends with a dot or space".to_string());
    }
    if is_windows_reserved_stem(part) {
        return Some("is a Windows device name".to_string());
    }
    None
}

#[test]
fn tracked_file_names_are_valid_on_windows() {
    let repo_root = concat!(env!("CARGO_MANIFEST_DIR"), "/..");
    // `-z` gives each path exactly as stored, NUL-separated, without quoting.
    let output = match Command::new("git")
        .args(["ls-files", "-z"])
        .current_dir(repo_root)
        .output()
    {
        Ok(out) if out.status.success() => out,
        // Built from a source archive rather than a git checkout: nothing to
        // check out, so nothing to check.
        _ => {
            eprintln!("skipping: not a git checkout");
            return;
        }
    };

    let listing = String::from_utf8(output.stdout).expect("git paths are UTF-8");
    let problems: Vec<String> = listing
        .split('\0')
        .filter(|path| !path.is_empty())
        .filter_map(|path| {
            // Git always separates folders with `/`, so a `\` is part of a name.
            path.split('/')
                .find_map(windows_problem)
                .map(|why| format!("{path}: {why}"))
        })
        .collect();

    assert!(
        problems.is_empty(),
        "these file names can't be created on Windows, so the Windows build \
         can't check them out. Rename them:\n{}",
        problems.join("\n")
    );
}

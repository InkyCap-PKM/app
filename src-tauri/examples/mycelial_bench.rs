//! Print what the Mycelial View suggests for chosen notes, with the parts of
//! each score, for tuning the analysis against a real notebox.
//!
//! Usage:
//!
//! ```sh
//! cargo run --release --example mycelial_bench -- [--depth N] /path/to/notebox NOTE...
//! ```
//!
//! Each `NOTE` is a path inside the notebox or part of a note's file name
//! (case is ignored; the shortest matching name wins). Depth defaults to 2, as
//! in the view.
//!
//! The notebox, with its `.inkycap` settings, is copied to a temporary folder,
//! and InkyCap's config, cache and data folders are pointed at temporary
//! folders too, so neither the notebox nor the user's real settings and caches
//! are touched. Everything is deleted when the run ends. The output quotes the
//! notes, so keep it on your own machine.
//!
//! For each potential page it prints the final score (scaled so the best is
//! 1.00) and the parts from `ScoreParts`, so a change to the scoring can be
//! judged by running the same notes before and after it.

use std::path::{Path, PathBuf};

use inkycap_lib::commands::mycelial::build_mycelial_data;
use inkycap_lib::state::AppState;

#[path = "support/scratch_notebox.rs"]
mod scratch_notebox;

const USAGE: &str = "usage: mycelial_bench [--depth N] <notebox folder> <note>...";

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut depth = 2;
    if let Some(i) = args.iter().position(|a| a == "--depth") {
        depth = args.get(i + 1).and_then(|d| d.parse().ok()).expect(USAGE);
        args.drain(i..=i + 1);
    }
    let mut args = args.into_iter();
    let source = args.next().map(PathBuf::from).expect(USAGE);
    let wanted: Vec<String> = args.collect();
    assert!(source.is_dir(), "not a folder: {}", source.display());
    assert!(!wanted.is_empty(), "{USAGE}");

    let scratch = tempfile::tempdir().expect("temporary folder");
    scratch_notebox::isolate_app_folders(scratch.path());
    let notebox = scratch.path().join("notebox");
    let notes = scratch_notebox::copy_notebox(&source, &notebox, true);
    eprintln!("copied {notes} notes to a temporary notebox; indexing…");

    let runtime = tokio::runtime::Runtime::new().expect("tokio runtime");
    runtime.block_on(async {
        let state = AppState::new();
        let session = state.session("mycelial-bench").await;
        session
            .open_notebox_fast(notebox.clone())
            .await
            .expect("open notebox");
        session.build_indexes().await.expect("build indexes");
        let root = session
            .get_storage()
            .await
            .expect("storage")
            .canonical_root()
            .to_path_buf();
        let all_notes = list_notes(&root);

        for query in &wanted {
            let Some(note) = find_note(&root, &all_notes, query) else {
                println!("\n=== no note matches \"{query}\"");
                continue;
            };
            let data = build_mycelial_data(&session, &note.to_string_lossy(), Some(depth))
                .await
                .expect("analysis");
            print_analysis(&root, &note, depth, &data);
        }
    });
}

/// Every `.typ` note in the notebox, outside hidden folders.
fn list_notes(root: &Path) -> Vec<PathBuf> {
    walkdir::WalkDir::new(root)
        .into_iter()
        .filter_entry(|e| e.depth() == 0 || !e.file_name().to_string_lossy().starts_with('.'))
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_file() && e.path().extension().is_some_and(|x| x == "typ"))
        .map(|e| e.into_path())
        .collect()
}

/// The note `query` names: a path inside the notebox, else the note with the
/// shortest file name containing it (ignoring case).
fn find_note(root: &Path, notes: &[PathBuf], query: &str) -> Option<PathBuf> {
    let direct = root.join(query);
    if direct.is_file() {
        return Some(direct);
    }
    let query = query.to_lowercase();
    notes
        .iter()
        .filter(|p| {
            p.file_stem()
                .is_some_and(|s| s.to_string_lossy().to_lowercase().contains(&query))
        })
        .min_by_key(|p| p.file_stem().map_or(0, |s| s.len()))
        .cloned()
}

fn print_analysis(
    root: &Path,
    note: &Path,
    depth: usize,
    data: &inkycap_lib::commands::mycelial::MycelialData,
) {
    let rel = note.strip_prefix(root).unwrap_or(note);
    println!(
        "\n=== {} (depth {depth}, {} notes indexed)",
        rel.display(),
        data.total_docs
    );

    println!("--- potential pages");
    println!(
        "{:>3}  {:<40} {:>5} {:>6} {:>8} {:>8} {:>6} {:>8} {:>5} {:>5}",
        "", "term", "score", "raw", "distinct", "presence", "focus", "specific", "boost", "notes"
    );
    for (i, c) in data.emergent_concepts.iter().enumerate() {
        let p = &c.score_parts;
        println!(
            "{:>3}  {:<40} {:>5.2} {:>6.3} {:>8.3} {:>8.3} {:>6.3} {:>8.3} {:>5.1} {:>5}",
            i + 1,
            c.term,
            c.score,
            p.raw,
            p.distinct,
            p.presence,
            p.focus,
            p.specificity,
            p.boost,
            c.mentions.len()
        );
        if let Some(m) = c.mentions.first() {
            println!("       {}", m.snippet);
        }
    }

    println!("--- latent links");
    for (i, l) in data.latent_links.iter().enumerate() {
        println!(
            "{:>3}  {:<40} -> {} ({:.2}, {} mentions)",
            i + 1,
            l.term,
            l.target_name,
            l.score,
            l.mentions.len()
        );
    }

    if !data.kindred_notes.is_empty() {
        println!("--- kindred notes");
        for k in &data.kindred_notes {
            println!(
                "     {} ({:.2}; shares {})",
                k.name,
                k.similarity,
                k.shared_terms.join(", ")
            );
        }
    }
}

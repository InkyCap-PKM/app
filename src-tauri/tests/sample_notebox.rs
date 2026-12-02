//! The bundled sample notebox must keep working as InkyCap and Typst change.
//! Its copy is written out the way "Create Sample Notebox" writes it, then:
//!
//! - every note compiles to PDF and to HTML, as the reading view and Journal
//!   Scroll compile it (with the bibliography and citation style added);
//! - every `@` reference is a work in the sample's bibliography or a label in
//!   its own note, so none is shown as plain text;
//! - every wikilink reaches a note, except the few the sample leaves unwritten
//!   on purpose to show unresolved links;
//! - every collection file parses.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use inkycap_lib::collection_parser::model::parse_collection_file;
use inkycap_lib::link_index::{note_stem, unresolved_links};
use inkycap_lib::sample_notebox::{write_sample, START_NOTE};
use inkycap_lib::storage::path::canonicalize_root;
use inkycap_lib::typst_pipeline::bibliography::{
    already_declares_bibliography, append_bibliography_call, escape_invalid_citations,
    extract_citations, load_library, with_default_style,
};
use inkycap_lib::typst_pipeline::compiler::{PdfStandardPreset, TypstCompiler};
use inkycap_lib::typst_pipeline::query::compile_and_query;

const WORKING_DIR: &str = ".inkycap";
const BIBLIOGRAPHY: &str = "references.yml";

/// Links the sample deliberately points at notes that don't exist yet, so the
/// Links panel and Mycelial View have something to offer.
const INTENTIONALLY_UNWRITTEN: &[&str] = &[
    "Linked notes in software",
    "Mundaneum",
    "Universal Decimal Classification",
    "Water clock",
];

fn collect_notes(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("read dir") {
        let entry = entry.expect("dir entry");
        let path = entry.path();
        if entry.file_name() == WORKING_DIR {
            continue;
        }
        if path.is_dir() {
            collect_notes(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("typ") {
            out.push(path);
        }
    }
}

/// A copy of the sample in a temporary folder, with the notebox library in
/// place as it is after the notebox is first opened.
fn written_sample() -> (tempfile::TempDir, PathBuf) {
    let tmp = tempfile::tempdir().expect("tempdir");
    let dest = tmp.path().join("Sample");
    write_sample(&dest).expect("write sample");
    let root = canonicalize_root(&dest).expect("canonical root");
    inkycap_lib::notebox_package::scaffold(&root);
    (tmp, root)
}

/// The note's source as the reading view compiles it: the notebox
/// bibliography appended when the note cites one of its works but declares no
/// bibliography, and a default citation style.
fn reading_view_source(source: &str, keys: &HashSet<String>) -> String {
    let cites = extract_citations(source).iter().any(|k| keys.contains(k));
    let declares = already_declares_bibliography(source);
    let mut out = source.to_string();
    if cites && !declares {
        out = append_bibliography_call(&out, BIBLIOGRAPHY);
    }
    if cites || declares {
        out = with_default_style(&out, "chicago-author-date");
    }
    out
}

#[test]
fn every_sample_note_compiles_and_cites_known_works() {
    let (_tmp, root) = written_sample();
    assert!(root.join(START_NOTE).is_file());

    let library = load_library(&root.join(BIBLIOGRAPHY)).expect("bibliography loads");
    let keys: HashSet<String> = library.iter().map(|e| e.key().to_string()).collect();

    let mut notes = Vec::new();
    collect_notes(&root, &mut notes);
    assert!(
        notes.len() > 40,
        "the sample should hold its full set of notes"
    );

    let mut compiler = TypstCompiler::new(root.clone());
    compiler.ensure_system_fonts();
    for path in &notes {
        let source = std::fs::read_to_string(path).expect("read note");
        let name = note_stem(path);

        assert_eq!(
            escape_invalid_citations(&source, &keys),
            source,
            "{name} has an @ reference that is neither a work in {BIBLIOGRAPHY} nor a label in the note"
        );

        let prepared = reading_view_source(&source, &keys);
        if let Err(diagnostics) = compiler.compile_pdf_diagnostics(
            path,
            prepared.clone(),
            PdfStandardPreset::Standard,
            false,
        ) {
            panic!("{name} failed to compile to PDF: {diagnostics:?}");
        }
        let html = compiler
            .compile_html(path, prepared)
            .unwrap_or_else(|e| panic!("{name} failed to compile to HTML: {e:?}"));
        assert!(
            html.ok && !html.recovered,
            "{name} compiled to HTML with problems: {:?}",
            html.diagnostics
        );
    }
}

#[test]
fn sample_wikilinks_reach_notes() {
    let (_tmp, root) = written_sample();
    let mut notes = Vec::new();
    collect_notes(&root, &mut notes);

    let mut compiler = TypstCompiler::new(root.clone());
    compiler.ensure_system_fonts();
    let links: Vec<(PathBuf, Vec<String>)> = notes
        .iter()
        .map(|path| {
            let source = std::fs::read_to_string(path).expect("read note");
            let result = compile_and_query(&mut compiler, path, source);
            (path.clone(), result.links)
        })
        .collect();

    let unresolved: Vec<String> = unresolved_links(
        links
            .iter()
            .map(|(path, targets)| (path, targets.as_slice())),
        &notes,
    )
    .into_iter()
    .map(|(_, name)| name.to_string())
    .filter(|name| !INTENTIONALLY_UNWRITTEN.contains(&name.as_str()))
    .collect();
    assert!(
        unresolved.is_empty(),
        "links to missing notes: {unresolved:?}"
    );
}

#[test]
fn sample_collections_parse() {
    let (_tmp, root) = written_sample();
    let dir = root.join(WORKING_DIR).join("collections");
    let mut count = 0;
    for entry in std::fs::read_dir(&dir).expect("collections folder") {
        let path = entry.expect("dir entry").path();
        let content = std::fs::read_to_string(&path).expect("read collection");
        let collection = parse_collection_file(&content)
            .unwrap_or_else(|e| panic!("{} doesn't parse: {e}", path.display()));
        assert!(
            !collection.views.is_empty(),
            "{} has no views",
            path.display()
        );
        count += 1;
    }
    assert_eq!(count, 3, "the sample ships three collections");
}

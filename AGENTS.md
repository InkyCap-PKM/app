# InkyCap — Agent Guidelines

> **Note:** This file is the canonical set of guidelines for every coding agent
> working on InkyCap, and the one to edit. [`CLAUDE.md`](CLAUDE.md) is a short
> stub that imports this file, because Claude Code only auto-loads a file named
> `CLAUDE.md`. There is no second copy to keep in sync.

## Project Overview

InkyCap is a Tauri-based, personal knowledge management-style **Typst editor** optimized for writing, academic, and research note-taking. Its distinguishing features include:

1. Reciprocal note-linking with wikilinks and automatic backlinks at the center of the navigation model
2. Typed, notebox-queryable metadata that's portable to any Typst tool (via the `inkycap-notebox` Typst package)
3. Three editor modes: source (full Typst), visual (WYSIWYM with fallback to raw markup), reading (rendered)
4. First-class bibliography with a dedicated References sidebar tab
5. Self-contained noteboxes that compile in any Typst environment and support collaboration
6. Academic publishing and research-specific workflows
7. First-class free-form writing options with a verse mode that respects idiosyncratic spacing.
8. Specialized modes for reviewing work in a timeline and exploring concepts that have not yet been created (ideation based on existing work).

## Critical Principles

### ⚑ Typst-first by default

**Before writing any new feature, function, conversion, or workflow, ask:
"can Typst do this natively?"** Native means: a built-in function, show
rule, set rule, label/query, package primitive, or behaviour of the
`typst` / `typst-pdf` / `typst-html` / `typst-syntax` crates. The
`inkycap-notebox` Typst package is a first-class extension surface — adding
a helper to `lib.typ` counts as the Typst-native answer.

This isn't a stylistic preference. Typst is the source of truth for the
document model, and code that reaches for it directly stays in sync as
Typst evolves; code that reimplements it drifts. 

The order of preference, strictly:

1. **Built-in Typst feature.** Show rule, set rule, `#metadata` + label
   + `query()`, `context`, the `typst::syntax` AST, `typst-pdf`'s own
   PDF/A and PDF/UA standards, etc.
2. **`inkycap-notebox` package extension.** Add a function to `lib.typ`
   so the Typst expression lives in `.typ` where it can be edited and
   tested. Rust then emits a single function call.
3. **Rust glue that orchestrates the above.** A thin layer that decides
   *when* to invoke a Typst feature, validates user input at trust
   boundaries, or threads per-notebox state — but doesn't reimplement
   parsing, evaluation, or layout work Typst already does.
4. **Custom non-Typst code, as a last resort.** Only when the native
   path is provably unreachable, *and* the gap is necessary to ship a
   feature that matters. When you take this step, write a comment at
   the call site naming what you considered and why it didn't work — so
   the next reader (and the next refactor pass) sees the reasoning, not
   just the workaround. Existing exceptions are tagged with the phrase
   "Per CLAUDE.md's Typst-first principle" so they're greppable.

Before building new things *in Rust or TypeScript*, stop and check because it is likely that Typst can already provide it.

### Typst-native syntax, not Markdown-translated

The visual editor recognizes Typst's own syntax (`*bold*`, `_italic_`, `= heading`, `- bullet`, `+ ordered`, `$math$`) without translation. Markdown shortcuts like `**bold**` or `# heading` are NOT supported. The only "translations" are a few explicit InkyCap shortcuts into function calls: `[[Name]]` → `#wikilink("Name")`, the `/` command palette, the typing shortcuts in [markdown-shortcuts.ts](src/editor/typst-decorations/markdown-shortcuts.ts) (`> ` → `#quote`, `+++` → `#line`, `++text++` → `#footnote`, `- [ ] ` → `#task`), and, in the visual editor only, a typed `<scheme>://` (any scheme but `http`/`https`) or `mailto:` → `#link("…")`, and a finished email address → `#link("mailto:…")` or fediverse handle → escaped `\@person\@server` ([url-typing.ts](src/editor/typst-decorations/url-typing.ts), [address-markup.ts](src/editor/typst-decorations/address-markup.ts)). That last one exists because Typst reads `//` after those schemes as a comment and `@` in a bare address as a reference. An `@` is never decided when typed, since a citation may sit straight after a word; the word is classified when it ends, from the references Typst parsed, and the `@` menu offers *E-mail address* and *Plain text* rows for an explicit choice. Undoing an email link leaves Typst's escaped plain-text form, `athena\@inkycap.org`. Each new shortcut is added to this list and to the user manual's typing-shortcut table.

### Visual editor as a user-friendliness tool

The visual editor exists to make the flow of writing with Typst markup easier, especially for users who are not well-versed in Typst. It is a tool *for the user*, not a faithful rendering engine and functionally more similar to a WYSIWYM tool. Decorations, pills, widgets, and layout choices should be judged by whether they reduce friction for the writer, not by whether they mirror the compiled output. 

### Tier 1 visual editor (CodeMirror Live Preview)

The visual mode is a CodeMirror 6 decoration layer over Typst source. The source remains Typst at all times. A ProseMirror-style hybrid is explicitly out of scope.

### Visual editor pill system

In the visual editor, all Typst function markup that is **not** in the simple direct-formatting set (bold `*...*`, italic `_..._`, headings `= ...`, lists `- ...`/`+ ...`) is hidden behind a **circled `#` pill** (`FuncPillWidget`). Clicking a pill (or right-clicking it) opens its menu, for every pill. The menu's *Edit source* dispatches the `expandFunc` effect, which reveals the raw Typst source for editing; when the cursor moves away, the pill collapses back.

- All pill instances must reuse `FuncPillWidget` and the single `expandFunc` effect / `expandedFuncField` StateField. No duplicating pill logic per function.
- Content-bracket functions (`strike`, `highlight`, `emph`, `strong`, `callout`, `quote`, `verse`) show pill + visible content when the cursor is on the line, and hide the markup entirely when the cursor is away.
- Block widget functions (`image`, `video`, `audio`) show pill + editable value on cursor line.
- Interactive functions (`wikilink`, `tag`, `link`) always render as semantic widgets (no pill).
- Citations (`@key`, `@key[…]`, `#cite(...)`) always render as one pill, labelled with the key and any page, whose menu sets the page and form ([citation-pill.ts](src/editor/typst-decorations/citation-pill.ts)).
- Unknown `#func[content]` calls use the same pill pattern via the default case.

### Metadata via the `inkycap-notebox` package

All notebox primitives (`note`, `tag`, `wikilink`, `link-ref`, `task`, `callout`, `annotation`, `verse`, `set-notebox`, among others) live in the `inkycap-notebox` Typst package. The app embeds [`inkycap-notebox/lib.typ`](inkycap-notebox/lib.typ) at build time and, each time a notebox opens, writes it to `.inkycap/notebox.typ` if the notebox's copy differs ([`notebox_package::scaffold`](src-tauri/src/notebox_package.rs)). That file is app-owned and overwritten on open, so edit `lib.typ`, never a notebox's copy. Notes auto-import via `#import "/.inkycap/notebox.typ": *`; the path carries no version. Backlink scanning, tag indexing, and properties all flow through `typst query` against stable labels (`<inkycap-note>`, `<inkycap-tag>`, `<inkycap-link>`).

Document properties are the typed arguments to a `#note(...)` call at the top of the file, optionally materialized via the inline property panel.

### Path arguments in note source are notebox-root-absolute

Any InkyCap code path that emits an `image`, `video`, `audio`, `read`, or
`bibliography` call into a note's source writes a path that starts with
`/` (the Typst "project root", which we configure to the notebox root).
Relative paths are tolerated when a user hand-authors them, but not emitted by InkyCap itself because they are fragile under note moves and break
under merged collection export. Drag-and-drop, paste-image, the `/`
command palette's image/video/audio entries, and markdown notebox import all
funnel attachments into `settings.files.attachment_folder` and emit
`#image("/<folder>/<file>")`-shaped calls. When inlining a note's
content into a synthetic document or
when moving a note, any remaining relative path is rebased
via `src-tauri/src/typst_pipeline/path_rebase.rs` — the single
AST-based rewriter that all such call sites share.

### Architectural extensibility

- All file I/O goes through a `NoteboxStorage` trait (prepares for sync backends)
- An event bus carries all significant app events (prepares for plugin hooks)
- A `LinkIndex` tracks forward/backward links between notes (backed by `typst query`)
- Extension points are defined as an enum even before runtime loading exists

### No stopgaps; plan for long-term correctness

There is no urgency to deliver partial work nor fill functional voids with stopgaps, nor land usability features at the expense of cleaner long-term design.

Don't introduce code, scaffolding, or feature shims purely to make the in-progress build *feel* finished. Prefer the choice that minimizes total rework even if that means a current task looks less complete on its own.

This principle does *not* override the engineering directives below. Long-term correctness includes correct, secure, maintainable code.

## Engineering Directives

InkyCap is built to be picked up and extended by future human contributors who haven't seen previous AI-assisted work or "conversations". The following principles apply to every change, and override speed of delivery when in tension. Code must not ship if it later proves unmaintainable, insecure, or unable to grow with the project.

### Maintainability & clarity
- Optimize for the next reader. Names, module boundaries, and control flow should be legible without tribal knowledge or chat-log archaeology.
- Prefer obvious code over clever code. Reach for an abstraction only when a second concrete caller exists — speculative generality is a tax.
- One file, one responsibility.
- Public APIs (Tauri commands, trait methods, exported TS) carry doc comments stating intent and invariants. Internal code stays self-evident through naming.
- Ensure that code comments are worded in plain language without jargon. Keep comments concise and appropriately descriptive or explanatory without recounting the history or decision-making process. Focus on the information someone would need to know to use, modify, or otherwise meaningfully work with that code.
- Tests cover load-bearing invariants — source↔visual round-trip, `#note(...)` property preservation, `typst query` label stability — at the unit level. They double as executable documentation.
- Avoid creating duplications of code, unless there is a justifiable and necessary reason. Reuse existing code when reasonable. 
- Do not create new CSS where styles exist that should be used repeatedly for the same and consistent UI elements. There should be a valid, justifiable, and necessary reason otherwise.
- Avoid hard-coding values into user interface elements, keep them dynamic and responsive to the user's system's affordances wherever possible.

### Modularity & extensibility
- Architectural seams (`NoteboxStorage`, event bus, `LinkIndex`, extension enums) must hide their implementations behind stable interfaces. Swapping a sync backend or compile path should not ripple into callers.
- New features land as composable units (CodeMirror extensions, notebox commands, event-bus subscribers), not as edits scattered through unrelated modules.
- Define extension shapes (traits, event types, enum variants) early even if no runtime loader exists yet — future plugins should slot in additively, not via breaking changes.
- Cross-cutting concerns (logging, error reporting, i18n) flow through dedicated layers.

### Performance & efficiency
- The Typst compile loop is the hot path. Incremental compilation, debounced edits, and cached `typst query` results are the default.
- Noteboxes of thousands of notes must remain responsive. Iterate, stream, and index — don't load whole noteboxes into memory when an iterator suffices.
- Instrument key paths (compile time, query time, indexer time) from the outset so regressions surface before users notice.
- Frontend: keep Solid.js signals granular and CodeMirror decoration updates incremental. Avoid full re-renders on every keystroke.

### Security & privacy
- InkyCap is local-first. No telemetry, analytics, or remote logging by default. Notebox contents never leave the user's device unless they explicitly opt into a sync backend.
- Treat note contents and filesystem paths as sensitive. They may not appear in any outbound request (e.g. crash reports or error telemetry, should those ever exist).
- Tauri capabilities use the narrowest allowlist that works. Filesystem access stays scoped to the active notebox root; commands exposed to the frontend follow the principle of least privilege.
- Validate untrusted input at every boundary — notebox content can come from other tools, imported packages, or shared noteboxes. Never `eval` user content; never shell-out with unsanitized paths; sanitize anything that flows into a renderer.
- Vet dependencies before adding them. Prefer narrow, well-maintained crates and npm packages over kitchen-sink frameworks. Supply chain is a security surface; review transitive dependencies on additions.
- When considering and working on sync functionality, end-to-end encryption is the design baseline. Architect interfaces (`NoteboxStorage`, sync transport) so an encryption layer can be inserted without redesign.

## Technology Stack

- **Backend:** Rust with Tauri v2
- **Frontend:** TypeScript, Solid.js, CodeMirror 6
- **Typst pipeline:** `typst` Rust crate for compilation and `typst query` for metadata extraction
- **Language server:** Tinymist sidecar binary for code-mode autocomplete
- **Bibliography:** Native Typst BibTeX/Hayagriva via `#bibliography(...)` and Zotero integration

## Directory Structure

```
/                              Project root
├── AGENTS.md                  This file: guidelines for all coding agents
├── CLAUDE.md                  Stub that imports AGENTS.md for Claude Code
├── inkycap-notebox/             Typst package bundled into noteboxes
├── scripts/                   Build/setup scripts (e.g. Tinymist downloader)
├── src-tauri/                 Rust backend
└── src/                       Solid.js frontend
```

## Coding Standards

### Rust
- Use `Result<T, E>` for all fallible operations — no unwrap in production paths
- Prefer structured error types over string errors
- All Tauri commands should be async where I/O is involved
- File paths handled with `std::path::PathBuf`, not string manipulation
- The `NoteboxStorage` trait is the only interface for file I/O — never bypass it
- **UTF-8 correctness in string transforms.** Note content is full of multi-byte
  characters (em-dashes, smart quotes, accented Latin, CJK, RTL scripts). When
  transforming a `&str`, never construct the output by pushing individual `u8`
  bytes through `as char` — that casts each byte to a Latin-1 codepoint and
  shreds anything multi-byte. Use one of these patterns instead:
  - **Slice copy**: walk the source by byte position to find ASCII delimiters,
    then `out.push_str(&content[a..b])`. Safe because ASCII bytes never appear
    inside multi-byte UTF-8 sequences, so the byte indices land on char
    boundaries.
  - **Char iteration**: `text.chars()` or `text.char_indices()` for codepoint-
    by-codepoint work.
  - **Byte buffer**: stay in `Vec<u8>` for the whole transform, then reassemble
    via `String::from_utf8` / `from_utf8_lossy` once.

  Never mix a `Vec<char>` index with byte slicing of the same source — the two
  index spaces diverge the moment a non-ASCII character appears, and you'll
  either panic on a non-char-boundary slice or silently misalign. The
  integration test `src-tauri/tests/utf8_safety.rs` greps the source tree for
  `as char` and fails CI if it reappears; if you have a genuinely safe use,
  append `// utf8-safe: <one-line reason>` to the line.
- **Path stringification across the IPC boundary.** Every `Path` that crosses
  from Rust to the frontend — `FileTreeNode.path`, `NoteboxInfo.path`, file
  watcher event payloads, mycelial graph node IDs, collection rows,
  property values like `file.path`, link/backlink/alias lists, anything the
  webview will eventually compare with `===` or `startsWith` — must flow
  through [`crate::storage::to_frontend_string`](src-tauri/src/storage/path.rs).
  Plain `path.display().to_string()` produces OS-native output:
  `std::fs::canonicalize` on Windows prepends a `\\?\` UNC verbatim prefix,
  and `Display` preserves `\` separators. The frontend then silently
  mis-compares those paths against other path sources that don't carry the
  same shape, and you get the kind of cross-platform bug where everything
  works on Linux/macOS but the status bar, "Reveal in file tree", and
  Mycelial View all silently misbehave on Windows. `to_frontend_string`
  strips the verbatim prefix and normalizes to forward slashes — one
  canonical shape, identical on every OS. `canonicalize_root` and
  `validate_notebox_path` strip the same prefix internally so all
  `PathBuf`s the backend derives from the notebox root stay consistent
  too. The integration test `src-tauri/tests/path_safety.rs` greps for
  `.display().to_string()` and fails CI if it reappears; legitimate
  non-IPC uses (error messages, subprocess `argv`, the helper itself)
  opt out with `// path-stringification-ok: <one-line reason>`.

  On the frontend, comparisons that mix paths from different sources
  (tabs, file tree, search hits, mycelial nodes) should run through
  [`normalizePath` / `pathEquals` / `pathStartsWith`](src/lib/paths.ts).
  Calling them on already-canonical paths is a no-op, so wrapping
  comparisons in them costs nothing and immunizes the frontend against
  a future regression on either side of the IPC boundary. They are
  read-only helpers — do not rewrite paths for round-tripping back to
  Rust; the backend accepts either separator via `PathBuf::from`.
- **Path rewriting takes notebox-relative input.** The frontend sends absolute
  paths, `sanitize_notebox_arg` does not make them relative, and
  `list_files` returns canonical absolute paths. Before calling
  `path_rebase` or stripping a root, convert with
  `file_ops::notebox_relative_path`, and strip `storage.canonical_root()`,
  never the session's `notebox_root` (the two differ under symlinks).
  Otherwise the rewrite silently does nothing. Tests for path-rewriting code
  include at least one absolute-path input.
- **Every note mutation goes through `reindex_note`**, so the link index,
  search, properties and metadata cache stay in step.
- **A new frontend setting needs its Rust field too.** `settings.rs` mirrors
  the settings structs and serde drops unknown fields, so a setting added only
  in TypeScript is lost on the next save. Add its row to the Settings search
  list in `src/components/settings/search-index.ts` as well, so it can be found.
- **New startup resources need a CSP entry.** A wasm fetch, worker or new
  origin loaded at startup must be allowed in `app.security.csp` in
  `tauri.conf.json`. `tauri dev` doesn't enforce that policy and packaged
  builds do, so a missing entry shows up only as a blank window in a release
  build. To reproduce, serve the built `dist/` with the production CSP as a
  response header in a headless browser.

### TypeScript / Frontend
- TypeScript strict mode
- Solid.js stores for state; keep simple, avoid over-engineering
- CodeMirror extensions modular: one file per extension/feature in `src/editor/typst-decorations/`
- IPC calls go through the typed API layer in [src/lib/ipc.ts](src/lib/ipc.ts), never raw `invoke()`
- **Solid.js gotchas.**
  - Keep `on*` handler values a bare function or an arrow that branches in
    its body. A computed handler (`onKeyDown={cond ? undefined : fn}`) makes
    Solid rebuild the whole enclosing block whenever its inputs change,
    replacing a focused `<input>` mid-keystroke. The test "keeps the filter
    box (and the focus in it) while typing" in
    `MultiSelectPicker.test.tsx` shows how to guard against it.
  - A `ref` runs once, when the element is created. Inside a non-keyed
    `<Show>` a new value reuses the element, so DOM filled from reactive data
    in a ref goes stale; fill it in a `createEffect`. A ref also runs before
    the element is attached, so `closest()` there returns null.
- **Whole-document replacements carry `externalReload`.** Any CodeMirror
  transaction that replaces the whole document must add the
  `externalReload.of(true)` annotation (or use the editor handle's
  `setText`, which does). Without it, the protected-range change filters
  keep the old header lines and shred the new text.
- **Decorations that can land on half-typed markup must not move text.**
  A mark over something the user may be mid-way through typing (`$` math,
  backticks) may change colour but never layout (display, padding, margins,
  height, font size); underlines that must not shift text are drawn as a
  CodeMirror layer, not a mark. `math-equation.test.ts` guards the math rules.
- **Paste handlers read pasted text through `pastedText`** in
  [clipboard-source.ts](src/editor/typst-decorations/clipboard-source.ts), not
  `clipboardData.getData("text/plain")`. A copy from the visual editor puts
  the text as it reads (escape backslashes dropped) on `text/plain` and the
  Typst source under a private type; `pastedText` returns the source, so a
  paste within InkyCap keeps the escapes. The verse editor, which edits
  display text rather than markup, is the one exception.
- **File dialogs take their starting folder from
  [src/lib/dialog-defaults.ts](src/lib/dialog-defaults.ts)**
  (`exportDefault`, `noteboxRootDefault`, `homeDirDefault`, `backupDefault`);
  don't inline `homeDir()` or pass a bare file name.
- **CM6 widgets that embed editable elements (contentEditable,
  `<textarea>`, `<input>`) need a small but specific recipe to behave
  correctly.** Skipping any one of these produces classic symptoms:
  scrambled or reversed typing, characters routed adjacent to the
  widget instead of inside it, focus stolen back to the source area.

  **1. Atomic wrap.** `wrap.contentEditable = "false"` on the outer
  widget element. CM6 keys off this to treat the widget as atomic
  (MutationObserver leaves it alone, selection normalization rounds
  to widget boundaries). The inner editable element overrides
  hierarchically with `contentEditable="true"` and accepts input
  normally.

  **2. Focus routing on insertion (a recurring problem).** The
  `contentEditable="false"` wrap is necessary but not sufficient on
  its own — when a user inserts the widget via a command palette,
  paste, or any path that leaves the CM cursor inside the widget's
  range without a click, **CM's contentDOM still has focus, not the
  inner editable element**. Keystrokes go to CM's input handler and
  land at CM's logical cursor (which sits at a stable
  widget-boundary position because the inner range is atomic),
  producing the prepend/reverse-typing pattern. The widget's `toDOM`
  must detect this case and transfer focus into the inner editable:

  ```ts
  toDOM(view: EditorView) {
    // … build wrap, pill, input element …
    const sel = view.state.selection.main;
    if (sel.empty && sel.head >= bodyFrom && sel.head <= bodyTo) {
      queueMicrotask(() => {
        if (!document.body.contains(input)) return;
        input.focus({ preventScroll: true });
        // Place caret where typing should resume (often end-of-content):
        const r = document.createRange();
        r.selectNodeContents(input);
        r.collapse(false);
        const s = window.getSelection();
        s?.removeAllRanges(); s?.addRange(r);
      });
    }
    return wrap;
  }
  ```

  Without this, `/verse`-then-type (or any equivalent flow) produces
  the scrambled-output bug even though clicking into the widget then
  typing works fine. The user has no way of knowing they need to click
  first — fix it at the widget level.

  **3. Dispatch on `blur`, not on `input`.** Input-dispatch tears the
  widget DOM down mid-keystroke (rebuild race). Sync the source once
  when focus leaves the input element.

  **4. Stop propagation of input-family events** (`beforeinput`,
  `input`, `compositionstart/update/end`, `keydown`, `mousedown`) on
  the inner input element. Defense in depth on top of (1).

  **5. Broad `ignoreEvent: () => true`** at the decoration level.

  Canonical reference: [VerseWidget](src/editor/typst-decorations/widgets.ts).

  **Nested CodeMirror views.** A widget that needs real Typst editing inside
  it (inline markup, wikilinks, the `/` palette, suggestions) mounts a
  nested `EditorView` over a mirrored copy of the note rather than a
  contentEditable, with everything outside its range hidden and locked and
  changes forwarded both ways. The table cell editor in
  [table-cell-editor.ts](src/editor/typst-decorations/table-cell-editor.ts)
  is the reference: idle cells are painted from the note's own decorations,
  one cell at a time hosts the editor, and
  [TableWidget](src/editor/typst-decorations/table-widget.ts) implements
  `updateDOM` so a keystroke updates the table in place instead of
  rebuilding it around the editor. One sharp edge: whenever the note's
  editor redraws the line holding a widget, it takes the widget's DOM out
  of the line and puts it back, and WebKit drops focus to `body` the moment
  the focused nested editor leaves the document. Every outer update while a
  nested editor has focus must therefore be followed by restoring that
  focus (see `cellEditorSync` in
  [visual-tables.ts](src/editor/typst-decorations/visual-tables.ts)).
  jsdom does not model this, so verify such flows in a real WebKitGTK view.

### UI typography
- **Never use `text-transform: uppercase` or `font-variant: small-caps` for headings, section labels, or category headers.** All UI text stays mixed-case as authored.
- Instead, distinguish heading/label elements with `font-weight: 600`, subtle `letter-spacing` (0.3–0.5px), muted color (`--fg-muted` / `--fg-dim`), or a border/background — not capitalization transforms.
- This applies everywhere: sidebar headings, settings section labels, command palette categories, diagnostic badges, collection metadata labels.

### Buttons, badges, inputs (shared utilities)
- Text/action buttons use the **`.btn`** utility + a variant
  (`.btn--primary/--secondary/--danger/--ghost`, plus `.btn--sm`). Do
  **not** author a new `*__btn` class for an action button. Square
  icon-only buttons use **`.ui-icon-btn`** (canonical). Small labels/chips
  use **`.badge`** (+ `--accent/--danger/--count`).
- Geometry and colour come from token scales in
  [src/styles/themes.css](src/styles/themes.css): radius
  (`--radius-sm/md/lg`), spacing (`--space-1…6`), `--btn-*`,
  `--focus-ring`, motion (`--ease-out`, `--dur-fast/base`), elevation
  (`--surface-0/1/2`). **Never hardcode a radius, padding, colour, or
  transition** — reach for the scale. Icon buttons and other small
  controls use `--radius-control`, an alias of `--radius-sm` (4px); full
  buttons, tabs and cards use `--radius-md` (7px).
- Full reference, conventions, and recorded decisions (corner radii,
  deferred density toggle, no frosted surfaces):
  [documentation/developer/ui-styling.md](documentation/developer/ui-styling.md).

### UI surfaces (menus, popups, dialogs)
- Floating, transient surfaces — context menus, dropdowns, command/`/`
  palettes, suggestion & autocomplete popups, hover preview tooltips,
  the visual-editor pill menu, floating toolbars — use the **`--popup-*`**
  tokens (`--popup-bg`, `--popup-border-color`, `--popup-radius`,
  `--popup-shadow`, `--popup-padding-block`, `--popup-item-padding`).
- Centered, backdropped, dismiss-to-continue dialogs — Settings,
  Composer, Export, Quick Open, command palette overlay, the busy
  overlay — use the **`--modal-*`** tokens (`--modal-bg`,
  `--modal-border-color`, `--modal-radius`, `--modal-shadow`,
  `--modal-backdrop`).
- Stacking is the three-tier scale: **`--z-menu` < `--z-modal` <
  `--z-toast`**. Never invent a raw `z-index` for these elements.
- **Never hardcode a popup or modal background, border, radius, shadow,
  or z-index.** The distinction is by element *role*, not by where on
  screen it is triggered — a menu is a menu whether it opens from a
  sidebar or inside the editor. Tokens are defined and documented in
  [src/styles/themes.css](src/styles/themes.css); they work in plain
  CSS, CodeMirror `EditorView.theme` objects, and inline `style`
  strings alike. Adding a new menu means referencing them, not copying
  literal values from a neighbour.
- **Keyboard control of menus comes from one place,**
  [src/lib/menu-nav.ts](src/lib/menu-nav.ts). A new menu gets arrow keys,
  Home/End and Enter by using one of the container/item class pairs in its
  `MENU_SURFACES` list (`.context-menu` / `.context-menu__item` is the usual
  one); don't add per-menu arrow handling. The keyboard highlight is the
  `.is-kbd-active` class, not `:focus-visible`.
- **Panes sit flush under the shared header band.** A new pane starts with a
  section header row, or puts `.pane-top-inset` on its root; never add top
  padding to a pane root.

### Internationalization (i18n)
- **Every user-facing string flows through the locale seam** in
  [src/lib/i18n.ts](src/lib/i18n.ts) — JSX text, `title`/`placeholder`/
  `aria-label`/`alt` attributes, toast/dialog/confirm messages, command titles.
  No hardcoded English reaches the DOM. Two faces: components use
  `const t = useI18n();` (reactive — live-updates on language switch); CM6
  extensions, stores, and the command registry use the static `import { t }`
  and refresh out-of-band off `localeVersion()`.
- **Strings live in flat `src/locales/<code>.json`**, keyed by dotted ID and
  namespaced by FEATURE AREA (`settings.*`, `collection.*`, `errors.*`), never
  by component. `en.json` is the source of truth. Reuse shared vocabulary
  (`common.*`, `sort.*`) — never copy a string under a second key. Placeholders
  are single-brace `{name}`; plurals use `.one`/`.other` sub-keys via `tPlural`.
- **Backend errors are localized too.** `InkyCapError` crosses IPC as
  `{ code, message, detail }` (see [src-tauri/src/errors.rs](src-tauri/src/errors.rs));
  the frontend resolves `errors.<code>` through
  [src/lib/errors.ts](src/lib/errors.ts)'s `errorText()` (with the English
  `message` as fallback) and branches on `errorCode()` rather than matching
  localized text. Use `errorText(err)` to display any caught value — never
  `String(err)` at a display site.
- **Enforcement:** `src/lib/i18n-coverage.test.ts` fails CI on bare JSX text or
  untranslated `title`/`placeholder`/`aria-label`/`alt` literals in `.tsx`
  (escape a genuine non-string with `// i18n-exempt: <reason>`).
  `npm run i18n:check` validates `en.json` and diffs translations (keys +
  placeholders). Adding a language is a JSON file plus a `LOCALE_META` entry —
  see [CONTRIBUTING-translations.md](documentation/developer/CONTRIBUTING-translations.md).

### General
- Use Canadian English spellings as the standard base.
- Test the Typst compile pipeline against representative documents — round-trip identity (source ↔ visual mode) is a load-bearing invariant
- Document properties round-trip through `#note(...)` — the property editor must preserve untouched fields and whitespace byte-for-byte
- Markdown import and export stay equal in capability: a construct supported
  in one direction is added to the other in the same change.
- "Set all" actions (expand all, collapse all, select all) set every item to
  the target state; they never toggle each item.
- Example names in UI placeholder text and documentation use the project's
  fictional identity: Athena Otlet, `athena-otlet`, `athena@inkycap.org`,
  `https://codeberg.org/[repository]/notes`. Never a real person's name,
  account or repository.

## Branch & workflow

- **Active branch:** `main`
- **Format Rust before committing:** run
  `cargo fmt --manifest-path src-tauri/Cargo.toml`; the pre-commit hook
  rejects unformatted Rust.
- **Remote:** `origin` at `git@codefloe.com:InkyCap/app.git` (org-owned). The
  project moved here from Codeberg in September 2026; the Codeberg repository is
  archived and read-only, and still holds the earlier issue history and every
  release up to v26.9.4.
- **Build mirror:** `github` at `git@github.com:InkyCap-PKM/app.git`. Push-only copy of `main`, used to build the installers (`.github/workflows/build-desktop.yml`), because CodeFloe has no runners for macOS and Windows. Issues, pull requests and releases stay on CodeFloe, except that any installer larger than CodeFloe's 500 MB attachment limit (none at present) goes on a GitHub release with the same tag; `scripts/release/config.mjs` decides by file size.

## Where to start

If you're picking this up fresh, start by reading this file and exploring the codebase. Run `npm run tauri dev` to launch the app. The `inkycap-notebox/` directory contains the Typst package that defines notebox primitives — `lib.typ` is the entry point.

## Reference material

For Typst-specific questions:
- Official docs: <https://typst.app/docs>
- Tinymist (LSP): `Myriad-Dreamin/tinymist` on GitHub
- typst.ts (WASM compile): `Myriad-Dreamin/typst.ts` on GitHub
- Hayagriva (bibliography format): `typst/hayagriva` on GitHub

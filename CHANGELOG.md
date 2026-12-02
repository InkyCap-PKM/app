# Changelog

All notable changes to InkyCap are recorded here. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## Versioning

InkyCap uses date-based versions, `YY.MM.RELEASE` (`scripts/version.mjs`).
The last `RELEASE` number selects the channel: **even** is a user-facing stable
release, **odd** is a development (beta) release. Add a new heading below for
each tagged release, newest first, grouping entries under **Added**, **Changed**,
**Fixed**, **Removed**, **Security**, or **Deprecated** as needed.


## [26.12.2] - 2026-12-02

Mycelial View suggests more meaningful potential pages, and new Zotero items appear without a refresh.  Settings has a search box, InkyCap starts in the computer's language by default but can be set by the user, and bookmarks are distinguished by each notebox. A sample notebox of example notes is ready to explore and practise on. 

### Added

- **Sample notebox.** A small, complete notebox of example notes, belonging to
  a fictional graduate student: literature notes, linked permanent notes,
  structure notes, daily notes, reminders, a repeating event, a bibliography,
  footnotes, annotations, a poem in a verse block, mathematical and code formatting, three collections and a
  Start Here page with a tour of InkyCap's features. *Try the sample notebox*
  on the welcome window, or *Sample notebox* in Settings, puts a copy in a
  folder of your choice and opens it.
- **Search in Settings.** A search box at the top of Settings finds individual
  settings by name and takes you to them.
- **Language on first start.** InkyCap starts in the computer's language when
  it has a translation for it, and in English otherwise. A globe menu on the
  first window lets you choose another language before you begin.
- **Help moving from Markdown.** On first start, the welcome window says where
  to import notes from a Markdown tool. While a notebox has no notes, the file
  tree offers a button that opens Markdown import.
- Scaffold, template and package files open with back and forward arrows, so
  you can return to the note you came from.
- When a note imports no Typst packages, the Properties pane's *Packages*
  section links to the *Typst Packages* view, where packages are installed.

### Changed

- **Bookmarks belong to each notebox.** They are kept with the notebox on this
  computer (not shared with collaborators), so a moved notebox keeps them, and
  the Bookmarks pane changes when the window opens another notebox. Existing
  bookmarks are moved once into the notebox holding each bookmarked note or
  view; saved searches go to every notebox. Saved Agenda views no longer have
  a notebox filter.
- **Mycelial View suggestions** are more meaningful. Only a note's written text
  forms concepts, so link, tag and image names, code and template section
  labels are no longer suggested. A word or phrase that is nearly always part
  of a longer phrase, or of a nearby page's name, gives way to it. Terms used
  mostly in notes close to the one you are viewing, and terms made of rarer
  words, rank higher; weak suggestions are dropped, and the same note gives
  the same list every time. Potential-page excerpts read as plain text.
- **New Zotero items appear on their own.** Items Zotero hasn't finished
  saving to its database are now read too, and a note that cites works picks
  up library changes when its reading view updates, without *Refresh* or a
  restart.
- Ctrl+F opens or returns to the note's find bar wherever the focus is,
  including the sidebars, the preview, verse blocks and table cells.
- The Properties pane's *Packages* section starts closed, with the number of
  packages beside its name.
- The Journal Scroll panel's title row names the scroll and its scope, such as
  *Journal Scroll · Timeline*, with an ⓘ button explaining the panel. The
  attachment view's *Used in* pane has a title row of its own.
- Noteboxes in Settings stay in the order they were added, rather than moving
  as they are opened.

### Fixed

- Mycelial View word counts grew with each save, which in a long-used notebox
  let common single words fill the view. Saved statistics are rebuilt.
- In the visual editor, bold and other markup in table heading cells showed
  its `*` and other marks.
- In the visual editor, a highlight with a colour, such as
  `#highlight(fill: rgb(...))[...]`, ended too early, and bold from
  `#strong[...]` carried on past it.
- Clicking to edit a scaffold, template or package in Journal Scroll did
  nothing. It now opens in a new tab, and the scroll keeps its place.
- The Collaboration settings pane stayed open after switching to a notebox
  that isn't shared.

## [26.11.4] - 2026-11-24

Citations and bibliographies are easier to set up and consistent everywhere: a
citation's page and form, and a bibliography's title and style, are set from
their pills, and the default citation style applies to every preview and
export. Word and ODT exports keep footnotes and lay out the bibliography in the
citation style. Split with preview scrolls its two panes together.

### Added

- **Citation pills.** Every citation (`@key`, `@key[…]` and `#cite(...)`) shows
  as one pill with its key and page. Its menu sets the page, chapter or other
  place in the work, and how the citation reads: normal, in prose, the full
  reference, the author only or the year only.
- **Bibliography pill options.** The pill's menu sets the title above the list
  or removes it, and chooses a citation style from a searchable list of every
  style built into Typst, or a `.csl` file in the notebox.
- **Insert bibliography** in the References panel, shown when the note cites a
  work and has no bibliography of its own.
- **Split with preview scrolls together.** Scrolling either pane shows the same
  part of the note in the other, in both the SVG and HTML formats, and the
  preview follows the editor while typing.

### Changed

- **Default citation style.** The style in Settings now reaches the preview and
  every export the same way, as a Typst set rule. A style set on a note's own
  bibliography wins over it, and over a collection's style.
- Refreshing Zotero references, saving a notebox's citation settings or
  exporting re-reads the bibliography, and open reading views update.
- Citations no longer have *Convert to advanced citation*. Choosing a form in
  the citation's menu does the conversion when it is needed.
- In Word and ODT exports, bibliography entries use a "Bibliography" paragraph
  style, so they can be restyled together in a word processor.

### Fixed

- A note's own `#bibliography(...)` without a style exported in IEEE instead of
  the style in Settings. So did a book whose collection names no style.
- A citation with a page showed as a broken reference in the visual editor.
- Exports through Pandoc (Word, ODT, LaTeX and PDF with properties):
  - Footnote text was missing, including citations in note styles such as
    Chicago notes. Footnotes are now real footnotes; one inside another goes in
    parentheses.
  - Aligned content, such as a centred image, was missing. The content is kept,
    though not its alignment.
  - Bibliography entries came out as bullets without the citation style's
    layout. In Word and ODT they now have its hanging indent, or their labels
    in a column of their own.
- In the visual editor, highlighted text in headings, and bold or
  struck-through text in any highlight, was hard to read in dark mode.

## [26.11.2] - 2026-11-19

Literature notes: a note's source can be a reference from the bibliography,
and scaffolds can fill in that reference's details. A new On This Date pane
lists what falls on a note's date. Tasks can hold links, wikilinks and tags,
search filters match whole names and words, and side panels too narrow for
their buttons list the rest in a » menu. Clicking a pill now always opens its
menu.

### Added

- **Literature notes conveniences.** A note's `source` property can be a bibliography
  reference (`source: <otlet1934>`, shown and typed as `@otlet1934`); a quoted
  string is still read as a web address or other URI.
- **Reference details in scaffolds.** `{{ref}}` and `{{ref.FIELD}}` copy a
  reference's details into a new note: `title`, `author`, `year`, `parent`,
  `publisher`, `doi` and the other Typst bibliography fields (e.g. from a Zotero source). A whole quoted
  value becomes the matching Typst value (a list of authors, the reference's
  label), text inside a string or the note body is escaped, and a property
  for a detail the reference lacks is left out. Using such a scaffold from a
  creation rule or *Insert Scaffold* first asks which reference, names a new
  note after its title, and creates nothing if cancelled.
- **New literature note** from the References panel (a new ⋯ button, or
  right-click on any reference, which also offers *Use as this note's
  source*) and from the command palette. A literature note's References tab
  shows its own reference formatted in the citation style, with a button to
  copy it. Each notebox gets a `literature-note-sample` scaffold once; a
  deleted one stays deleted.
- **On This Date pane** in the right panel, turned on in Settings >
  Behaviour > Right panel (off by default). It lists every task and dated
  reminder in the notebox that falls on the open note's `date` property,
  including the note's own items and completed tasks, with repeating dates
  counted on the days they repeat, as in the Agenda.
- **» menu for side panel buttons.** When the left sidebar or right panel is
  too narrow for all of its buttons, the ones that don't fit are listed, by
  icon and name, in a menu at the end of the row. The button is marked when
  the open pane is one of the hidden ones.
- **Show in side panel** in the menu of annotation and suggestion pills,
  which opens Changes & History on that item and moves the keyboard focus
  there.
- **Markup in tasks.** Tasks take a markup body (`#task[…]`), so links,
  wikilinks and tags in them render and are indexed; the Agenda shows them as
  plain text. New tasks, Markdown import and Markdown export use this form.
  *Convert task text to markup* (command palette, *Tools*) converts imported
  tasks whose string text holds markup.
- Quick Open (Ctrl+O) can create a note when no file matches.
- Ctrl+Shift+V always pastes plain text.
- Markdown import reads a `citekey` field as the note's source (keeping a
  `url` alongside it), and Markdown export writes it back.

### Changed

- **Clicking a pill** always opens its menu; *Edit source* there reveals the
  markup.
- **Search parameters consistently match like search terms.** `tag:`, `collection:` and
  property names match the whole name; `file:`, `section:`, `annotation:` and
  property values match whole words (a quoted value as a phrase); `path:`
  matches whole folder names at any depth, and a leading `/` counts from the
  notebox root. `*` matches part of a word or name in every filter, so
  `tag:draft` no longer finds `draft_old` but `tag:draft*` does.
- **Pasting an address** at the cursor inserts plain text rather than a link,
  escaped where Typst would misread it (`athena\@inkycap.org`).
- Copying from the visual editor gives other apps the text without escape
  backslashes, while pasting back into InkyCap keeps the Typst source.
  Escape backslashes show on the cursor's line like other markup.
- Typing in Find refines the current match in place instead of jumping to the
  next one, and typing in Replace leaves the current match where it is, so
  *Replace* changes the occurrence shown.
- The right panel's top-row buttons have the same tighter corners as the left
  sidebar's.

### Fixed

- Task text written as a string with escaped quotes was cut off.
- Menus too tall for the screen, such as some pill menus, now scroll.
- The Bookmarks pane updates as soon as a bookmark is added.
- *Search in folder* now works when the notebox is opened through a symbolic
  link, and clicking a tag with a space in its name quotes the search.
- The Add Package list fits the width of the sidebar.
- The right panel's buttons no longer slide under its collapse button when
  the panel is narrow.

## [26.10.10] - 2026-10-28

Notes can now add, remove and look up Typst packages without leaving the
editor: a Packages section in Properties, a Package reference in the right
sidebar, and the package functions in the `/` menu. Templates now apply only
where a note is shown as printed pages, and changing a collection's template no
longer leaves the old one's setup behind to break its exports. Markdown export
writes a cleaner YAML header, and callouts have a lighter frame.

### Added

- **Packages in a note.** Below a note's properties, a *Packages* section
  lists the Typst packages and templates the note imports. *Add package…*
  adds any package installed in the notebox, and × removes one (InkyCap asks
  first). InkyCap writes package imports above its own import line, so a
  package can't replace InkyCap's functions.
- **Package reference.** A new right-sidebar tab, shown when the open note
  imports a package or template, lists each one's functions and their options
  with default values.
- **Typst packages in the `/` menu.** A new *Typst packages* category lists
  the installed packages' functions, with the note's own packages first.
  Choosing a function from a package the note doesn't use yet also adds that
  package to the note.
- **Package and template details.** In the list of installed templates and
  packages, a row now expands to show the item's description, authors,
  licence and preview image, with links to its Typst Universe page,
  repository, README and (for templates) starter file. A folder button opens
  the item's folder in the system file manager.
- **Name clash warnings.** A package with functions named like InkyCap's own
  (such as `note` or `task`) gets a warning icon in the list. If a note imports
  one below InkyCap's import line, the reading view warns about it and offers
  *Fix import*, which moves the import up and renames the package's version
  of the function so both stay usable.
- Drawings made by packages (diagrams, proof trees, charts) now appear as
  images in the reading view's HTML format and in the Journal Scroll, where
  Typst would otherwise leave them out.
- When a collection is exported as a book, the packages its notes use are
  imported once at the top of the book.
- When the open file belongs to a package or is a scaffold, the right sidebar
  shows only the tabs that apply to it.
- A collection's Appearance tab points out any template setup left in its
  Custom Typst that its current template can't supply, with buttons to remove
  it or to edit the Custom Typst.

### Changed

- **Templates apply only to PDF output.** A template now applies when
  exporting to PDF and in the reading view's SVG format. The HTML format, the
  Journal Scroll and indexing use InkyCap's own styling, so notes stay
  readable on screen and a heavy template doesn't slow them down. A
  collection's website export also leaves out its template, while the rest of
  its Custom Typst still applies.
- Choosing a different template for a collection, or *None*, now removes the
  previous template's setup from the Custom Typst right away. *Set up
  template…* replaces the setup in place instead of adding a second one, and
  keeps what you filled in when the current template's setup is already there.
- **Markdown export** writes the YAML header with a YAML library, so values
  that YAML would misread (such as `Dogs: a study`) are quoted. Dates come out
  in ISO 8601 form (`2026-04-29`, with the time when there is one),
  `link-ref(...)` properties become `[[Target]]`, and empty properties are
  left out.
- **Callouts** have a thin, soft corner bracket at the top-left and
  bottom-right in place of the thick bar down the left side, in the editor,
  the reading view and exports.
- Thick coloured bars down one side of a box are gone throughout the app.
  Notices have a tinted box with a thin border and an icon, selected rows in
  Settings have a filled background, the drop line when dragging tabs or
  table columns is a straight line between them, and Compose cards have a
  soft shadow.
- Clearer help text in the Collections interface.
- Copies of InkyCap updated by a software centre (a package that sets
  `INKYCAP_UPDATES_MANAGED=1`, as a Flathub build will) no longer show
  InkyCap's own update check, Download or Upgrade buttons.

### Fixed

- Exports of a collection failed when its Custom Typst still held setup for a
  template it no longer used. Exports now leave out setup the collection's
  template can't supply.
- Markdown export broke links and images whose addresses contain spaces or
  parentheses. They are now written in angle brackets
  (`[My Note](<My Note.md>)`).
- Markdown import now reads percent-encoded addresses, such as Obsidian's
  `My%20Note.md`, as the files they name.
- Markdown export now finds a note's properties however its `#note(...)` call
  is laid out, and no longer takes an example `#note(...)` inside a code block
  for them.
- Long file names in the file tree, cut off in a narrow sidebar, now show in
  full on hover.

## [26.10.8] - 2026-10-16

Removing a notebox from the list now asks first, and adding an existing
notebox no longer offers to copy settings into it. Collections can be deleted
from their settings pane. The Flatpak moves to GNOME 51 and can now reach only
the home folder and external drives.

### Added

- A **Delete this collection…** button at the bottom of a collection's
  settings pane, doing the same as Delete in the Collections list's
  right-click menu. The notes the collection lists are not deleted.

### Changed

- **Removing a notebox** in Settings now asks for confirmation and explains
  that only InkyCap's list changes: the notebox's folder and notes stay on
  your computer, and it can be added back at any time.
- Confirmations that delete something now have a red button instead of a
  green one.
- The buttons in the Help panel have outlines, so they read as buttons.
- A collection's agenda view no longer has its own filter box, which repeated
  the collection toolbar's Find.
- **Flatpak:** built on the GNOME 51 runtime.
- **Flatpak:** InkyCap can now reach the home folder, external drives and
  mounted shares (`/media`, `/run/media`, `/mnt`), rather than the whole
  system. A notebox kept elsewhere, such as on a drive mounted at `/data`, no
  longer opens; restore access to that folder with
  `flatpak override --user --filesystem=/data org.inkycap.editor`.

### Fixed

- Adding a notebox that was already an InkyCap notebox, but whose settings had
  never been changed, asked whether to copy settings from another notebox.
  Accepting would have overwritten its own creation rules, scaffolds, property
  types and dictionary. Existing noteboxes are now recognized and left as they
  are.
- In a paragraph that wraps onto several rows, Home now goes to the start of
  the current row, matching End, instead of jumping to the start of the
  paragraph. Pressing it again goes on to the paragraph's start.
- The Export tab for a collection starts on its first choice, the table
  (CSV/TSV), instead of PDF files.

### Removed

- The automatic copy of settings from the Flatpak's old app ID
  (`com.inkycap.editor`, used up to 26.9). Anyone still on one of those
  versions should first install 26.10.6 and open it once, which copies their
  settings across, then update to this release.

## [26.10.6] - 2026-10-11

Pages made from an emergent concept in the Mycelial View now open as Compose
drafts beside the passages where the concept recurs. Compose cards and the
Mycelial View's Filtering panel are easier to read, collections can be renamed
and searched more easily, and long notes with many misspellings no longer slow
the editor.

### Added

- **Compose from an emergent concept.** Clicking an emergent concept in the
  Mycelial View makes its page as before and opens it as a Compose draft: the
  Compose tab lists as cards the passages where the concept recurs, with the
  concept highlighted, ready to copy, quote or link into the new page.
- **Find in a collection.** A Find button on the collection toolbar narrows
  the rows to those containing what you type and highlights the matches. It
  works in agenda views too and is never saved.
- Collections can be **renamed from their settings pane**, which now starts
  with the collection's name. Renaming, from there or the sidebar, carries an
  open tab and any bookmark over to the new name.
- In search, typing `collection:` lists the notebox's collections, as `tag:`
  lists tags.

### Changed

- **Compose cards** read as quotations: the passage is the main text, the
  note's name is a smaller credit above it, and an accent rule runs down each
  card. The panel's heading names the note or phrase in the accent colour and
  counts the cards.
- **The Mycelial View's Filtering panel** is reorganized: Excluded terms,
  Stopwords, then Excluded notes, each a clearly separated section whose
  explanation sits behind a (?) button. Lists are grouped in boxes, and the
  buttons match the rest of the app.
- The Links panel's previews show the sentences around each link, with the
  link highlighted.
- "Possible wikilinks" in the Links panel is now **Latent wikilinks**, the
  name the Mycelial View already uses for the same thing, which improves consistency across the application.
- The Settings close button is round, like the desktop's window buttons.
- The licence notices shipped with InkyCap list every package it includes
  again; several added since August were missing.

### Fixed

- Typing and scrolling in notes with many flagged words no longer slow the
  editor or keep a processor core busy (issue #7).
- Menus opened from the editor area, such as the Mycelial View's Depth menu,
  could be hidden under the right panel.
- A long message under Check for updates in Settings ran past the edge of the
  window instead of wrapping.
- A link inside bold or italic text showed as a one-word passage in the Links
  panel and Compose.
- A search match inside an annotation's comment, or other text the visual
  editor shows as a pill, left nothing on the page marking where it was. The
  pill now takes the search highlight, and glows while Find (Ctrl+F) is on
  that match; clicking it shows the text with the match.

### Removed

- KaTeX, a maths library left over from early development. Maths is drawn by
  Typst; the app is about 1 MB smaller.


## [26.10.4] - 2026-10-07

A new Compose feature pulls the writing around a note's links into a new note, and the
Journal Scroll gained a Neighbourhood view that shows a note with everything
linked to it. Images, PDFs (as an image), audio and video open in their own tab for previewing purposes, which
lists the notes that use them (enabling easier management of files). The Collections interface is improved and its exports are now set up and run
from one Export tab. Every export can include separately, the files its notes use.

### Added

- **Compose** (issue #4). In the Journal Scroll's Neighbourhood view, the
  Compose button in the right panel starts a new note beside cards holding
  passages from the notes linked with the anchor: each passage that links to
  it, and the opening of each note it links to. A card can be copied into the
  draft as written, as a quote crediting its note, as the whole note, or as a
  link; the buttons at the top act on every card. Drag cards to reorder them;
  a card fades once the draft links to its note. Each note copied from is
  recorded in the draft's new **derived-from** property.
- **Neighbourhood** (issue #4) in the Journal Scroll: a Timeline / Neighbourhood switch
  in the editor header. Neighbourhood shows the anchor, the notes it links to
  and the notes that link to it. Each linked note is shortened to its
  passages about the anchor, with a paragraph before and after; **Show more**
  shows the whole note in place.
- **Attachment tabs.** Images, SVGs, PDFs, audio and video open in a
  read-only tab in InkyCap (zoomable like the reading view) instead of going
  straight to another app. The right panel lists the notes that use the file,
  to help decide what can be deleted.
- The Links panel can show the **passage** around each inbound link, with
  more context on request.
- Collections can filter and show columns by **Links to** and **Linked
  from**. A book export of a collection that gathers notes linking to one
  note can include whole notes or only the passages that link to it.
- Exports can **carry the files their notes use**: links to files can be
  kept as written, reduced to the file name, or pointed at copies beside the
  export, and images can be copied there too. This replaces "Extract
  figures".
- Dropping or pasting a PDF asks whether to link it or show its first page.
- An embed a note can't display (a video, an oversized image, a PDF in
  `#image`) shows a button that opens it.
- If InkyCap freezes or crashes while reopening your tabs, the next start
  holds them back and lists them on the empty tab to reopen by hand. The
  user manual has a section on recovering from a freeze at startup.

### Changed

- **Collection exports** start from a new Export tab in the collection's
  right panel, which shows only the options the chosen format uses and links
  to the other tabs whose settings it also uses. The table's Export button
  and menu are gone, and the other tabs are renamed Appearance, Book and
  Collection. Collections gain a plain-text description that is never
  exported.
- Quick Open (Ctrl+O) lists notes only, not attachments.
- Renaming a note also updates `link-ref("…")` values in properties.
- In the visual editor, a second Home (or Left from the start of the text)
  moves the cursor in front of a list item, so the item and its bullet can be
  selected or deleted together.
- Scrolling in typewriter mode and in the regular editor keeps the text you
  are writing better in view.
- Links in list properties show as links, and property names line up with
  the first line of their values.
- Inbound and Potential links open one preview at a time from a caret.
- Markdown import turns Obsidian embeds into what Obsidian shows for each
  file type, and heading links into links to the heading.
- The Mycelial View button is hidden while the Journal Scroll is on.
- The bundled Junicode (2.226) and JuliaMono (0.63.2) fonts are updated.

### Fixed

- The AppImages crashed on Ubuntu 26.04 the first time an icon was drawn.
- Renaming a note could miss links typed but not yet saved, links straight
  after a word, or overwrite the
  rewritten note from a tab that was open elsewhere.
- A Journal Scroll started from a note without the date or ZID it sorts by
  showed only a few notes and then stopped.
- Lists of links named notes with dots in their names wrongly ("v1" for
  "v1.2 plan").
- Opening a very large video or image could freeze the app; files over
  256 MB now open in their default app.
- An empty collection book export reported the wrong error.


## [26.10.2] - 2026-10-01

InkyCap can now be opened with a note or collection from other apps with `inkycap://` links. Web
addresses for other apps, e-mail addresses and citations are easier to type,
annotations and Typst comments tidy into pills in the visual editor, and the
app is hardened against notes and noteboxes from other people. Renaming a
note is improved to prevent the risk of losing something just typed. By request, I'm trying to re-introduce AppImages, with ARM builds for Linux--we'll see if it's maintainable.

### Added

- **InkyCap links.** An `inkycap://` link opens a note or collection in
  InkyCap from anywhere on your computer: a calendar entry, an email, a task
  manager, or a script. Choose **Copy InkyCap link** from a note's or
  collection's right-click menu in the file tree or the Collections list, or
  from the File actions menu in the right panel; right-click a heading in the
  Outline to link straight to it. If the note's notebox is open, its window
  comes forward; if not, InkyCap asks before opening it in a new window; if
  InkyCap is closed, it starts with the note open. Links can also name a note
  by its `zid`, or run a search. Pasted into a `#link(...)` in a note, they
  link between noteboxes, which wikilinks can't do. See *Linking from Other
  Apps* in the user manual.
- A **colourblind-friendly colours** switch in Settings, Appearance, based on
  the Okabe-Ito palette. Also, many areas that relied solely on colour now have icons or other graphical identifiers.
- **Links to other apps and e-mail addresses as you type or paste.** Typst
  reads only `http://` and `https://` addresses as links: after any other
  scheme, such as `zotero://` or `inkycap://`, the `//` starts a comment and
  the rest of the address disappeared. Typing or pasting such an address, a
  `mailto:` address or an e-mail address now makes a `#link(...)` for it.
  A social media handle such as a fediverse `@person@mastodon.social` can remain as plain text.
- **Paste from HTML** converts what a browser (or Google Docs) puts on the
  clipboard into Typst: headings, lists, checklists, quotes, tables, links and
  formatting. Images on the web become links; nothing is downloaded.
- Quick Open (Ctrl+O) also finds notes by their title or `zid` property.
- **AppImage** downloads are back, built so they run on current distributions
  (and on musl systems such as Alpine), and they can upgrade themselves. They
  are too large to store on our main CodeFloe repository, so the release notes link to them on GitHub.
- **ARM Linux** downloads: `.deb`, `.rpm` and AppImage.

### Changed

- In the visual editor, **annotations** show as pills: hover to read the
  comment, click to open it in Changes & History. The reading view leaves
  annotations out; exports still show them.
- In the visual editor, **Typst comments** collapse into Comment pills
  (consecutive comment lines share one), instead of being hidden while the
  caret moved through them. Hover to read, click to edit.
- A citation can sit straight against a word (`results@smith2020`), as
  footnote styles want. An `@` is decided when the word ends: an email address
  becomes a link, a reference to a bibliography entry or label stays a
  citation. The `@` menu also offers *E-mail address* and *Plain text*.
- Starting InkyCap while it is already running brings the open window to the
  front instead of starting a second copy.
- Opening a `.typ` file from another tool that lacks the InkyCap import line
  adds it, or asks first if Settings, Import/Export, "Import Typst files" is
  off. Files copied, dropped or pasted into the notebox get the same check.
- Files dropped on a folder in the file tree go into that folder. The "Current
  folder" choice for new notes now works.
- Colour is no longer the only way the app shows meaning: problems are
  underlined by kind, callouts show an icon for their kind, version compare
  marks added and removed text, and the Agenda, Mycelial View and search
  results gain shapes or icons.
- Indexing a large notebox leaves about half as much memory in use.
- Tabs in `#verse` keep their width (four spaces) in the reading view and
  exports.
- Outline rows highlight across their whole width, at the file tree's row
  height.
- Unwritten notes in the Journal Scroll's Connections list use the same dashed
  page icon as the Links tab.

### Fixed

- Renaming or moving a note could lose the latest typing, or bring the old
  file back.
- Notes saved while the index was being built could be indexed with their
  older contents.
- Renaming or removing a property in a collection no longer changes other
  names that contain it, or breaks the collection file.
- Zotero citation keys that start with a digit were missed by the References
  panel and bibliography copy, and some Zotero items got a blank key.
- The HTML reading view didn't update after the note was recompiled.
- Deleting a note failed in the Flatpak.
- Right-click menus near the bottom or right edge of the window were cut off.
- The "notebox lost" warning appeared in every window instead of the affected
  one.
- A deleted `#due(...)` left its pill on screen; a newly inserted task showed
  no pill until the caret left the line.

### Security

- Compiled notes are filtered before the reading views show them, so a note
  from someone else can't run a script in the app. The app no longer loads
  anything from the internet into its window.
- Opening a program file, or a file outside the notebox, asks first.
- Backups, collaboration packages and Markdown zip imports stop unpacking an
  archive that expands far beyond its size.
- An `inkycap://` link only ever opens a note or collection, or runs a
  search, and only in a notebox you have already added. It never creates,
  changes or deletes anything.


## [26.9.14] - 2026-09-23

InkyCap can now upgrade itself (in most cases): when a new version is available, an Upgrade
button downloads it, checks that it is genuine, and installs it. This Flatpak
moves to a new app ID and must be reinstalled. The new tab page can show
recent notes, today's agenda and unwritten notes.

### Added

- An **Upgrade** button next to Download in Settings, Overview, for InkyCap
  installed from the `.deb`, `.rpm`, Windows or macOS packages. It downloads
  the new version, checks its signature (a download not signed by InkyCap is
  refused), saves any open notes, installs it, and offers Restart now. On
  Linux, the system asks for your password; on Windows the installer closes
  and reopens InkyCap. If anything goes wrong, nothing is changed and the
  Download button remains for manual installations. The Flatpak, and copies packaged by
  others or built from source, keep the Download button only. This version
  itself still has to be installed manually so that future versions can use the new Upgrade functionality.
- A new feature permits the empty tab page to, optionally, show recent notes, tasks and reminders due today, and unwritten notes (linked-to but not yet created).
  Turn each on in Settings, Behaviour, Tabs.
- The Journal Scroll's Connections pane lists unwritten notes linked from the
  entries on screen; clicking one creates it.
- Creation rules can be given a custom sequenced to appear in the left toolbar.
- Collection exports list every note they left out due to errors, with the reason, in a
  banner that stays until closed; each name opens the note to fix it. You can
  also choose to export anyway, keeping any markup with an error as plain text
  so no content is lost.
- The user manual explains how to link to a section of the note you are
  writing.

### Changed

- **Flatpak:** the app ID is now `org.inkycap.editor` (it was
  `com.inkycap.editor`), matching the project's website. Flatpak treats this as
  a new app: install this version, and your settings are copied from the old
  one on first launch. Then manually remove the old one from the command line with
  `flatpak uninstall com.inkycap.editor`.
- The first launch of this version rebuilds each notebox's saved index once,
  so a large notebox takes longer to open that one time.
- Scaffolds no longer use the `{{cursor}}` placeholder, which never moved the
  cursor and only left stray text. Remove it by hand from scaffolds written
  before this version. Text inside a Typst comment in a scaffold is now left
  exactly as written.
- If the Journal Scroll is opened on a note outside the scroll's chosen scope,
  that note anchors the scroll's date and the entries that follow.
- Minor aesthetic improvements on the new tab text

### Fixed

- Pasting between a pair of delimiters (backticks, double square brackets),
  deleting a few characters and then typing no longer puts the new text at
  the start of the pasted text.
- Collection exports no longer report success while silently leaving out
  notes that failed, and one note failing the chosen PDF standard no longer
  stops the rest.
- The search tips box scrolls when the window is too short to show it whole.
- The corner where two scrollbars meet matches the surface around it.
- The manage-noteboxes and distraction-free buttons line up in the status
  bar, and the collaboration line in Settings uses the full row width.

## [26.9.12] - 2026-09-18

The window's title bar is more compact (Linux - Gnome), the user manual has been
brought in line with the application's current state, and the font and style
settings better reach exported documents.

### Added

- A command palette button on the left toolbar, above the theme toggle. The
  palette was reachable only by Ctrl+P.
- Callouts carry their own title and colour: the callout's pill menu gains a custom 
  Title field and a colour picker, and the compiled note uses the colour the
  editor draws. The kind still decides both until you override one, and "Match
  the kind" puts the colour back.
- "Search in collection" on a collection's right-click menu, which opens the
  search panel scoped to that collection the way "Search in folder" does for a
  folder.
- Collections open in a tab of their own by Ctrl-clicking, middle-clicking, or
  through the right-click menu, as files in the file tree already did.
- The back and forward arrows stay above an open collection, so there is a way
  back to the note you were reading.
- The user manual has been revised to include new functionality in the current app, in English and
  in French.

### Changed

- InkyCap's window title bar appearance is slightly improved on Gnome and matches the app's dark or light theme.
- The Settings dialog fits small windows: it shrinks to stay inside the window,
  its tab column becomes a strip across the top when the window is narrow, and
  the settings list scrolls when the window is short. Its header is shorter and
  its title centred.
- Pressing Enter in the search box closes the syntax tips, so they no longer
  cover the results.
- Ctrl+Shift+M switches between source and visual mode (previous bug made this ambiguous).
- Help text improved for the scaffold picker and for creation-rule templates.
- The paste-as popup, the spellcheck menu, the link tooltip and the custom CSL
  label can be translated, and several French strings are corrected.
- Tables are redrawn more efficiently and read more clearly.

### Fixed

- The chosen font and size, and a collection's text, paragraph and heading
  overrides, now reach PDF and SVG output. The package applied these rules
  inside conditional blocks, where they stopped taking effect at the end of the
  block.
- Turning off auto-pairing of brackets and quotes works, in notes, table cells
  and stand-alone Typst boxes, and takes effect immediately in an open note.
  Backspace between an empty pair follows the same setting.
- Tables: arrow keys stay inside the cell being edited, entering a table no
  longer scrolls the note under the reader, list bullets sit inside the cell,
  Find highlights its matches in cells and scrolls to the one it is on, and
  Home and End work while navigating a table.
- A property whose value is a link no longer shows the previous note's link
  when moving between notes, which could make a date look as though it had
  changed itself.
- A long notebox path in Settings wraps beside the row's buttons instead of
  running underneath them.
- Highlighting keeps its fill across links and inside callout previews.
- Home lands inside a block rather than before it, Shift+Home brings up the
  selection toolbar, and the cursor lands in a block's text when entering one,
  so the first character typed is no longer misplaced.
- Typing `[[` keeps its brackets balanced and no longer consumes a closing
  bracket belonging to the block around it.
- A placeholder such as `<label>` inside a code sample is no longer read as a
  label declaration when a book is exported.
- Markdown export recognizes a callout whatever arguments it carries, and a
  colour written by hand can be cleared without breaking the rest of the call.


## [26.9.10] - 2026-09-12

### Fixed

- Text and the cursor no longer move while a math equation is being typed.
  The earlier fix covered a lone `$`, but a `$` typed above other equations
  still made the editor treat everything down to the next equation as one
  block, so each keystroke shifted the text until the equation was closed.
  Display math keeps its tinted background but no longer forms a block of its
  own, and an equation with the cursor inside is shown as plain source so it
  cannot restyle the note below it. (#1)
- A `$` no longer turns red with a wavy underline while it is still being
  typed. Error styling on the line holding the cursor is muted until the
  cursor moves to another line.

## [26.9.8] - 2026-09-11

### Added

- Table cells are edited with the full visual editor. Wikilinks, emphasis,
  links, the `/` palette and spell-check now work inside a cell, which used to
  be a plain text box holding raw Typst source.
- A table menu on the corner handle: copy as TSV, let rows fit their content,
  reset column widths, header toggle, edit source, delete table. "Set as
  header" is offered on the first row only, where Typst allows it.
- "Previously open tabs" startup behaviour (Settings > Behaviour > Startup
  behaviour). It restores each tab in the order it was shown, brings back the
  one that was in front, and keeps each tab's editor mode, reading format and
  zoom. The record is kept per computer, outside of the notebox folder.
- "Show in file tree" and "Show in system file manager" on the right-click
  menu of an image, video, or audio block in the visual editor to help manage the file.
- Search filters complete themselves from the notebox: typing `tag:`,
  `property:` or `path:` lists what the notebox actually contains, filtered as
  you type. Choosing a property key appends its `=` so the value list follows;
  choosing a folder writes the quotes and trailing slash the filter needs.
- ZID (ascending) and ZID (descending) sort orders in the search panel.
- Search tips carry an example per filter and provide a reminder that a filter value with spaces has to be quoted or only its first word
  counts.
- Menus can be driven entirely from the keyboard - arrows, Home/End,
  Enter/Space and Escape - including menus opened by right-click or by the
  mouse, and submenus, which Right or Enter steps into and Left steps back out
  of.
- The Properties panel's tag and collection pickers work from the keyboard, and
  are one control instead of two near-copies.

### Changed

- Block quotes in the visual editor are marked with a large quotation mark
  instead of a bar down the left side.
- The editor keeps two lines of space below the cursor when it scrolls to it,
  so there is always some text visible below the line being written.
- File names are searched a whole word at a time, the way body text already
  was, so `ink` no longer pulls in every name containing those letters; `*`
  widens the match. The explicit `file:` filter keeps its substring rule.
- Quick open and the other pickers rank a contiguous match above letters found
  scattered through a long name, which prioritizes the more likely file match.
- Ordered lists are renumbered correctly when their indentation changes, on Tab and Shift+Tab,
  rather than on every Enter. A restart typed on purpose is no longer
  overwritten.
- Enter in the search box runs the query as typed; a completion is accepted
  only once the arrows have picked a row. Tab still accepts the highlighted
  one.
- The keyboard cursor in a menu appears only once the keyboard is used.
- The gap between a sidebar list and its divider is narrower for a better use of space.

### Fixed

- A lone `$` no longer wraps every line below the caret in an equation block
  until the closing `$` arrives, and an unclosed or nested block comment no
  longer hides and locks the rest of the note. (issue #1)
- Email addresses are no longer read as references: the reference menu stays
  closed while one is typed, and the domain keeps its ordinary text colour.
- The cursor no longer slips in front of a list bullet, which could put typed
  characters before the marker or leave a stray marker behind that Typst then
  read as a nested list.
- Left arrow, and Ctrl+Left, can leave a list item again.
- The cursor stays on screen when a keyboard shortcut moves it, so a new line
  started at the bottom of the page no longer lands just out of sight.
- Tables: structural edits such as inserting a row or moving a column no longer
  write to stale positions after an edit above the table, cell edits are no
  longer silently dropped, and a cell containing a quote or a bracket such as
  `[smile :)]` no longer drops the whole table to raw source.
- Table keyboard handling: typing over a selected cell replaces it, Escape
  after an edit keeps the focus in the table, dragging a column moves it rather
  than swapping, pasting a single value works, and right-click keeps the
  selection.
- The Properties panel's value picker describes itself correctly to a screen
  reader, so the highlight moving through the list is announced.
- Windows: open tabs are recorded, and a `path:` filter matches.
- A note opened while the notebox is still being indexed after launch shows
  its properties at once, from the metadata cache, instead of waiting for the
  whole notebox to be scanned. This was most visible with the new "Previously
  open tabs" startup behaviour on a large notebox. The first edit after launch
  also no longer rewrites the whole search index.

### Removed

- Dragging table row heights. Typst treats a `rows:` length as exact, so a
  height chosen against the editor's fonts overflowed in the compiled note.
  "Let rows fit their content" in the new table menu replaces it.


## [26.9.6] - 2026-09-07

Mostly aesthetic polish: a great many small refinements to how surfaces,
menus and chrome are drawn, so the app reads as one continuous flow while
still distinguishing its functional elements.

### Added

- Red and violet as preset options in the highlight pill's menu.
- The hints on the new tab page are clickable shortcuts, and one of them opens
  a quick Typst cheatsheet.

### Changed

- InkyCap's home moved to CodeFloe. The in-app update check and the releases
  link point there. The Codeberg repository is archived and read-only, and
  keeps the earlier issue history and every release up to 26.9.4.
- Floating menus have a crisper edge: a single hairline border derived from the
  theme's own ink and surface, with the shadow moved off the boundary and
  re-weighted so a menu reads as lifted rather than blurred. In-menu dividers,
  drop-ups and dropdowns attached to a control each gained their own token, so
  five dropdowns that had picked five different radii for the same role now
  agree.
- The pane headers line up with the editor toolbar on one shared band, and
  every control in that row stands the same height, so the three columns end on
  the same line.
- The active editor tab sits forward instead of shouting: a softer edge, a
  shadow spread wider than its offset, and per-palette tokens, since a fill
  that lifts a tab out of the strip in a light theme made it sink in a dark
  one.
- The header band's gradient is even in the warm light palette, which had
  changed temperature down its height rather than reading as one surface.
- The writing surface runs to the column edges. The column's side hairlines and
  the toolbar and status-bar lip shadows come back with it, each shorter,
  tapered further in, and dissolving before it meets a hairline rather than
  boxing the content in.
- In the default light theme the editor and HTML preview match the paper colour
  of the paged reading view.
- Resize handles separate the area the pointer can grab from the line that is
  drawn, so a 3px divider is easy to find without getting thicker.
- The Mycelial View's menus and pickers stay inside the graph canvas instead of
  opening under the side panel or the status bar.

### Fixed

- The visual editor no longer shifts content when a decoration collapses.
  Inline pills are sized to exactly one text row instead of growing the line
  they sit on; bold and italic reveal only their delimiters when the caret
  lands inside, so a highlight nested in bold keeps its fill; and a fenced code
  block written as a list item no longer keeps its edit background after the
  caret leaves.
- The focus ring is drawn only while navigating by keyboard. Returning to the
  window after clicking a control no longer rings it in the desktop's accent
  colour, and controls that had no keyboard focus indicator at all now carry
  the shared one.


## [26.9.4] - 2026-09-05

### Added

- An `@` reference can point at a specific section inside another note, and
  correcting a broken label reference is simpler.
- The in-app update check reads a static release feed published at
  `inkycap.org/releases/latest.json` instead of querying the code host's API
  directly. The feed carries both channels and the release and download links,
  so a change in where InkyCap is hosted no longer strands installed copies.
  Builds older than 26.9 fall back to the forge API automatically.
- Advanced `settings.updates.feed_url` override (https only, no Settings UI)
  for forks and self-builders.

### Changed

- Bold and italic applied inside a word (Ctrl+B / Ctrl+I and the selection
  toolbar) now emit markup Typst renders consistently. Plain `*` and `_` do not
  always display the same way mid-word.
- Indenting and un-indenting lists behaves more predictably.
- Shell scripts are pinned to LF line endings so they run from a Windows
  checkout.
- README and contributor documentation clarify where to report issues.

### Fixed

- Code blocks, block quotes and callouts keep the same height when the caret
  enters or leaves them, so the page no longer shifts.
- The page no longer creeps upward on each click into a block.
- "Dim unfocused text" works on its own, without Focus mode. Both settings are
  applied when an editor is created and are remembered across a visual/source
  switch.
- The Tinymist language-server download script runs on macOS again, which had
  failed because macOS ships a bash without associative arrays.


## [26.9.2] - 2026-09-02

### Added

- Mycelial View: exclude notes from its calculations by property or tag.
- "Search in folder" on the file tree's folder right-click menu. Search also
  lists matches found through filenames, which previously only contributed to
  relevance scoring.
- Command palette scan for filenames that could cause cross-platform problems,
  with a guided fix.
- Button on Collection rows that opens a file in the visual editor.
- Folding for lists as well as headings. Lists move with their child items, and
  expand/collapse state persists for the session.

### Changed

- UI design system overhaul: `layout.css` split into per-area files, a token
  system for typography, spacing, geometry and motion, token-level
  accessibility work, semantic status colours, and a single icon-button class.
- Sorting throughout the app uses the ICU collator, so numerals, accented
  characters and mixed case order naturally. Replaces the previous custom
  comparison code.
- Tab styling and usability with many tabs open, pinned sidebar and right-panel
  pane headers, and scrollbar refinements.

### Fixed

- Task shortcuts in the visual editor: adding a task with `- [ ]`, the command
  palette or the slash menu now allows the text to be edited directly, or
  through a dialog from the pill's right-click menu.
- Backtick auto-pairing.
- Verse element: the arrow keys enter and exit it, and it no longer trapped the
  cursor.
- Tag filtering in Collections.
- List creation recognition after a space.
- Misspelled words no longer shift position when the spellcheck underline
  appears.


## [26.8.4] - 2026-08-28

### Fixed

— selection toolbar popups near a viewport edge
— tab strip overflow detection and scroll affordances
— @ in an email address misread as a broken reference, breaking PDF export
- Verse lines now wrap at the right margin in the reading view and in exported
  PDFs instead of running off the page. Preserved indentation and run-spacing
  are unchanged.

### Added
— Mycelial View: n-gram phrase detection, hiding under-developed pages, expand/collapse in the growth pane


## [26.8.2] - 2026-08-25

### Added

- Split with preview: a split view pairing a live editor with a synced reading
  pane, so writing and rendered output sit side by side.
- Customizable UI keyboard shortcuts. Shortcuts can be remapped from their
  defaults through the Help display (F1 or the help icon).
- Setting to disable GPU compositing (Settings > Behaviour), for Linux system
  configurations where compositing causes visual glitches.
- Typst syntax highlighting inside the visual editor's code blocks, matching the
  other code-block displays.

### Changed

- Mycelial View: anchor-specific scoring, support for small noteboxes, and new
  gap signals surfacing weak hubs and open questions.
- Journal Scroll now defaults to the most recently modified note as its anchor
  when opened without another note already active.
- Inserting a scaffold when no note is open now automatically starts a new note.
- Visual editor pills gain a trailing space on the right for a cleaner
  appearance, and no longer collapse markup into a pill until the user closes a
  parenthesis rather than assuming it.
- Reworded the calendar task-list options.
- Bumped the Typst compile pipeline 0.15.0 to 0.15.1 and the Tinymist language
  server sidecar 0.14.16 to 0.15.2.

### Fixed

- Heading detection now uses Typst's own parser instead of a line regex, so edge
  cases parse correctly.
- Search: typing in the Replace field no longer steals the caret back to Find on
  macOS/WebKit.
- Zooming now works in the SVG and HTML view modes.
- Bookmarks update when a file is renamed or moved, and the system no longer
  creates duplicate bookmarks.
- Blockquote: wrapping existing text with `>` places the quote correctly, and the
  cursor now lands inside the quotation marks for inline quotes.
- Code blocks no longer advance a line before letting the user specify the
  language.

## [26.6.2] - 2026-06-09

First public release. InkyCap is a local-first personal knowledge management and
writing application built on Typst: notes are plain Typst source that compiles
anywhere, with metadata queryable by the `typst` command-line tool. Available in
English and Français.

### Added

- Reciprocal note-linking with wikilinks and automatic backlinks at the centre
  of the navigation model.
- Portable, typed metadata via the bundled `inkycap-notebox` Typst package
  (`#note(...)` properties queryable by any Typst tool).
- Three editor modes: source (full Typst), visual (write-what-you-mean over live
  Typst markup), and reading (the rendered document).
- First-class bibliography: native Typst BibTeX/Hayagriva citations, a dedicated
  References sidebar, and Zotero integration.
- The Mycelial View: a graph surfacing emergent concepts and latent links from
  corpus statistics.
- Optional whole-notebox git collaboration with a merge-first sync model.
- Import from Markdown / Obsidian-flavoured vaults; export to PDF (incl. PDF/A
  and PDF/UA), HTML, Markdown, and ODT/DOCX/LaTeX via Pandoc.
- In-app update checker (Windows installs in place; Linux is notified and links
  to the releases page), privacy-first: no check without user action.

### Distribution

- Windows: NSIS installer (`-setup.exe`) and an MSI. Linux: `.deb`, `.rpm`, and
  a downloadable Flatpak bundle. Updater artifacts are signed with the project's
  minisign key; OS-level code signing is not yet set up.

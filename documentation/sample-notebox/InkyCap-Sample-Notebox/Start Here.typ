#import "/.inkycap/notebox.typ": *

#note(
  title: "Start Here",
  description: "Welcome to the sample notebox: who it belongs to, how it's organized, and where to find each InkyCap feature in action.",
  aliases: ("Welcome", "Index"),
  date: "2026-10-13",
  zid: "20261013080000",
  tags: ("guide",),
)

= Start Here

Welcome to the InkyCap sample notebox. It's a small but complete working notebox, so you can see how the parts of InkyCap fit together and practise on notes that aren't yours. Change anything you like: this is your own copy.

#callout("tip", title: "Help")[You can find detailed help from the InkyCap user documentation: press `F1` and click the InkyCap icon at the top left.]

== Whose notebox is this?

It belongs to Athena Otlet, an imaginary graduate student in information studies (and no relation to Paul Otlet, whose book she spends a lot of time with). Over about four weeks in the autumn of 2026 she:

- reads nine sources and writes a literature note on each,
- turns what she learns into short permanent notes in her own words, linked to each other,
- keeps a daily note on most working days,
- and drafts a proposal for a conference with a deadline.

The people, the conference and the deadlines are invented. The sources are real, and either in the public domain or openly licensed (see #link(<sources>)[About the sources]).

== How it's organized

#table(
  columns: (auto, 1fr),
  table.header([*Folder*], [*What's in it*]),
  [`Literature/`], [One note per source: a summary, key ideas, exact quotations with page or section numbers, and Athena's thoughts. Each names its source in the *source* property.],
  [`Notes/`], [Permanent notes: one idea each, in Athena's words, ending with a list of links and why each one is there. Two are _structure notes_ that map the others.],
  [`Projects/`], [Work with a purpose or a deadline: a call for proposals, the proposal itself, a thesis outline, a weekly reading group.],
  [`Daily/`], [One note per working day, 13 October to 13 November 2026.],
  [`Writing/`], [A poem.],
  [`Assets/`], [Images used in notes.],
)

The two best places to start reading are the structure notes, #wikilink("Universal knowledge") and #wikilink("Chance and information"), and the finished piece, #wikilink("Proposal - The Screen on the Work Table").

== A short tour

Tick each step off as you go. These are real tasks, so the ones you haven't done yet also appear in the *Agenda*.

#task[Open #wikilink("One idea, one card") and look at the *Links* tab in the right panel. *Inbound Links* lists every note that links here; *Expand previews* shows the sentence around each link.]
#task[In the same note, open the *Properties* tab. Notice the `zid`, the `aliases`, and the custom `stage` property.]
#task[Open #wikilink("The screen on the work table") and press `Ctrl+Shift+J` for Journal Scroll. Switch to *Neighbourhood* to see only the notes linked to it, then try *Compose*.]
#task[Open a daily note, such as #wikilink("2026-10-20"), and press `Ctrl+Shift+J` again. Scroll down through the weeks before it.]
#task[Open #wikilink("A planetary memory") and press `Ctrl+Shift+Y` for the Mycelial View. Look for ideas the notebox mentions often but has no note for yet.]
#task[Open the *Agenda* in the left sidebar. Tasks whose date has passed are marked overdue, and the Reading Group comes back every Thursday.]
#task[Open the *Collections* in the left sidebar and look at *Reading List*, *Colloquium 2027* (try its *Deadlines* view) and *Zettelkasten*.]
#task[Open #wikilink("Traité de documentation") and type `@` somewhere to cite a source. Then switch to Reading mode (`Ctrl+Shift+R`) to see the bibliography appear.]
#task[Make a note of your own in #wikilink("Practice Page").]

== Where to see each feature

#table(
  columns: (auto, 1fr),
  table.header([*Feature*], [*Where to look*]),
  [Links, display text, links to a heading], [#wikilink("Universal access needs privacy") (links to a section of the IFLA note), #wikilink("World Brain")],
  [Links to notes not written yet], [#wikilink("Universal knowledge") and #wikilink("2026-10-30"): shown as unresolved, with a button to create them],
  [Aliases], [Type `[[monographic principle` and the link picker offers #wikilink("One idea, one card")],
  [Tags, in properties and inline], [Every note has tags; #wikilink("2026-10-19") has an inline `#idea` tag],
  [Literature notes and citations with pages], [Everything in `Literature/`, such as #wikilink("World Brain")],
  [Quotations in another language], [#wikilink("Traité de documentation")],
  [A note written in French], [#wikilink("2026-10-22")],
  [A full paper with its own bibliography, footnotes and cross-references], [#wikilink("Proposal - The Screen on the Work Table")],
  [Annotations and suggested edits], [#wikilink("Proposal - The Screen on the Work Table"), #wikilink("World Brain")],
  [Callouts and highlights], [#wikilink("Traité de documentation"), #wikilink("The Units of Time in Ancient and Medieval India")],
  [Maths], [#wikilink("A Mathematical Theory of Communication")],
  [Tables], [#wikilink("IFLA Code of Ethics"), #wikilink("The Units of Time in Ancient and Medieval India")],
  [Code], [#wikilink("Code Music with Sonic Pi")],
  [Verse that keeps its spacing], [#wikilink("Un coup de dés jamais n'abolira le hasard"), #wikilink("Switchboard")],
  [An image with a caption], [#wikilink("Smoke and Steel")],
  [Tasks and dated reminders], [#wikilink("CFP - Colloquium on Documentation and Its Futures 2027")],
  [A repeating date], [#wikilink("Reading Group")],
  [A whole note as an Agenda item], [#wikilink("Proposal - The Screen on the Work Table") (its *due* and *task* properties)],
  [Notes copied with Compose], [The proposal's *derived-from* property],
  [Structure notes], [#wikilink("Universal knowledge"), #wikilink("Thesis Chapter 2 Outline")],
)

New notes made with `Ctrl+N` go in the top folder, and `Ctrl+D` makes today's daily note. There is also a *Permanent Note* button in the toolbar, which uses the notebox's own scaffold to start a note in `Notes/`.

== About the sources <sources>

Athena quotes short passages from each source, with the exact page or section, and never reproduces a whole work except two short public-domain poems. The full texts are not included; the bibliography links to each one where it can be read online.

- Otlet, _Traité de documentation_ (1934); Wells, _World Brain_ (1938); Mallarmé, _Un coup de dés_ (1897); Sandburg, _Smoke and Steel_ (1920), including the page scan; Spinoza, _The Ethics_ (1677, Elwes translation): public domain.
- Shannon, "A Mathematical Theory of Communication" (1948): quoted briefly for study.
- IFLA Code of Ethics (2012), English and French: Creative Commons Attribution 4.0.
- Hayashi, "The Units of Time in Ancient and Medieval India" (2017): Creative Commons Attribution-ShareAlike 4.0.
- Aaron, _Code Music with Sonic Pi_ (2016): Creative Commons Attribution-NonCommercial-ShareAlike 3.0.
- Fast, "Introduction to the Zettelkasten Method" (2020): paraphrased, not quoted.
\

#line(length: 100%)
\

#callout("important")[Please do not use the content of this notebox as factual. It was mostly generated using artificial intelligence. Although it references many real sources, its purpose is to represent a fictional example of ways that someone might use InkyCap. ]

# The Mycelial View

> **Audience:** developers and researchers extending or studying InkyCap's
> emergent-concept visualization.
> **Status:** living reference. Update it when the corpus engine, the command,
> or the layout changes.

The Mycelial View is InkyCap's answer to "where does my knowledge want to grow
next?" It is **not** a backlink graph — its job is finding *gaps*: areas the
user could expand or develop. It surfaces five things a plain link graph
cannot:

- **Latent links**: existing notes you *mention by name* across your writing
  but never actually wikilinked. Missed connections. (Dangling wikilinks —
  links to pages never created — are deliberately **not** part of this
  signal: latency means an *unlinked mention of a page that exists*, and the
  editor already surfaces dangling links inline. Recorded 2026-08-25.)
- **Emergent concepts**: recurring terms and phrases that appear across several
  related notes but have **no page of their own**: ideas you have developed
  implicitly without yet naming them.
- **Kindred notes**: notes semantically close to the anchor with *no link path*
  to it — two circles of thought that never touch.
- **Under-developed hubs**: notes referenced often but barely written (high
  backlink count, low word count) — surfaced in the Growth panel plus a badge.
- **Open questions**: question sentences left across the neighborhood's prose
  — surfaced in the Growth panel.

The metaphor: in a forest, mycelial threads route nutrients along paths that
form *organically* in response to what is actually in the soil, not along a
fixed map. The view shows the connections that formed in your notebox without
you deliberately building them.

This document describes what the code actually does today. The techniques are
deliberately classical (TF-IDF from the 1970s, PMI from information theory).
The system counts statistical patterns; *you* decide which ones mean something.

---

## 1. Pipeline overview

```
 note source (.typ)
      │  text_projection::project()  - Typst AST → prose tokens
      ▼
 CorpusStats  (corpus_stats/)        - TF-IDF, PMI, cosine; incremental
      │
      ▼
 get_mycelial_data(path, depth)      - commands/mycelial.rs
   neighborhood = link-graph BFS  ∪  semantically-similar notes
   → latent links + emergent concepts + node/edge roles
      │  IPC (MycelialData)
      ▼
 MycelialView.tsx + mycelial-layout.ts
   force-directed layout → boxes + connections, interactions
```

Two halves: a **Rust corpus engine** that maintains per-notebox statistics
incrementally, and a **frontend view** that requests an analysis for one note
and lays it out.

---

## 2. The corpus engine (`src-tauri/src/corpus_stats/`)

### 2.1 What it counts

`CorpusStats` (in `mod.rs`) maintains, for the whole notebox:

- **Unigram, bigram, and trigram** document-frequencies and corpus-wide counts.
- Per-document *term counts* (membership, term frequency, and exact
  subtraction on edit), and for bigrams and trigrams both *occurrence lists*
  (exact subtraction) and *unique sets* (fast neighbourhood-membership tests).
- Per-document word counts and the corpus totals that PMI's denominators need.

Removing a document subtracts every occurrence it added. (Before 2026-12 the
corpus-wide word counts were only removed when a word left the last note, so
each save inflated them; a long-used notebox had totals 31 times too high,
which pushed every phrase's NPMI towards zero and let single words take over
the view.)

The token stream comes from `search::text_projection::project()`, which walks
the **parsed Typst AST** and tags each token with a `TokenKind`: `Prose` (body
text), `Heading`, `Name` (the string argument of `#wikilink`, `#tag` or
`#image`) or `Code`. Search uses every token; the corpus engine uses:

- **Prose and heading words for word counts** (TF-IDF, similarity), since a
  heading says what a note is about.
- **Prose only for phrases** (bigrams and trigrams, via `prose_tokens`), since
  a heading is a label, often one a template puts in many notes ("Main
  Findings").
- **No names or code at all.** A wikilink target is a page the writer already
  linked; counting it turned a linked person's surname into a "potential
  page". Where tokens are left out, `tokens_of_kind` marks a phrase break so
  the words on either side never join.

The `#note(...)` metadata block and import lines are excluded by construction.
**This is by design:** properties like `title` and `description` are
*explicit* knowledge you already named; feeding them in would drown out the
latent signal the view exists to surface.

### 2.2 The scores

- **TF-IDF**: `tf = term_count / doc_word_count`, `idf = ln(total_docs /
  doc_freq)`. Distinctiveness: a term frequent in one note but rare across the
  notebox scores high; a term that is everywhere scores ~0.
- **NPMI** (bigrams): `pmi / (−log₂ P(w₁w₂))`, clamped to `[0, 1]`, where
  `pmi = log₂( P(w₁w₂) / (P(w₁)·P(w₂)) )`. How much more often two words
  co-occur than chance predicts — the signal that two words are a *phrase*
  ("social epistemology") not two independent words. The normalization is
  load-bearing: raw PMI is unbounded (8–12 bits for a real collocation) and
  used to dominate the blend, making the ranking effectively corpus-global —
  the historical "same suggestions from every anchor" failure.
- **Cosine similarity** (`similar_docs_scored` / `similarity_map`): ranks
  notes by the cosine of their TF-IDF vectors. This is what gives an
  *unlinked* note a meaningful neighborhood, and (scored) what feeds
  anchor-weighted proximity and kindred-note detection.
- **Anchor-weighted proximity**: each neighborhood note's "contains the term"
  vote is weighted by `max(cosine-to-center, 0.9^BFS-depth)` (weights built by
  the command layer). Presence in the notes *closest to this anchor* counts
  most — the reason two different anchors rank differently.
- **Focus**: how much of a term's use is close to the anchor, the summed
  weights of the neighbourhood notes containing it over the number of notes
  containing it anywhere. High for a term used mostly near the anchor, low
  for one used all over the notebox ("change") or only in loosely related
  notes.
- **Specificity**: how rare the term's words are, their average IDF over the
  largest possible. NPMI says whether words belong together, not whether they
  are ordinary; specificity separates "unwanted persuasion attempts" from
  stock phrases built of everyday words ("recurring zoom meeting", "wide
  variety").
- **Composite concept score**, computed in two passes: gather raw components,
  then blend after normalizing the TF-IDF component by the run's maximum (its
  raw scale is idf/word-count units; the others already live in `[0, 1]`).
  The distinctiveness part is `tfidf_weight·tfidf_n` for a word and
  `pmi_weight·npmi` (or trigram cohesion) for a phrase; every emergent concept
  adds `proximity_weight·wprox + focus_weight·focus +
  specificity_weight·specificity`, and phrases get a **bigram boost (1.6×)** or
  **trigram boost (2.0×)**. Latent links leave out focus and specificity. The
  TF-IDF scale includes single words the rules below turn away, so one-word
  latent names are measured the same way however many words are suggested.
- **MMR selection**: the final `top_k` slots are filled greedily by `score ·
  (1 − diversity_lambda · max-Jaccard-overlap(source notes, already
  selected))`, so one dense pair of notes (often a passage copied into two
  notes) can't supply every suggestion. The penalty is a share of the score,
  so it works the same whatever the scores' scale.
- **Floor**: concepts scoring under `min_relative_score` of the best are
  dropped (fewer suggestions rather than weak ones). There is no cap on
  single words: they qualify through the candidate rules below, so a
  neighbourhood about several one-word ideas can show them all.
- **Stable results**: scores are compared through `score_key` (rounded to
  nine decimal places), and candidates are sorted by term before stitching.
  Sums taken in hash-map order differ in their last bits between runs, and a
  notebox with near-duplicate notes has many exact ties, so without this the
  same note could show a different list each time.

### 2.2a Candidate rules

Before scoring, a term must:

- recur (the frequency floors below) in the notebox and in at least
  `min_neighborhood_presence` neighbourhood notes;
- have no page, and not sit inside the name of a page in the neighbourhood
  (that page covers it);
- contain no number (dates, years, meeting IDs);
- not be a **fragment of a longer phrase**: if one phrase a word longer
  accounts for at least `nested_phrase_ratio` of its occurrences, the longer
  phrase is the candidate instead (a first name inside a full name,
  "immunization" inside "medical immunization"). This is the nested-term
  idea from C-value term extraction;
- for a single word, be used at least twice in some neighbourhood note and
  have focus of at least `min_single_word_focus`. A lone word mentioned once
  here and once there is rarely a topic.

### 2.2b The threshold schedule

The old hard `min_corpus_size` cliff is replaced by corpus-size bands
(`SPARSE_CORPUS_DOCS = 10`, `GROWING_CORPUS_DOCS = 50`):

| Corpus size | Emergent concepts | Frequency floors |
|---|---|---|
| < 10 docs | off (statistics are noise) | — |
| 10–49 docs | on, flagged "early growth" in the UI | `min_doc_freq` etc. relax to 2 |
| ≥ 50 docs | on | config defaults |

**Latent links are exempt** from all of it (they run from 2 docs up): they are
name matching, not statistics, and a small notebox is exactly where connecting
the first pages matters. Latent detection is *name-driven* — each existing
page name (1–3 words, all words ≥ 2 chars and non-stopword) is looked up
directly in the per-doc n-gram sets — rather than filtered out of the corpus
frequency tables, so no frequency gate applies.

### 2.3 Phrase boundaries and shingle stitching

Two refinements keep multi-word output meaningful:

- **Punctuation-aware n-grams.** `TextToken` carries a `phrase_break_before`
  flag, set by the projector when it discards a structural punctuation mark
  (comma, paren, slash, colon, spaced em-dash …). The n-gram extractors break a
  run at a phrase break exactly as they break at a stopword. This is the fix for
  the classic failure where a parenthetical list like *"4 institutes (CIADI,
  Milieux, NextGen Cities, AppliedAI)"* produced garbage trigrams sliding across
  comma boundaries. With breaks honoured, "CIADI, Milieux" was never a bigram;
  the members fall back to scoring on their own.
- **Shingle stitching.** Overlapping windows ("a b c", "b c d", "c d e") over
  one genuine run are fused by `stitch_overlapping_shingles()` into the single
  longest phrase, keeping the best score and the union of source notes. The
  command layer re-verifies the stitched phrase appears verbatim in a source
  note before trusting it. A stitched phrase that equals an existing longer
  candidate is merged with it (`merge_duplicate_terms`).

### 2.4 Stopwords and dictionary: three layers

`stopwords.rs` builds the active stopword set from:

1. **Built-in** English + French lists (from
   [stopwords-iso](https://github.com/stopwords-iso/stopwords-iso), MIT),
   merged unconditionally; false positives merely suppress a non-interesting
   tendril, so language detection is unnecessary.
2. **`<notebox>/.inkycap/mycelial-stopwords.txt`**: user-excluded terms (one
   per line, `#` comments). Their domain boilerplate: a university name, a
   project codename.
3. **`<notebox>/.inkycap/dictionary.txt`**: force-*included* terms that
   override stopword membership (also the spell-check allowlist).

`is_builtin_stopword()` lets the UI distinguish "rescue by removing your line"
from "rescue by adding to the dictionary" when a user wants a suppressed term
back.

### 2.5 Incremental updates and persistence

The engine updates per save: `update_doc(path, tokens)` is remove-then-add, so
a re-index subtracts the document's old contribution and adds the new one in
O(words). `remove_doc` only decrements `total_docs` when the document was
actually present, a guard that prevents bulk re-imports (which call
`update_doc` for never-seen docs) from leaving the counter stuck; a
`resync_total_docs()` repairs older persisted snapshots.

State is serialized with `bincode` to the OS cache directory keyed by a hash of
the notebox root (alongside the search index, **not** inside the notebox).
Stopwords are `#[serde(skip)]` and reloaded from the notebox files after
deserialization. The file starts with `CORPUS_FORMAT`; a snapshot with another
marker (an older layout, or older counting rules) is rebuilt rather than
read, since bincode doesn't describe its own layout. **Change the marker
whenever `CorpusStats`'s fields or what gets counted change.**

### 2.6 Config (`config.rs`)

`MycelialConfig` holds the tunables. The defaults that shape output most:

| Field | Default | Meaning |
|---|---|---|
| `min_doc_freq` | 3 | a term must appear in ≥3 notes to count (relaxed to 2 under 50 docs) |
| `max_doc_freq_ratio` | 0.6 | skip terms in >60% of notes (too generic) |
| `min_corpus_size` | 20 | **retired** — superseded by the threshold schedule (kept for serde) |
| `min_neighborhood_presence` | 2 | a concept must recur in ≥2 neighborhood notes |
| `semantic_neighbors` | 12 | how many cosine-similar notes join the neighborhood |
| `top_k` | 12 | max suggestions returned |
| `pmi/tfidf/proximity_weight` | 0.4 / 0.3 / 0.3 | composite-score blend |
| `focus_weight` / `specificity_weight` | 0.3 / 0.3 | emergent concepts only |
| `bigram_boost` / `trigram_boost` | 1.6 / 2.0 | phrase-over-word multipliers |
| `diversity_lambda` | 0.7 | MMR overlap penalty, a share of the score (0 = pure score order) |
| `nested_phrase_ratio` | 0.7 | share of a term's occurrences inside one longer phrase that makes it a fragment |
| `min_single_word_focus` | 0.1 | lowest focus a single word may have |
| `min_relative_score` | 0.5 | drop concepts under this share of the best |
| `kindred_min_similarity` / `kindred_max` | 0.15 / 3 | kindred-note floor and graph cap |
| `hub_min_backlinks` / `hub_max_words` | 3 / 200 | under-developed-hub thresholds |
| `question_min_words` / `_max_per_note` / `_max_total` | 4 / 3 / 12 | open-question gates |

Below 10 docs the command returns an empty *concept* set (latent links still
run) and the UI says the notebox is still growing; between 10 and 49 docs the
view carries an "early growth" notice. Intentional honesty, not a stub.

---

## 3. The command (`src-tauri/src/commands/mycelial.rs`)

`get_mycelial_data(path, max_depth)` builds one analysis centred on `path`:

1. **Link-graph BFS** (shared `bfs_link_graph()` helper, depth clamped to 3)
   over forward + back links → the explicit-link part of the neighborhood,
   with per-note depths for the weighting below.
2. **Existing-pages map** from the `PropertyIndex`: every note's stem, `title`,
   and aliases, lowercased. This is how a candidate is classified: matches an
   existing page → *latent link*; matches nothing → *emergent concept*.
3. **Neighborhood = link-graph ∪ `similar_docs_scored(center,
   semantic_neighbors)`**, plus an **anchor-weight map**: each note weighs
   `max(cosine-to-center, 0.9^depth)` (center = 1.0). The union is the key
   design correction over a naive "neighborhood = link graph"; the weights are
   what make the analysis anchor-specific. Kindred candidates and hub word
   counts are gathered in the same corpus-lock scope.
4. **Link-index snapshot** (one lock scope, never held across file I/O):
   forward links for the already-linked filter and backlink counts for hubs.
5. **Latent links**: candidates' mentions filtered to notes that don't
   already wikilink the target (located via `resolve_mention`), then
   MMR-selected and normalized (the analyzer returns raw scores so this
   layer owns final selection).
6. **Emergent concepts**: scored candidates with their source mentions
   resolved; concepts with no resolvable mention are dropped.
7. **Role partition**: notes split into **source notes** (provenance: where a
   signal emerged) and **context notes** (wikilink neighbours that surfaced
   *no* signal — listed in the right panel's Linked Context tab, not drawn in
   the graph).
8. **Kindred notes**: semantically-similar candidates with no link path within
   the BFS depth, kept only if not already rendered in another role, capped at
   `kindred_max`, each with its top shared distinctive terms.
9. **Under-developed hubs**: linked-neighborhood notes with
   `backlinks ≥ hub_min_backlinks` and `words ≤ hub_max_words`, ranked by
   reference density, capped at 6.
10. **Open questions**: `extract_questions` over the highest-weighted ≤ 30
    neighborhood notes (a `?` must directly follow projected prose, with ≥
    `question_min_words` tokens since the last sentence terminator), capped
    per note and in total.

`resolve_mention()` reads a note, projects it through the *same*
`text_projection`, finds the term among the prose tokens (where it was
counted) as consecutive tokens on a line, and returns a ~160-char snippet plus
the byte range, so a click can open the note and highlight the exact spot. The
snippet is the line as readable text (`readable_line`: markup between words
left out, link names kept so a sentence still reads) and starts a little
before the match when the line is too long to show whole.

### Node roles and edge types

| Node role | Meaning |
|---|---|
| **center** | the note the analysis is built around (pinned at the layout origin) |
| **emergent** | a concept with no page yet: the payoff; click to *crystallize* it into a new note |
| **latent** | an existing page mentioned without a wikilink |
| **kindred** | a note similar to the anchor with no link path to it; shows shared vocabulary, click recenters |
| **source** | a note a signal emerged from (provenance) |
| **context** | a wikilink neighbour with no signal — listed in the Linked Context panel, not drawn |

| Edge type | Meaning |
|---|---|
| **emergent** | concept → the notes it emerged from (width ∝ score) |
| **latent** | mention → the existing page it points at (width ∝ score) |
| **kindred** | anchor → kindred note (long-dashed; width ∝ similarity) |
| **anchor** | a real wikilink among center/source notes (fixed thin weight) |

There is **no concept-to-concept edge** in the literal graph: two emergent
concepts relate only *through a shared source note*. Clusters appear wherever
source notes are shared, which is why an analysis can show two visually
separate islands (e.g. a set of notes pulled in purely by semantic similarity,
wikilinked among themselves but with no link path back to the center).

### Stopword commands

`add_mycelial_stopword`, `rescue_mycelial_term` (append to dictionary),
`remove_mycelial_stopword`, and `ensure_mycelial_stopwords_file` let the UI tune
the corpus without hand-editing files; each recomputes the view.

---

## 4. The frontend

### 4.1 Layout (`src/lib/mycelial-layout.ts`)

A hand-rolled force-directed simulation (no D3): springs along edges, pairwise
repulsion, and gentle gravity toward the origin, seeded deterministically so the
same input lays out the same way. Several constraints earn their keep:

- **Component tethering.** The spring graph is frequently *disconnected* (an
  island whose source notes never reach the center). Union-find detects each
  component; an **invisible tether spring** from the center to a representative
  node pulls every island into one cohesive graph instead of letting weak
  gravity park it offscreen (which forced fit-to-view down to unusable zoom).
- **Long-edge compaction.** A post-pass (`compactLongEdges`) hard-caps any edge
  longer than `SPRING_LENGTH × 2.2`, reeling in pendant nodes that a single
  weak spring couldn't hold against whole-cluster repulsion.
- **Overlap resolution** uses a genuinely fixed card height and radial pushes so
  boxes don't conceal each other (the cause of the old "can't click the concept
  behind another" bug).

### 4.2 The view (`src/components/MycelialView.tsx`)

- **Rendering** splits SVG edges from HTML (`foreignObject`-free) boxes on
  separate pan/zoom transforms, a deliberate workaround for a WebKitGTK
  `foreignObject` repaint issue.
- **Interactions:**
  - Click a **source note** or a **kindred note** → recenter the graph on it
    (with a history trail).
  - Click an **emergent concept** → create a new note titled with the concept,
    pre-populated with wikilinks back to its provenance notes (so the new page
    records *how it emerged*). Long (4+ word) phrases open a title editor first
    so the user can trim the page name.
  - Click a **latent link** → a mention picker (snippet + highlight) opens the
    chosen note at the exact spot to add the wikilink.
  - Right-click any note-backed box (anchor, source, kindred, latent target)
    → "Open in new tab" opens the note in the editor, since left-click is
    taken by recenter / the picker (e.g. read a kindred note to see what
    makes it kindred). Right-click an emergent concept → add to stopwords; a
    `+ stopword` control on the legend lets the user pre-empt noise terms.
  - A **sprout badge** on a note box marks an under-developed hub (tooltip:
    backlinks · words); detail lives in the Growth panel.
- **Legend filters** isolate a kind. When exactly one non-center kind is shown,
  the view synthesizes faint dotted **pathway edges** between siblings that
  share a source note, turning "hide everything else" into "show how these
  relate." Clicking the center legend entry pulses the center rather than
  blanking the canvas.
- **Per-tab caching.** Layout, zoom, pan, filters, history, and the Growth
  data are cached per tab (`src/stores/mycelial.ts`) so switching tabs and
  back is instant and two Mycelial tabs coexist. A `requestMycelialReload()`
  custom event triggers recompute after stopword edits.
- **Right panel** (when a Mycelial tab is focused): three sub-tabs — **Linked
  Context** (wikilink neighbours with no signal), **Growth**
  (`MycelialGrowthPanel`: under-developed pages + open questions, each row
  deep-linking into the note), and **Concept Filtering** (suppressed terms +
  stopword editor). This split is deliberate: secondary data lives in panels,
  not the graph — the lesson of the abandoned "horizon ring".
- **Young-notebox notice.** Below 50 indexed docs the view shows a one-line
  "early growth" banner (mirrors the backend's `GROWING_CORPUS_DOCS` band).

---

## 5. Tuning notes for a few-thousand-note notebox

Judge a change by running the same anchors before and after it with the
`mycelial_bench` example, which prints each potential page with the parts of
its score (`ScoreParts`), the latent links and the kindred notes:

```sh
cargo run --release --example mycelial_bench -- [--depth N] /path/to/notebox NOTE...
```

`NOTE` is a path inside the notebox or part of a file name. It works on a
temporary copy, so the notebox and the app's caches are untouched. Its output
quotes the notes: keep it on your own machine, and use invented examples in
anything committed.

- Corpus stats build during index build; it's tokenization + hashmap inserts,
  expected sub-second even at thousands of notes. Watch build time if you change
  the extraction cost.
- Too many generic suggestions → raise `min_doc_freq`. Too few → lower it.
- Crowded tendrils → depth 1 (fewer nodes, more room) is the quickest relief.
- The stopword file is the intended escape hatch once you see which domain terms
  surface that aren't interesting.

---

## 6. Key files

| Concern | Path |
|---|---|
| Corpus engine | `src-tauri/src/corpus_stats/mod.rs` |
| Config defaults | `src-tauri/src/corpus_stats/config.rs` |
| Stopwords/dictionary | `src-tauri/src/corpus_stats/stopwords.rs` |
| The command | `src-tauri/src/commands/mycelial.rs` |
| Tokenizer + question extraction | `src-tauri/src/search/text_projection.rs` |
| Tuning bench | `src-tauri/examples/mycelial_bench.rs` |
| View | `src/components/MycelialView.tsx` |
| Growth panel | `src/components/MycelialGrowthPanel.tsx` |
| Layout | `src/lib/mycelial-layout.ts` |
| Per-tab store | `src/stores/mycelial.ts` |
| User files | `<notebox>/.inkycap/mycelial-stopwords.txt`, `dictionary.txt` |

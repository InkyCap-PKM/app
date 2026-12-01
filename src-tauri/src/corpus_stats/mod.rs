//! Corpus statistics for the Mycelial View.
//!
//! Keeps unigram and bigram frequency tables across the notebox for TF-IDF
//! scoring and collocation detection, to find "emergent concepts": terms that
//! recur across connected notes but have no page yet.
//!
//! - **TF-IDF** scores a term by how frequent it is in a note against how common
//!   it is overall, giving a cluster's distinctive vocabulary.
//! - **PMI** measures whether a bigram occurs together more often than chance,
//!   separating phrases ("epistemic humility") from accidental neighbours ("the
//!   reason").
//! - **Scoring** ranks candidates in a note's neighbourhood (linked and similar
//!   notes) by a weighted blend of TF-IDF or NPMI, proximity, focus and
//!   specificity, where each neighbouring note's vote is weighted by its
//!   similarity to the anchor. MMR selection then spreads the suggestions
//!   across the neighbourhood.
//!
//! Only what the writer wrote counts: see `add_doc` for which tokens feed
//! word counts and which feed phrases.

pub mod config;
pub mod stopwords;
mod stopwords_data;

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::search::text_projection::{prose_tokens, tokens_of_kind, TextToken, TokenKind};
pub use config::MycelialConfig;

/// Separator used in bigram keys: "word1\x1fword2"
const BIGRAM_SEP: char = '\x1f';
/// `BIGRAM_SEP` as a `&str`, for `join` call sites.
const BIGRAM_SEP_STR: &str = "\x1f";

/// Upper bound on the words in a page name the latent-link pass will match.
/// Longer names are found through their trigrams; this only stops a
/// pathological name from driving an unbounded scan.
const MAX_PAGE_NAME_WORDS: usize = 8;

/// The corpus-wide frequency statistics index.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorpusStats {
    pub total_docs: usize,
    /// term → number of documents containing it
    pub doc_freq: HashMap<String, usize>,
    /// bigram key → number of documents containing the adjacent pair
    pub bigram_doc_freq: HashMap<String, usize>,
    /// bigram key → total corpus-wide occurrence count
    pub bigram_count: HashMap<String, usize>,
    /// trigram key → number of documents containing the adjacent triple
    pub trigram_doc_freq: HashMap<String, usize>,
    /// trigram key → total corpus-wide occurrence count
    pub trigram_count: HashMap<String, usize>,
    /// term → total corpus-wide occurrence count
    pub unigram_count: HashMap<String, usize>,
    /// Total number of unigram tokens across the corpus (cached for PMI denominator)
    pub total_unigrams: usize,
    /// Total number of bigram token pairs across the corpus
    pub total_bigrams: usize,
    /// Per-document term counts, for neighbourhood membership, term frequency
    /// and exact subtraction on removal
    doc_unigrams: HashMap<PathBuf, HashMap<String, usize>>,
    /// Per-document bigram occurrence lists (for count subtraction on removal)
    doc_bigrams: HashMap<PathBuf, Vec<String>>,
    /// Per-document unique bigram sets (for fast neighborhood membership queries)
    doc_bigram_sets: HashMap<PathBuf, HashSet<String>>,
    /// Per-document trigram occurrence lists (for count subtraction on removal)
    doc_trigrams: HashMap<PathBuf, Vec<String>>,
    /// Per-document unique trigram sets (for fast neighborhood membership queries)
    doc_trigram_sets: HashMap<PathBuf, HashSet<String>>,
    /// Per-document total word count (for accurate TF-IDF)
    doc_word_count: HashMap<PathBuf, usize>,
    /// Active stopword set
    #[serde(skip)]
    stopwords: HashSet<String>,
}

/// A scored emergent concept suggestion — a recurring term/phrase that has
/// no page of its own yet.
#[derive(Debug, Clone, Serialize)]
pub struct EmergentConcept {
    pub term: String,
    pub score: f64,
    pub source_notes: Vec<String>,
    pub doc_count: usize,
    pub is_bigram: bool,
    /// What `score` was built from, for tuning.
    pub parts: ScoreParts,
}

/// The parts an emergent concept's score was built from. Kept for tuning: the
/// `mycelial_bench` example prints them. Not shown in the view.
#[derive(Debug, Clone, Copy, Default, Serialize)]
pub struct ScoreParts {
    /// How distinctive the term is, in [0, 1]: TF-IDF scaled to the run's
    /// maximum for a single word, phrase cohesion (NPMI) for a phrase.
    pub distinct: f64,
    /// Weighted share of the neighbourhood's notes that contain the term, in
    /// [0, 1].
    pub presence: f64,
    /// How much of the term's use is close to the anchor, in (0, 1]: the
    /// weights of the neighbourhood notes containing it over the number of
    /// notes containing it anywhere.
    pub focus: f64,
    /// How rare the term's words are in the notebox, in [0, 1]: their average
    /// IDF over the largest possible. Common words ("meeting", "variety") make
    /// stock phrases rather than ideas.
    pub specificity: f64,
    /// Multiplier for the term's length in words.
    pub boost: f64,
    /// The blended score, before diversity selection and scaling.
    pub raw: f64,
}

/// A latent-link candidate: a recurring term that matches an existing page, so
/// notes mentioning it can be linked. `target_path` is the page; the command
/// layer narrows `source_notes` to notes not yet linking it.
#[derive(Debug, Clone, Serialize)]
pub struct LatentCandidate {
    pub term: String,
    pub target_path: String,
    pub score: f64,
    pub source_notes: Vec<String>,
    pub doc_count: usize,
    pub is_bigram: bool,
}

/// A term that would have been an emergent concept but is a stopword, shown so
/// the user can rescue a word that matters in their notebox.
#[derive(Debug, Clone, Serialize)]
pub struct ExcludedTerm {
    pub term: String,
    pub score: f64,
    /// Neighborhood notes the term recurs in — the "is this worth rescuing?"
    /// signal shown to the user.
    pub doc_count: usize,
    /// Which list filtered it: `"builtin"` (the bundled EN/FR lists, rescued
    /// through `dictionary.txt`) or `"user"` (`mycelial-stopwords.txt`, rescued
    /// by removing the line).
    pub source: String,
}

/// The growth signals surfaced for a note's neighborhood, plus the terms the
/// stopword filter held back (so the UI can make that filtering visible).
pub struct NeighborhoodAnalysis {
    pub emergent: Vec<EmergentConcept>,
    pub latent: Vec<LatentCandidate>,
    pub excluded: Vec<ExcludedTerm>,
}

impl CorpusStats {
    /// Create a new empty instance with stopwords loaded.
    pub fn new(notebox_root: Option<&Path>) -> Self {
        Self {
            total_docs: 0,
            doc_freq: HashMap::new(),
            bigram_doc_freq: HashMap::new(),
            bigram_count: HashMap::new(),
            trigram_doc_freq: HashMap::new(),
            trigram_count: HashMap::new(),
            unigram_count: HashMap::new(),
            total_unigrams: 0,
            total_bigrams: 0,
            doc_unigrams: HashMap::new(),
            doc_bigrams: HashMap::new(),
            doc_bigram_sets: HashMap::new(),
            doc_trigrams: HashMap::new(),
            doc_trigram_sets: HashMap::new(),
            doc_word_count: HashMap::new(),
            stopwords: stopwords::build_stopwords(notebox_root),
        }
    }

    /// Reload stopwords (e.g., after user edits the stopword/dictionary files).
    pub fn reload_stopwords(&mut self, notebox_root: Option<&Path>) {
        self.stopwords = stopwords::build_stopwords(notebox_root);
    }

    /// Build from a full set of documents (cold start).
    pub fn build(docs: &[(PathBuf, &str)], notebox_root: Option<&Path>) -> Self {
        let mut stats = Self::new(notebox_root);
        for (path, content) in docs {
            let tokens = crate::search::text_projection::project(content);
            stats.add_doc(path, &tokens.tokens);
        }
        stats
    }

    /// Add a document's contribution to corpus statistics. Link targets, tag
    /// and file names and code are left out: they name things the writer
    /// already linked or labelled. Heading words count as words, since they
    /// say what a note is about, but never form phrases: a heading is a label,
    /// often one a template put in many notes.
    fn add_doc(&mut self, path: &Path, tokens: &[TextToken]) {
        self.total_docs += 1;
        let word_tokens = tokens_of_kind(tokens, |k| {
            matches!(k, TokenKind::Prose | TokenKind::Heading)
        });
        let tokens = prose_tokens(tokens);

        let mut term_counts: HashMap<String, usize> = HashMap::new();
        for token in &word_tokens {
            let word = token.word.to_lowercase();
            if is_counted_word(&word, &self.stopwords) {
                *term_counts.entry(word).or_insert(0) += 1;
            }
        }

        let word_count: usize = term_counts.values().sum();
        self.total_unigrams += word_count;
        self.doc_word_count.insert(path.to_path_buf(), word_count);

        // Unigram document frequency + corpus counts
        for (word, &n) in &term_counts {
            *self.unigram_count.entry(word.clone()).or_insert(0) += n;
            *self.doc_freq.entry(word.clone()).or_insert(0) += 1;
        }

        // Bigrams: adjacent non-stopword tokens on the same line
        let bigrams_vec = extract_bigrams_from_tokens(&tokens, &self.stopwords);
        self.total_bigrams += bigrams_vec.len();
        let mut seen_bigrams: HashSet<String> = HashSet::new();
        for bg in &bigrams_vec {
            *self.bigram_count.entry(bg.clone()).or_insert(0) += 1;
            seen_bigrams.insert(bg.clone());
        }
        for bg in &seen_bigrams {
            *self.bigram_doc_freq.entry(bg.clone()).or_insert(0) += 1;
        }

        // Trigrams: three adjacent non-stopword tokens on the same line.
        let trigrams_vec = extract_trigrams_from_tokens(&tokens, &self.stopwords);
        let mut seen_trigrams: HashSet<String> = HashSet::new();
        for tg in &trigrams_vec {
            *self.trigram_count.entry(tg.clone()).or_insert(0) += 1;
            seen_trigrams.insert(tg.clone());
        }
        for tg in &seen_trigrams {
            *self.trigram_doc_freq.entry(tg.clone()).or_insert(0) += 1;
        }

        // Store for incremental subtraction and neighborhood queries
        self.doc_unigrams.insert(path.to_path_buf(), term_counts);
        self.doc_bigrams.insert(path.to_path_buf(), bigrams_vec);
        self.doc_bigram_sets
            .insert(path.to_path_buf(), seen_bigrams);
        self.doc_trigrams.insert(path.to_path_buf(), trigrams_vec);
        self.doc_trigram_sets
            .insert(path.to_path_buf(), seen_trigrams);
    }

    /// Remove a document's contribution from corpus statistics.
    fn remove_doc(&mut self, path: &Path) {
        // Only count a removal when the document is present. `update_doc` is
        // remove-then-add, so adding a new document through it must not decrement
        // `total_docs`. `doc_word_count` is the presence map.
        if self.doc_word_count.contains_key(path) && self.total_docs > 0 {
            self.total_docs -= 1;
        }

        // Subtract total word count
        if let Some(wc) = self.doc_word_count.remove(path) {
            self.total_unigrams = self.total_unigrams.saturating_sub(wc);
        }

        // Subtract unigram counts and doc_freq. Every occurrence is
        // subtracted, so a note saved many times counts once.
        if let Some(unigrams) = self.doc_unigrams.remove(path) {
            for (word, n) in &unigrams {
                if let Some(count) = self.unigram_count.get_mut(word) {
                    *count = count.saturating_sub(*n);
                    if *count == 0 {
                        self.unigram_count.remove(word);
                    }
                }
                if let Some(count) = self.doc_freq.get_mut(word) {
                    *count = count.saturating_sub(1);
                    if *count == 0 {
                        self.doc_freq.remove(word);
                    }
                }
            }
        }

        // Subtract bigram counts using the full occurrence list
        if let Some(bigrams) = self.doc_bigrams.remove(path) {
            self.total_bigrams = self.total_bigrams.saturating_sub(bigrams.len());
            for bg in &bigrams {
                if let Some(count) = self.bigram_count.get_mut(bg) {
                    *count = count.saturating_sub(1);
                    if *count == 0 {
                        self.bigram_count.remove(bg);
                    }
                }
            }
        }
        // Subtract bigram doc_freq using the unique set
        if let Some(bigram_set) = self.doc_bigram_sets.remove(path) {
            for bg in &bigram_set {
                if let Some(count) = self.bigram_doc_freq.get_mut(bg) {
                    *count = count.saturating_sub(1);
                    if *count == 0 {
                        self.bigram_doc_freq.remove(bg);
                    }
                }
            }
        }

        // Subtract trigram counts using the full occurrence list
        if let Some(trigrams) = self.doc_trigrams.remove(path) {
            for tg in &trigrams {
                if let Some(count) = self.trigram_count.get_mut(tg) {
                    *count = count.saturating_sub(1);
                    if *count == 0 {
                        self.trigram_count.remove(tg);
                    }
                }
            }
        }
        // Subtract trigram doc_freq using the unique set
        if let Some(trigram_set) = self.doc_trigram_sets.remove(path) {
            for tg in &trigram_set {
                if let Some(count) = self.trigram_doc_freq.get_mut(tg) {
                    *count = count.saturating_sub(1);
                    if *count == 0 {
                        self.trigram_doc_freq.remove(tg);
                    }
                }
            }
        }
    }

    /// Incrementally update statistics when a document changes.
    pub fn update_doc(&mut self, path: &Path, tokens: &[TextToken]) {
        self.remove_doc(path);
        self.add_doc(path, tokens);
    }

    /// Remove a document entirely (on file deletion).
    pub fn delete_doc(&mut self, path: &Path) {
        self.remove_doc(path);
    }

    /// Paths currently indexed — one entry per document. Used to reconcile a
    /// persisted snapshot against the current notebox on load.
    pub fn indexed_paths(&self) -> Vec<PathBuf> {
        self.doc_word_count.keys().cloned().collect()
    }

    /// Whether a document is currently indexed.
    pub fn contains_doc(&self, path: &Path) -> bool {
        self.doc_word_count.contains_key(path)
    }

    /// Recompute `total_docs` from the per-document maps (it must equal
    /// `doc_word_count.len()`). Call after loading a snapshot; older ones can
    /// have it far too low.
    pub fn resync_total_docs(&mut self) {
        self.total_docs = self.doc_word_count.len();
    }

    /// Compute TF-IDF for a term in a specific document context.
    pub fn tfidf(&self, term: &str, term_count_in_doc: usize, doc_word_count: usize) -> f64 {
        if doc_word_count == 0 || self.total_docs == 0 {
            return 0.0;
        }
        let tf = term_count_in_doc as f64 / doc_word_count as f64;
        let df = self.doc_freq.get(term).copied().unwrap_or(0);
        if df == 0 {
            return 0.0;
        }
        let idf = (self.total_docs as f64 / df as f64).ln();
        tf * idf
    }

    /// Compute Pointwise Mutual Information for a bigram.
    pub fn pmi(&self, bigram_key: &str) -> f64 {
        if self.total_bigrams == 0 || self.total_unigrams == 0 {
            return 0.0;
        }
        let parts: Vec<&str> = bigram_key.split(BIGRAM_SEP).collect();
        if parts.len() != 2 {
            return 0.0;
        }
        let (w1, w2) = (parts[0], parts[1]);

        let p_bigram = self.bigram_count.get(bigram_key).copied().unwrap_or(0) as f64
            / self.total_bigrams as f64;
        let total_uni = self.total_unigrams as f64;
        let p_w1 = self.unigram_count.get(w1).copied().unwrap_or(0) as f64 / total_uni;
        let p_w2 = self.unigram_count.get(w2).copied().unwrap_or(0) as f64 / total_uni;

        if p_w1 == 0.0 || p_w2 == 0.0 || p_bigram == 0.0 {
            return 0.0;
        }

        (p_bigram / (p_w1 * p_w2)).log2()
    }

    /// Normalized PMI of a bigram: `pmi / (−log₂ P(bigram))`, clamped to `[0,
    /// 1]`. Raw PMI is unbounded and would outweigh the other score components,
    /// which are all in `[0, 1]`. Negative association clamps to 0.
    pub fn npmi(&self, bigram_key: &str) -> f64 {
        if self.total_bigrams == 0 {
            return 0.0;
        }
        let count = self.bigram_count.get(bigram_key).copied().unwrap_or(0);
        if count == 0 {
            return 0.0;
        }
        let p_bigram = count as f64 / self.total_bigrams as f64;
        let denom = -p_bigram.log2();
        if denom <= 0.0 {
            // A one-bigram corpus: the pair is trivially fully cohesive.
            return 1.0;
        }
        (self.pmi(bigram_key) / denom).clamp(0.0, 1.0)
    }

    /// Inverse document frequency of a term (0 when unknown).
    fn idf(&self, term: &str) -> f64 {
        let df = self.doc_freq.get(term).copied().unwrap_or(0);
        if df == 0 || self.total_docs == 0 {
            0.0
        } else {
            (self.total_docs as f64 / df as f64).ln()
        }
    }

    /// TF-IDF vector and its norm for one document. Each term present weighs
    /// its IDF over the word count; how often it occurs is left out, so
    /// similarity rests on shared vocabulary rather than repetition. `None`
    /// for an unindexed or empty document.
    fn doc_vector(&self, path: &Path) -> Option<(HashMap<&str, f64>, f64)> {
        let terms = self.doc_unigrams.get(path)?;
        let wc = self.doc_word_count.get(path).copied().unwrap_or(1).max(1) as f64;
        let vec: HashMap<&str, f64> = terms
            .keys()
            .map(|t| (t.as_str(), self.idf(t) / wc))
            .collect();
        let norm: f64 = vec.values().map(|w| w * w).sum::<f64>().sqrt();
        if norm == 0.0 {
            None
        } else {
            Some((vec, norm))
        }
    }

    /// Cosine similarity of `path`'s TF-IDF vector against a prepared center
    /// vector. 0 when the doc is unindexed or empty.
    fn cosine_against(
        &self,
        center_vec: &HashMap<&str, f64>,
        center_norm: f64,
        path: &Path,
    ) -> f64 {
        let Some(terms) = self.doc_unigrams.get(path) else {
            return 0.0;
        };
        let wc = self.doc_word_count.get(path).copied().unwrap_or(1).max(1) as f64;
        let mut dot = 0.0;
        let mut norm_sq = 0.0;
        for t in terms.keys() {
            let w = self.idf(t) / wc;
            norm_sq += w * w;
            if let Some(cw) = center_vec.get(t.as_str()) {
                dot += w * cw;
            }
        }
        let norm = norm_sq.sqrt();
        if norm == 0.0 {
            0.0
        } else {
            dot / (center_norm * norm)
        }
    }

    /// The `m` documents most similar to `center` (cosine over TF-IDF), with
    /// scores. Widens a neighbourhood beyond its links and feeds kindred-note
    /// detection.
    pub fn similar_docs_scored(&self, center: &Path, m: usize) -> Vec<(PathBuf, f64)> {
        if self.total_docs == 0 || m == 0 {
            return Vec::new();
        }
        let Some((center_vec, center_norm)) = self.doc_vector(center) else {
            return Vec::new();
        };
        let mut scored: Vec<(f64, &PathBuf)> = Vec::new();
        for path in self.doc_unigrams.keys() {
            if path.as_path() == center {
                continue;
            }
            let cosine = self.cosine_against(&center_vec, center_norm, path);
            if cosine > 0.0 {
                scored.push((cosine, path));
            }
        }
        // Path tiebreak keeps equal-similarity results deterministic.
        scored.sort_by(|a, b| {
            score_key(b.0)
                .cmp(&score_key(a.0))
                .then_with(|| a.1.cmp(b.1))
        });
        scored
            .into_iter()
            .take(m)
            .map(|(s, p)| (p.clone(), s))
            .collect()
    }

    /// [`Self::similar_docs_scored`] without the scores.
    pub fn similar_docs(&self, center: &Path, m: usize) -> Vec<PathBuf> {
        self.similar_docs_scored(center, m)
            .into_iter()
            .map(|(p, _)| p)
            .collect()
    }

    /// Cosine similarity of each of `paths` to `center`, for weighting
    /// proximity votes. The centre maps to 1.0, unindexed notes to 0.
    pub fn similarity_map(&self, center: &Path, paths: &[PathBuf]) -> HashMap<PathBuf, f64> {
        let center_data = self.doc_vector(center);
        paths
            .iter()
            .map(|p| {
                let s = if p.as_path() == center {
                    1.0
                } else if let Some((ref vec, norm)) = center_data {
                    self.cosine_against(vec, norm, p)
                } else {
                    0.0
                };
                (p.clone(), s)
            })
            .collect()
    }

    /// Indexed prose word count of a document (stopword-filtered tokens), if
    /// the document is indexed. Feeds under-developed-hub detection.
    pub fn word_count_of(&self, path: &Path) -> Option<usize> {
        self.doc_word_count.get(path).copied()
    }

    /// The most distinctive terms two documents share, rarest first: the
    /// Mycelial View's explanation of why they are kindred.
    pub fn shared_distinctive_terms(&self, a: &Path, b: &Path, k: usize) -> Vec<String> {
        let (Some(sa), Some(sb)) = (self.doc_unigrams.get(a), self.doc_unigrams.get(b)) else {
            return Vec::new();
        };
        let (small, large) = if sa.len() <= sb.len() {
            (sa, sb)
        } else {
            (sb, sa)
        };
        let mut shared: Vec<&String> = small
            .keys()
            .filter(|t| large.contains_key(*t) && !self.stopwords.contains(t.as_str()))
            .collect();
        shared.sort_by(|x, y| {
            self.idf(y)
                .partial_cmp(&self.idf(x))
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| x.cmp(y))
        });
        shared.into_iter().take(k).cloned().collect()
    }

    /// Analyze a note's neighbourhood for two signals: **emergent concepts**
    /// (no page yet) and **latent links** (a page exists but the notes
    /// mentioning it don't link to it). `existing_pages` maps lowercased page
    /// names (stem, title or alias) to paths.
    ///
    /// `note_weights` gives each neighbourhood note its weight relative to the
    /// anchor (built by the command layer), so different anchors rank
    /// differently.
    ///
    /// Two passes: gather raw TF-IDF, NPMI and proximity under the corpus-size
    /// thresholds, then blend after scaling TF-IDF by the run's maximum.
    /// Emergent slots are filled by MMR. Latent candidates keep raw scores; the
    /// command layer merges, selects and normalizes them.
    pub fn analyze_neighborhood(
        &self,
        note_weights: &HashMap<PathBuf, f64>,
        existing_pages: &HashMap<String, String>,
        config: &MycelialConfig,
    ) -> NeighborhoodAnalysis {
        let empty = || NeighborhoodAnalysis {
            emergent: Vec::new(),
            latent: Vec::new(),
            excluded: Vec::new(),
        };
        // Latent links are name matching and work from the second note; only
        // the statistical signals are gated, below.
        if note_weights.is_empty() || self.total_docs < 2 {
            return empty();
        }
        let thresholds = effective_thresholds(config, self.total_docs);
        let max_doc_freq = (self.total_docs as f64 * config.max_doc_freq_ratio) as usize;

        let mut candidates: Vec<RawCandidate> = Vec::new();
        let mut excluded: Vec<ExcludedTerm> = Vec::new();

        // Latent links: look each page name up in the per-document n-gram sets
        // rather than the frequency tables, so a single mention counts. Names
        // of more than 3 words are found through their trigrams below; names
        // with a stopword or one-letter word aren't in the sets and are
        // skipped.
        for (name, target_path) in existing_pages {
            let words: Vec<&str> = name.split_whitespace().collect();
            // See `MAX_PAGE_NAME_WORDS`.
            if words.is_empty() || words.len() > MAX_PAGE_NAME_WORDS {
                continue;
            }
            if words
                .iter()
                .any(|w| w.len() < 2 || self.stopwords.contains(*w))
            {
                continue;
            }
            let (wprox, count, source_notes, distinct, distinct_is_tfidf) = if words.len() <= 3 {
                // Short names: exact key lookup in the indexed n-gram sets,
                // with the corpus df tables driving the ubiquity guard.
                let key = words.join(BIGRAM_SEP_STR);
                let df = self.ngram_doc_freq(&key, words.len());
                if df == 0 {
                    continue;
                }
                // Ubiquitous-name guard — only once the ratio has enough corpus
                // to mean something.
                if self.total_docs >= GROWING_CORPUS_DOCS / 2 && df > max_doc_freq {
                    continue;
                }
                let Presence {
                    share: wprox,
                    count,
                    notes: source_notes,
                    ..
                } = self
                    .weighted_presence(note_weights, |p| self.doc_contains(p, &key, words.len()));
                if count == 0 {
                    continue;
                }
                let (distinct, distinct_is_tfidf) = match words.len() {
                    1 => (self.avg_tfidf_weighted(&key, note_weights), true),
                    2 => (self.npmi(&key), false),
                    _ => (self.trigram_cohesion(&key), false),
                };
                (wprox, count, source_notes, distinct, distinct_is_tfidf)
            } else {
                // Names of 4+ words: a document contains the phrase if it
                // contains all its overlapping trigrams (as
                // `stitch_overlapping_shingles` assumes). Scans only the
                // neighbourhood.
                let tri_keys: Vec<String> =
                    words.windows(3).map(|w| w.join(BIGRAM_SEP_STR)).collect();
                // If any trigram never occurs, skip. `min_tri_df` is an upper
                // bound on the phrase's document frequency, so it stands in for
                // `df` in the ubiquity check.
                let mut min_tri_df = usize::MAX;
                let mut absent = false;
                for k in &tri_keys {
                    let df = self.trigram_doc_freq.get(k).copied().unwrap_or(0);
                    if df == 0 {
                        absent = true;
                        break;
                    }
                    min_tri_df = min_tri_df.min(df);
                }
                if absent {
                    continue;
                }
                if self.total_docs >= GROWING_CORPUS_DOCS / 2 && min_tri_df > max_doc_freq {
                    continue;
                }
                let Presence {
                    share: wprox,
                    count,
                    notes: source_notes,
                    ..
                } = self.weighted_presence(note_weights, |p| {
                    self.doc_trigram_sets
                        .get(p)
                        .is_some_and(|s| tri_keys.iter().all(|k| s.contains(k)))
                });
                if count == 0 {
                    continue;
                }
                // Cohesion of the weakest constituent trigram stands in for the
                // whole phrase's cohesion.
                let distinct = tri_keys
                    .iter()
                    .map(|k| self.trigram_cohesion(k))
                    .fold(f64::INFINITY, f64::min);
                (wprox, count, source_notes, distinct, false)
            };
            candidates.push(RawCandidate {
                term: words.join(" "),
                distinct,
                distinct_is_tfidf,
                wprox,
                focus: 0.0,
                specificity: 0.0,
                // No length boost: the boost favours unnamed phrases, an
                // emergent-bucket concern; latent ranks within its own bucket.
                boost: 1.0,
                source_notes,
                doc_count: count,
                is_bigram: words.len() > 1,
                latent_target: Some(target_path.clone()),
            });
        }

        // Emergent concepts: recurring words and phrases with no page, one
        // pass per phrase length. `tfidf_scale` collects the TF-IDF scale
        // single-word scores are measured against (see the blend below).
        let mut tfidf_scale = 0.0_f64;
        if thresholds.emergent_enabled {
            let extensions = self.extension_counts(note_weights);
            for len in 1..=3 {
                let included = match len {
                    1 => config.include_unigrams,
                    2 => config.include_bigrams,
                    _ => config.include_trigrams,
                };
                if included {
                    self.emergent_candidates(
                        len,
                        note_weights,
                        existing_pages,
                        config,
                        &thresholds,
                        max_doc_freq,
                        &extensions,
                        &mut candidates,
                        &mut excluded,
                        &mut tfidf_scale,
                    );
                }
            }
        }

        // Candidates were gathered in hash-map order, which varies between
        // runs; sort them so the steps below see them in the same order.
        candidates.sort_by(|a, b| a.term.cmp(&b.term));

        // Blend: scale TF-IDF by the run's maximum to match the [0, 1]
        // components, then apply the weights and n-gram boosts.
        // The scale includes words the single-word rules later turned away,
        // so a one-word page name (latent) is measured against the same scale
        // however many single words are suggested.
        let max_tfidf = candidates
            .iter()
            .filter(|c| c.distinct_is_tfidf)
            .map(|c| c.distinct)
            .fold(tfidf_scale, f64::max);
        let mut emergent: Vec<EmergentConcept> = Vec::new();
        let mut latent: Vec<LatentCandidate> = Vec::new();
        for c in candidates {
            let (distinct_n, distinct_weight) = if c.distinct_is_tfidf {
                let n = if max_tfidf > 0.0 {
                    c.distinct / max_tfidf
                } else {
                    0.0
                };
                (n, config.tfidf_weight)
            } else {
                (c.distinct, config.pmi_weight)
            };
            // Focus and specificity apply to emergent concepts only; latent
            // links rank by name match and presence.
            let focus_part = if c.latent_target.is_none() {
                config.focus_weight * c.focus + config.specificity_weight * c.specificity
            } else {
                0.0
            };
            let score = c.boost
                * (distinct_weight * distinct_n + config.proximity_weight * c.wprox + focus_part);
            if score <= 0.0 {
                continue;
            }
            match c.latent_target {
                Some(target) => latent.push(LatentCandidate {
                    term: c.term,
                    target_path: target,
                    score,
                    source_notes: c.source_notes,
                    doc_count: c.doc_count,
                    is_bigram: c.is_bigram,
                }),
                None => emergent.push(EmergentConcept {
                    term: c.term,
                    score,
                    source_notes: c.source_notes,
                    doc_count: c.doc_count,
                    is_bigram: c.is_bigram,
                    parts: ScoreParts {
                        distinct: distinct_n,
                        presence: c.wprox,
                        focus: c.focus,
                        specificity: c.specificity,
                        boost: c.boost,
                        raw: score,
                    },
                }),
            }
        }

        // Merge overlapping shingles ("a b c" + "b c d" → "a b c d") into one
        // phrase before ranking.
        stitch_overlapping_shingles(&mut emergent);
        merge_duplicate_terms(&mut emergent);

        // Drop phrases already covered by a page: an exact name only the
        // stitcher reassembled, or a phrase inside a neighbourhood page's
        // title.
        let neighborhood_pages: HashSet<String> = note_weights
            .keys()
            .map(|p| crate::storage::to_frontend_string(p))
            .collect();
        suppress_existing_page_phrases(&mut emergent, existing_pages, &neighborhood_pages);

        // Show fewer suggestions rather than weak ones: drop any far below the
        // best.
        let best = emergent.iter().map(|c| c.score).fold(0.0_f64, f64::max);
        emergent.retain(|c| c.score >= config.min_relative_score * best);

        // Sort by score, then term, for a stable order, then fill the emergent
        // slots by MMR.
        emergent.sort_by(|a, b| {
            score_key(b.score)
                .cmp(&score_key(a.score))
                .then_with(|| a.term.cmp(&b.term))
        });
        let mut emergent = mmr_select(
            emergent,
            config.top_k,
            config.diversity_lambda,
            |c: &EmergentConcept| c.score,
            |c: &EmergentConcept| c.source_notes.as_slice(),
        );
        normalize_scores(emergent.iter_mut().map(|c| &mut c.score));

        // Latent keeps extra candidates and raw scores for the command layer
        // (see `analyze_neighborhood`).
        latent.sort_by(|a, b| {
            score_key(b.score)
                .cmp(&score_key(a.score))
                .then_with(|| a.term.cmp(&b.term))
        });
        latent.truncate(config.top_k * 3);

        excluded.sort_by(|a, b| {
            score_key(b.score)
                .cmp(&score_key(a.score))
                .then_with(|| a.term.cmp(&b.term))
        });
        excluded.truncate(config.top_k);

        NeighborhoodAnalysis {
            emergent,
            latent,
            excluded,
        }
    }

    /// Where one term occurs in the neighbourhood. `contains` tells whether a
    /// note has the term.
    fn weighted_presence(
        &self,
        note_weights: &HashMap<PathBuf, f64>,
        contains: impl Fn(&Path) -> bool,
    ) -> Presence {
        let mut weight_sum = 0.0;
        let mut total_weight = 0.0;
        let mut count = 0usize;
        let mut notes: Vec<String> = Vec::new();
        for (path, w) in note_weights {
            total_weight += w;
            if contains(path) {
                weight_sum += w;
                count += 1;
                notes.push(crate::storage::to_frontend_string(path));
            }
        }
        // Sort so results (and the Mycelial layout) are stable.
        notes.sort();
        Presence {
            share: if total_weight > 0.0 {
                weight_sum / total_weight
            } else {
                0.0
            },
            weight: weight_sum,
            count,
            notes,
        }
    }

    /// Whether the note at `path` contains the `len`-word term `key`
    /// (`BIGRAM_SEP`-joined).
    fn doc_contains(&self, path: &Path, key: &str, len: usize) -> bool {
        match len {
            1 => self
                .doc_unigrams
                .get(path)
                .is_some_and(|m| m.contains_key(key)),
            2 => self
                .doc_bigram_sets
                .get(path)
                .is_some_and(|s| s.contains(key)),
            _ => self
                .doc_trigram_sets
                .get(path)
                .is_some_and(|s| s.contains(key)),
        }
    }

    /// How many notes contain the `len`-word term `key`.
    fn ngram_doc_freq(&self, key: &str, len: usize) -> usize {
        let table = match len {
            1 => &self.doc_freq,
            2 => &self.bigram_doc_freq,
            _ => &self.trigram_doc_freq,
        };
        table.get(key).copied().unwrap_or(0)
    }

    /// How many times the `len`-word term `key` occurs in the notebox.
    fn ngram_count(&self, key: &str, len: usize) -> usize {
        let table = match len {
            1 => &self.unigram_count,
            2 => &self.bigram_count,
            _ => &self.trigram_count,
        };
        table.get(key).copied().unwrap_or(0)
    }

    /// For each word and two-word phrase in the neighbourhood's notes, how
    /// many times its most frequent one-word-longer phrase occurs in the
    /// notebox ("medical immunization" for "immunization"). Feeds the
    /// nested-phrase test in [`Self::emergent_candidates`].
    fn extension_counts(&self, note_weights: &HashMap<PathBuf, f64>) -> HashMap<String, usize> {
        let mut out: HashMap<String, usize> = HashMap::new();
        let mut seen: HashSet<&str> = HashSet::new();
        for path in note_weights.keys() {
            let longer = [
                (self.doc_bigram_sets.get(path), &self.bigram_count),
                (self.doc_trigram_sets.get(path), &self.trigram_count),
            ];
            for (set, counts) in longer {
                for key in set.into_iter().flatten() {
                    if !seen.insert(key.as_str()) {
                        continue;
                    }
                    let count = counts.get(key).copied().unwrap_or(0);
                    // The phrase without its last word, and without its first.
                    let shorter = [
                        key.rsplit_once(BIGRAM_SEP).map(|(head, _)| head),
                        key.split_once(BIGRAM_SEP).map(|(_, tail)| tail),
                    ];
                    for part in shorter.into_iter().flatten() {
                        let slot = out.entry(part.to_string()).or_insert(0);
                        *slot = (*slot).max(count);
                    }
                }
            }
        }
        out
    }

    /// Emergent-concept candidates of `len` words (1 to 3), added to
    /// `candidates`. A term qualifies when it recurs in the notebox and the
    /// neighbourhood (the frequency floors), has no page, contains no number,
    /// and isn't nearly always part of one longer phrase; a single word must
    /// also be used more than once in some note. Stopwords that would qualify
    /// go to `excluded`, so the user can rescue them.
    #[allow(clippy::too_many_arguments)]
    fn emergent_candidates(
        &self,
        len: usize,
        note_weights: &HashMap<PathBuf, f64>,
        existing_pages: &HashMap<String, String>,
        config: &MycelialConfig,
        thresholds: &EffectiveThresholds,
        max_doc_freq: usize,
        extensions: &HashMap<String, usize>,
        candidates: &mut Vec<RawCandidate>,
        excluded: &mut Vec<ExcludedTerm>,
        tfidf_scale: &mut f64,
    ) {
        let (df_table, min_doc_freq, boost) = match len {
            1 => (&self.doc_freq, thresholds.min_doc_freq, 1.0),
            2 => (
                &self.bigram_doc_freq,
                thresholds.min_doc_freq,
                config.bigram_boost,
            ),
            _ => (
                &self.trigram_doc_freq,
                thresholds.trigram_min_freq,
                config.trigram_boost,
            ),
        };
        for (key, &df) in df_table {
            if df < min_doc_freq || df > max_doc_freq {
                continue;
            }
            let count = self.ngram_count(key, len);
            if len == 2 && count < thresholds.bigram_min_freq {
                continue;
            }
            let term = key.replace(BIGRAM_SEP, " ");
            // Existing-page names are the latent pass's business.
            if existing_pages.contains_key(&term) {
                continue;
            }
            let presence = self.weighted_presence(note_weights, |p| self.doc_contains(p, key, len));
            // An emergent concept must recur across the neighbourhood; a term
            // in a single note is just a word.
            if presence.count < config.min_neighborhood_presence {
                continue;
            }
            if len == 1 && self.stopwords.contains(key) {
                // A stopword that recurs like an emergent concept is recorded
                // as suppressed, so the UI can offer to rescue it.
                let avg_tfidf = self.avg_tfidf_weighted(key, note_weights);
                let score =
                    config.tfidf_weight * avg_tfidf + config.proximity_weight * presence.share;
                if score > 0.0 {
                    excluded.push(ExcludedTerm {
                        term,
                        score,
                        doc_count: presence.count,
                        source: if stopwords::is_builtin_stopword(key) {
                            "builtin".to_string()
                        } else {
                            "user".to_string()
                        },
                    });
                }
                continue;
            }
            // A single word's TF-IDF, measured before the rules below so the
            // scale is the same whichever words they turn away.
            let tfidf = (len == 1).then(|| self.avg_tfidf_weighted(key, note_weights));
            if let Some(t) = tfidf {
                *tfidf_scale = tfidf_scale.max(t);
            }
            // Dates, years and ID numbers aren't concepts.
            if key
                .split(BIGRAM_SEP)
                .any(|w| w.chars().all(|c| c.is_ascii_digit()))
            {
                continue;
            }
            // A word or phrase that nearly always occurs inside one longer
            // phrase is a fragment of it (part of a name, or of a longer
            // expression); the longer phrase is the candidate instead.
            let longest_extension = extensions.get(key.as_str()).copied().unwrap_or(0);
            if count > 0 && longest_extension as f64 >= config.nested_phrase_ratio * count as f64 {
                continue;
            }
            // How much of the term's use is close to the anchor: the weights
            // of the neighbourhood notes containing it over the number of
            // notes containing it anywhere.
            let focus = (presence.weight / df as f64).min(1.0);
            // A single word must be a topic near the anchor: used more than
            // once in some note, and not mostly elsewhere in the notebox.
            if len == 1
                && (focus < config.min_single_word_focus
                    || !self.repeated_in_some_note(key, note_weights))
            {
                continue;
            }
            let distinct = match (len, tfidf) {
                (_, Some(t)) => t,
                (2, None) => self.npmi(key),
                _ => self.trigram_cohesion(key),
            };
            candidates.push(RawCandidate {
                term,
                distinct,
                distinct_is_tfidf: len == 1,
                wprox: presence.share,
                focus,
                specificity: self.specificity(key),
                boost,
                source_notes: presence.notes,
                doc_count: presence.count,
                is_bigram: len > 1,
                latent_target: None,
            });
        }
    }

    /// How rare a term's words are in the notebox: their average IDF over the
    /// IDF of a word found in a single note, in [0, 1].
    fn specificity(&self, key: &str) -> f64 {
        let max_idf = (self.total_docs.max(2) as f64).ln();
        let words: Vec<&str> = key.split(BIGRAM_SEP).collect();
        let sum: f64 = words.iter().map(|w| self.idf(w)).sum();
        (sum / words.len() as f64 / max_idf).clamp(0.0, 1.0)
    }

    /// Whether `term` occurs at least twice in one of the neighbourhood's
    /// notes.
    fn repeated_in_some_note(&self, term: &str, note_weights: &HashMap<PathBuf, f64>) -> bool {
        note_weights.keys().any(|path| {
            self.doc_unigrams
                .get(path)
                .and_then(|m| m.get(term))
                .is_some_and(|&n| n >= 2)
        })
    }

    /// Phrase cohesion of a trigram: the weaker of its two adjacent-pair
    /// NPMIs — "w1 w2 w3" holds together only if both pairs do. In [0, 1].
    fn trigram_cohesion(&self, trigram_key: &str) -> f64 {
        let parts: Vec<&str> = trigram_key.split(BIGRAM_SEP).collect();
        if parts.len() != 3 {
            return 0.0;
        }
        let a = self.npmi(&format!("{}{}{}", parts[0], BIGRAM_SEP, parts[1]));
        let b = self.npmi(&format!("{}{}{}", parts[1], BIGRAM_SEP, parts[2]));
        a.min(b)
    }

    /// Average TF-IDF of a term over the neighbourhood notes containing it,
    /// using how often each note uses it.
    fn avg_tfidf_weighted(&self, term: &str, note_weights: &HashMap<PathBuf, f64>) -> f64 {
        let mut sum = 0.0;
        let mut count = 0usize;

        for path in note_weights.keys() {
            let Some(&n) = self
                .doc_unigrams
                .get(path.as_path())
                .and_then(|m| m.get(term))
            else {
                continue;
            };
            let doc_wc = self
                .doc_word_count
                .get(path.as_path())
                .copied()
                .unwrap_or(1)
                .max(1);
            sum += self.tfidf(term, n, doc_wc);
            count += 1;
        }

        if count == 0 {
            0.0
        } else {
            sum / count as f64
        }
    }
}

/// Corpus-size bands for emergent concepts. Below `SPARSE_CORPUS_DOCS` they are
/// off (latent links still run). Between the bands the frequency floors drop to
/// 2, and the UI marks results as tentative.
pub const SPARSE_CORPUS_DOCS: usize = 10;
pub const GROWING_CORPUS_DOCS: usize = 50;

/// The thresholds applied for a given corpus size, scaled with it.
struct EffectiveThresholds {
    emergent_enabled: bool,
    min_doc_freq: usize,
    bigram_min_freq: usize,
    trigram_min_freq: usize,
}

fn effective_thresholds(config: &MycelialConfig, total_docs: usize) -> EffectiveThresholds {
    if total_docs < SPARSE_CORPUS_DOCS {
        EffectiveThresholds {
            emergent_enabled: false,
            min_doc_freq: usize::MAX,
            bigram_min_freq: usize::MAX,
            trigram_min_freq: usize::MAX,
        }
    } else if total_docs < GROWING_CORPUS_DOCS {
        EffectiveThresholds {
            emergent_enabled: true,
            min_doc_freq: 2,
            bigram_min_freq: 2,
            trigram_min_freq: 2,
        }
    } else {
        EffectiveThresholds {
            emergent_enabled: true,
            min_doc_freq: config.min_doc_freq,
            bigram_min_freq: config.bigram_min_freq,
            trigram_min_freq: config.trigram_min_freq,
        }
    }
}

/// Where a term occurs in a neighbourhood, from
/// [`CorpusStats::weighted_presence`].
struct Presence {
    /// Weight of the notes containing it over the total weight, in [0, 1].
    share: f64,
    /// Total weight of the notes containing it.
    weight: f64,
    /// How many notes contain it.
    count: usize,
    /// Those notes, sorted, in `to_frontend_string` form.
    notes: Vec<String>,
}

/// A candidate from the first pass of `analyze_neighborhood`, with raw score
/// components.
struct RawCandidate {
    /// Display form (words joined with spaces, lowercased corpus form).
    term: String,
    /// Avg TF-IDF (unigrams) or NPMI / trigram cohesion (n-grams).
    distinct: f64,
    /// Whether `distinct` is a TF-IDF value needing max-normalization.
    distinct_is_tfidf: bool,
    /// Anchor-weighted neighborhood presence, already in [0, 1].
    wprox: f64,
    /// Share of the term's notes that are in the neighbourhood (emergent
    /// only; see `ScoreParts::focus`).
    focus: f64,
    /// How rare its words are (emergent only; see
    /// `ScoreParts::specificity`).
    specificity: f64,
    /// Length boost (1.0 / `bigram_boost` / `trigram_boost`).
    boost: f64,
    source_notes: Vec<String>,
    doc_count: usize,
    is_bigram: bool,
    /// `Some(path)` ⇒ latent candidate (page exists); `None` ⇒ emergent.
    latent_target: Option<String>,
}

/// A score as an integer for comparing. The same score added up in a
/// different order (hash-map order varies between runs) can differ in its last
/// bits, which would let a tie fall differently on each run; rounding to nine
/// decimal places makes such scores equal, so ties fall to the caller's
/// tiebreak. Rounding keeps comparisons consistent, as sorting requires.
pub(crate) fn score_key(score: f64) -> i64 {
    (score * 1e9).round() as i64
}

/// Greedy MMR selection: repeatedly take the candidate with the best `score ·
/// (1 − λ · max Jaccard overlap)` of its source notes with those already
/// selected, so one dense pair of notes (such as a passage copied into two
/// notes) can't fill every slot. The penalty is a share of the score, so it
/// works the same whatever the scores' scale. Pass items sorted (score
/// desc, term asc) for deterministic ties; output is in selection order.
pub(crate) fn mmr_select<T>(
    mut items: Vec<T>,
    k: usize,
    lambda: f64,
    score_of: impl Fn(&T) -> f64,
    sources_of: impl Fn(&T) -> &[String],
) -> Vec<T> {
    if lambda <= 0.0 {
        items.truncate(k);
        return items;
    }
    let mut selected: Vec<T> = Vec::new();
    while selected.len() < k && !items.is_empty() {
        let mut best_i = 0usize;
        let mut best_v = i64::MIN;
        for (i, item) in items.iter().enumerate() {
            let overlap = selected
                .iter()
                .map(|s| jaccard(sources_of(s), sources_of(item)))
                .fold(0.0_f64, f64::max);
            let v = score_key(score_of(item) * (1.0 - lambda * overlap));
            if v > best_v {
                best_v = v;
                best_i = i;
            }
        }
        selected.push(items.remove(best_i));
    }
    selected
}

/// Jaccard overlap of two string slices treated as sets.
fn jaccard(a: &[String], b: &[String]) -> f64 {
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    let sa: HashSet<&String> = a.iter().collect();
    let sb: HashSet<&String> = b.iter().collect();
    let inter = sb.iter().filter(|s| sa.contains(*s)).count();
    let union = sa.len() + sb.len() - inter;
    if union == 0 {
        0.0
    } else {
        inter as f64 / union as f64
    }
}

/// Drop emergent concepts an existing page already covers:
///   * **exact match**: the concept is a page's name. Shorter phrases are
///     caught earlier through `existing_pages`; this catches longer ones the
///     stitcher reassembled ("open access publishing policy").
///   * **subphrase**: a concept inside a longer page name that is in the
///     neighbourhood (e.g. "collection development" inside a linked
///     "Collection Development Team", or one word of a nearby page's name).
///     Only neighbourhood pages count, so a word isn't dropped for sitting in
///     some unrelated title.
///
/// Terms are lowercased on both sides, so matching ignores case.
fn suppress_existing_page_phrases(
    emergent: &mut Vec<EmergentConcept>,
    existing_pages: &HashMap<String, String>,
    neighborhood_pages: &HashSet<String>,
) {
    // Tokenize page names once. The path lets the subphrase gate ask whether
    // the encompassing page is in the neighborhood.
    let pages: Vec<(Vec<&str>, &str)> = existing_pages
        .iter()
        .map(|(name, path)| (name.split_whitespace().collect::<Vec<_>>(), path.as_str()))
        .collect();

    emergent.retain(|c| {
        let cw: Vec<&str> = c.term.split_whitespace().collect();
        if cw.is_empty() {
            return true;
        }
        for (pw, path) in &pages {
            if pw.len() < cw.len() {
                continue;
            }
            if pw.as_slice() == cw.as_slice() {
                return false; // exact existing page
            }
            if pw.len() > cw.len()
                && neighborhood_pages.contains(*path)
                && pw.windows(cw.len()).any(|w| w == cw.as_slice())
            {
                return false; // subphrase of a neighborhood page
            }
        }
        true
    });
}

/// Merge emergent concepts that are overlapping windows of one longer run:
/// "a b c" + "b c d" + "c d e" → "a b c d e".
///
/// Two n-grams of the same length chain when one's suffix is the other's
/// prefix and they share a source note. The result keeps the best score and
/// all source notes; `resolve_mention` in the command layer checks that the
/// run really occurs. Different lengths aren't merged: "machine learning" and
/// "machine learning models" are distinct concepts.
fn stitch_overlapping_shingles(emergent: &mut Vec<EmergentConcept>) {
    let n = emergent.len();
    if n < 2 {
        return;
    }

    let words: Vec<Vec<&str>> = emergent
        .iter()
        .map(|c| c.term.split(' ').filter(|w| !w.is_empty()).collect())
        .collect();

    let share_source = |a: usize, b: usize| -> bool {
        emergent[a]
            .source_notes
            .iter()
            .any(|s| emergent[b].source_notes.contains(s))
    };

    // successor[i] = the candidate that is the next shingle after i.
    let mut successor: Vec<Option<usize>> = vec![None; n];
    for i in 0..n {
        if words[i].len() < 2 {
            continue;
        }
        let wi = &words[i];
        let mut best: Option<usize> = None;
        for j in 0..n {
            if i == j || words[j].len() != wi.len() {
                continue;
            }
            // wi advanced by one word == wj.
            if wi[1..] == words[j][..words[j].len() - 1]
                && share_source(i, j)
                && best.is_none_or(|b| emergent[j].score > emergent[b].score)
            {
                best = Some(j);
            }
        }
        successor[i] = best;
    }
    let mut has_pred = vec![false; n];
    for &s in successor.iter().flatten() {
        has_pred[s] = true;
    }

    // Walk each chain from its head (a node nothing points to).
    let mut consumed = vec![false; n];
    let mut merged: Vec<EmergentConcept> = Vec::new();
    for head in 0..n {
        if has_pred[head] || consumed[head] || words[head].len() < 2 {
            continue;
        }
        let mut chain = vec![head];
        let mut cur = head;
        while let Some(next) = successor[cur] {
            if consumed[next] || chain.contains(&next) {
                break;
            }
            chain.push(next);
            cur = next;
        }
        if chain.len() < 2 {
            continue;
        }
        for &i in &chain {
            consumed[i] = true;
        }
        // Stitched term: head's words, then the last word of each later link.
        let mut stitched: Vec<&str> = words[chain[0]].clone();
        for &i in &chain[1..] {
            stitched.push(*words[i].last().unwrap());
        }
        let best = chain
            .iter()
            .copied()
            .max_by(|&a, &b| {
                emergent[a]
                    .score
                    .partial_cmp(&emergent[b].score)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .unwrap_or(chain[0]);
        let (score, parts) = (emergent[best].score, emergent[best].parts);
        let mut source_notes: Vec<String> = Vec::new();
        for &i in &chain {
            for s in &emergent[i].source_notes {
                if !source_notes.contains(s) {
                    source_notes.push(s.clone());
                }
            }
        }
        merged.push(EmergentConcept {
            term: stitched.join(" "),
            score,
            doc_count: source_notes.len(),
            source_notes,
            is_bigram: true,
            parts,
        });
    }

    if merged.is_empty() {
        return;
    }
    let mut rebuilt: Vec<EmergentConcept> = emergent
        .drain(..)
        .enumerate()
        .filter(|(i, _)| !consumed[*i])
        .map(|(_, c)| c)
        .collect();
    rebuilt.extend(merged);
    *emergent = rebuilt;
}

/// Merge emergent concepts with the same term, which stitching can produce
/// when a stitched run equals an existing longer phrase: keep the one with the
/// best score, with the source notes of both.
fn merge_duplicate_terms(emergent: &mut Vec<EmergentConcept>) {
    let mut by_term: HashMap<String, usize> = HashMap::new();
    let mut merged: Vec<EmergentConcept> = Vec::with_capacity(emergent.len());
    for concept in emergent.drain(..) {
        match by_term.get(&concept.term) {
            Some(&i) => {
                let kept = &mut merged[i];
                for s in &concept.source_notes {
                    if !kept.source_notes.contains(s) {
                        kept.source_notes.push(s.clone());
                    }
                }
                kept.source_notes.sort();
                kept.doc_count = kept.source_notes.len();
                if concept.score > kept.score {
                    kept.score = concept.score;
                    kept.parts = concept.parts;
                }
            }
            None => {
                by_term.insert(concept.term.clone(), merged.len());
                merged.push(concept);
            }
        }
    }
    *emergent = merged;
}

/// Normalize a set of scores in place so the largest becomes 1.0. The
/// candidates must be pre-sorted descending (the first score is the max).
fn normalize_scores<'a>(scores: impl Iterator<Item = &'a mut f64>) {
    let mut scores: Vec<&mut f64> = scores.collect();
    let max = scores.first().map(|s| **s).unwrap_or(0.0);
    if max > 0.0 {
        for s in &mut scores {
            **s /= max;
        }
    }
}

/// Whether a lowercased token counts as a word for the statistics: two or
/// more bytes and not a stopword.
fn is_counted_word(word: &str, stopwords: &HashSet<String>) -> bool {
    word.len() >= 2 && !stopwords.contains(word)
}

/// Extract bigram keys from a token stream.
/// Adjacent tokens on the same line, both passing the stopword filter.
pub fn extract_bigrams_from_tokens(
    tokens: &[TextToken],
    stopwords: &HashSet<String>,
) -> Vec<String> {
    let mut bigrams = Vec::new();
    let mut prev_word: Option<String> = None;
    let mut prev_line: usize = usize::MAX;

    for token in tokens {
        // Punctuation between this token and the last ends the phrase run —
        // a bigram must not span a comma, paren, sentence boundary, etc.
        if token.phrase_break_before {
            prev_word = None;
        }
        let word = token.word.to_lowercase();
        if !is_counted_word(&word, stopwords) {
            prev_word = None;
            continue;
        }

        if let Some(ref pw) = prev_word {
            if prev_line == token.line {
                let mut key = String::with_capacity(pw.len() + 1 + word.len());
                key.push_str(pw);
                key.push(BIGRAM_SEP);
                key.push_str(&word);
                bigrams.push(key);
            }
        }

        prev_line = token.line;
        prev_word = Some(word);
    }

    bigrams
}

/// Extract trigram keys from a token stream.
/// Three adjacent tokens on the same line, all passing the stopword filter.
pub fn extract_trigrams_from_tokens(
    tokens: &[TextToken],
    stopwords: &HashSet<String>,
) -> Vec<String> {
    let mut trigrams = Vec::new();
    // `w1`/`w2` are the two preceding non-stopword tokens; a stopword (or a
    // line break) clears the run.
    let mut w1: Option<String> = None;
    let mut w2: Option<String> = None;
    let mut line1: usize = usize::MAX;
    let mut line2: usize = usize::MAX;

    for token in tokens {
        // Punctuation ends the phrase run; the next token starts a new one.
        if token.phrase_break_before {
            w1 = None;
            w2 = None;
        }
        let word = token.word.to_lowercase();
        if !is_counted_word(&word, stopwords) {
            w1 = None;
            w2 = None;
            continue;
        }
        if let (Some(a), Some(b)) = (&w1, &w2) {
            if line1 == token.line && line2 == token.line {
                let mut key = String::with_capacity(a.len() + b.len() + word.len() + 2);
                key.push_str(a);
                key.push(BIGRAM_SEP);
                key.push_str(b);
                key.push(BIGRAM_SEP);
                key.push_str(&word);
                trigrams.push(key);
            }
        }
        w1 = w2.take();
        line1 = line2;
        w2 = Some(word);
        line2 = token.line;
    }

    trigrams
}

/// Marks the layout of a saved snapshot. Change it whenever `CorpusStats`'s
/// fields or what gets counted change, so older snapshots are rebuilt rather
/// than misread (the encoding doesn't describe itself). Starts with the bytes
/// "MYC", so it can't be mistaken for the document count that older
/// snapshots begin with.
const CORPUS_FORMAT: u64 = 0x4D59_4300_0000_0002;

/// Saved form of the stats. Like `PersistedSearchIndex`, loaded on open and
/// updated for files changed since `saved_at` rather than rebuilt.
#[derive(Debug, Serialize, Deserialize)]
pub struct PersistedCorpusStats {
    /// [`CORPUS_FORMAT`] when saved.
    pub format: u64,
    pub stats: CorpusStats,
    pub saved_at: i64,
}

impl PersistedCorpusStats {
    /// Save `stats` with a timestamp. Failures are logged and ignored; it is a
    /// cache.
    pub fn save_borrowed(stats: &CorpusStats, saved_at: i64, path: &Path) {
        #[derive(Serialize)]
        struct Ref<'a> {
            format: u64,
            stats: &'a CorpusStats,
            saved_at: i64,
        }
        let encoded = match bincode::serialize(&Ref {
            format: CORPUS_FORMAT,
            stats,
            saved_at,
        }) {
            Ok(data) => data,
            Err(err) => {
                log::warn!("corpus stats: serialization failed: {err}");
                return;
            }
        };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Err(err) = std::fs::write(path, encoded) {
            log::warn!("corpus stats: write failed at {}: {err}", path.display());
        }
    }

    /// Load a saved snapshot, or `None` if missing, unreadable or an old
    /// format. `stopwords` isn't saved, so call `reload_stopwords` afterwards.
    pub fn load_from_file(path: &Path) -> Option<Self> {
        let data = std::fs::read(path).ok()?;
        // Check the marker before decoding the rest, which an older layout
        // could otherwise fill with garbage.
        let format: u64 = bincode::deserialize(data.get(..8)?).ok()?;
        if format != CORPUS_FORMAT {
            return None;
        }
        bincode::deserialize(&data).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_token(word: &str, line: usize) -> TextToken {
        TextToken {
            kind: TokenKind::Prose,
            word: word.to_owned(),
            line,
            char_start: 0,
            char_end: word.len(),
            phrase_break_before: false,
        }
    }

    /// One single-line doc from a word list.
    fn doc(words: &[&str]) -> Vec<TextToken> {
        words.iter().map(|w| make_token(w, 0)).collect()
    }

    /// A neighborhood weight map giving every path the same weight.
    fn uniform_weights(paths: &[&str]) -> HashMap<PathBuf, f64> {
        paths.iter().map(|p| (PathBuf::from(p), 1.0)).collect()
    }

    #[test]
    fn npmi_is_bounded_and_ranks_collocations() {
        let mut stats = CorpusStats::new(None);
        // "social epistemology" recurs adjacent in three docs; "apple" and
        // "banana" are individually frequent but adjacent only once.
        for i in 0..3 {
            stats.add_doc(
                Path::new(&format!("colloc{i}.typ")),
                &doc(&["social", "epistemology", "notes"]),
            );
        }
        stats.add_doc(Path::new("loose0.typ"), &doc(&["apple", "banana"]));
        for i in 0..4 {
            stats.add_doc(
                Path::new(&format!("apple{i}.typ")),
                &doc(&["apple", "orchard"]),
            );
            stats.add_doc(
                Path::new(&format!("banana{i}.typ")),
                &doc(&["banana", "bread"]),
            );
        }

        let colloc = format!("social{BIGRAM_SEP}epistemology");
        let loose = format!("apple{BIGRAM_SEP}banana");
        for key in [&colloc, &loose] {
            let v = stats.npmi(key);
            assert!((0.0..=1.0).contains(&v), "npmi({key:?}) = {v} out of range");
        }
        assert!(stats.npmi(&colloc) > stats.npmi(&loose));
        assert_eq!(stats.npmi("no\u{1f}such"), 0.0);
    }

    /// The regression test for the repetition complaint: the same corpus
    /// analyzed under different anchor weights must rank differently.
    #[test]
    fn analysis_is_anchor_sensitive() {
        let mut stats = CorpusStats::new(None);
        let mut a_paths: Vec<String> = Vec::new();
        let mut b_paths: Vec<String> = Vec::new();
        for i in 0..8 {
            let pa = format!("a{i}.typ");
            stats.add_doc(
                Path::new(&pa),
                &doc(&[&format!("fillera{i}"), "soil", "microbiome"]),
            );
            a_paths.push(pa);
            let pb = format!("b{i}.typ");
            stats.add_doc(
                Path::new(&pb),
                &doc(&[&format!("fillerb{i}"), "urban", "zoning"]),
            );
            b_paths.push(pb);
        }
        for i in 0..4 {
            stats.add_doc(
                Path::new(&format!("n{i}.typ")),
                &doc(&[&format!("neutral{i}"), "misc"]),
            );
        }

        let weights_toward = |heavy: &[String], light: &[String]| -> HashMap<PathBuf, f64> {
            let mut m = HashMap::new();
            for p in heavy {
                m.insert(PathBuf::from(p), 1.0);
            }
            for p in light {
                m.insert(PathBuf::from(p), 0.1);
            }
            m
        };
        let pages = HashMap::new();
        let config = MycelialConfig::default();

        let rank = |analysis: &NeighborhoodAnalysis, term: &str| -> usize {
            analysis
                .emergent
                .iter()
                .position(|c| c.term == term)
                .unwrap_or_else(|| {
                    panic!(
                        "{term:?} missing from {:?}",
                        analysis
                            .emergent
                            .iter()
                            .map(|c| &c.term)
                            .collect::<Vec<_>>()
                    )
                })
        };

        let toward_a =
            stats.analyze_neighborhood(&weights_toward(&a_paths, &b_paths), &pages, &config);
        let toward_b =
            stats.analyze_neighborhood(&weights_toward(&b_paths, &a_paths), &pages, &config);

        assert!(rank(&toward_a, "soil microbiome") < rank(&toward_a, "urban zoning"));
        assert!(rank(&toward_b, "urban zoning") < rank(&toward_b, "soil microbiome"));
    }

    #[test]
    fn mmr_select_spreads_source_sets() {
        let c = |term: &str, score: f64, sources: &[&str]| EmergentConcept {
            term: term.into(),
            score,
            source_notes: sources.iter().map(|s| s.to_string()).collect(),
            doc_count: sources.len(),
            is_bigram: false,
            parts: ScoreParts::default(),
        };
        let items = vec![
            c("first", 1.0, &["a", "b"]),
            c("twin", 0.9, &["a", "b"]),
            c("other", 0.7, &["c", "d"]),
        ];
        let picked = mmr_select(
            items,
            2,
            0.5,
            |x: &EmergentConcept| x.score,
            |x: &EmergentConcept| x.source_notes.as_slice(),
        );
        let terms: Vec<&str> = picked.iter().map(|c| c.term.as_str()).collect();
        // "twin" duplicates "first"'s sources (score halved to 0.45), so the
        // diverse "other" wins the second slot despite the lower raw score.
        assert_eq!(terms, vec!["first", "other"]);
    }

    /// Latent links are name matching, not statistics: they must surface in
    /// a corpus far below every emergent-concept gate.
    #[test]
    fn latent_links_surface_in_tiny_corpus() {
        let mut stats = CorpusStats::new(None);
        stats.add_doc(Path::new("Kombucha.typ"), &doc(&["kombucha", "brewing"]));
        stats.add_doc(
            Path::new("journal.typ"),
            &doc(&["started", "kombucha", "again"]),
        );
        stats.add_doc(Path::new("misc.typ"), &doc(&["unrelated", "words"]));

        let mut pages = HashMap::new();
        pages.insert("kombucha".to_string(), "Kombucha.typ".to_string());
        let weights = uniform_weights(&["Kombucha.typ", "journal.typ", "misc.typ"]);
        let analysis = stats.analyze_neighborhood(&weights, &pages, &MycelialConfig::default());

        assert!(
            analysis.emergent.is_empty(),
            "3 docs is far below the emergent gate"
        );
        assert_eq!(analysis.latent.len(), 1);
        assert_eq!(analysis.latent[0].term, "kombucha");
        assert!(analysis.latent[0]
            .source_notes
            .iter()
            .any(|s| s.ends_with("journal.typ")));
    }

    #[test]
    fn threshold_schedule_relaxes_then_uses_defaults() {
        // 15 docs: the growing band relaxes min_doc_freq to 2, so a term in
        // exactly two docs surfaces (the default floor of 3 would drop it).
        // The term repeats within its notes, as a single word must.
        let mut stats = CorpusStats::new(None);
        let mut paths: Vec<String> = Vec::new();
        for i in 0..15 {
            let p = format!("n{i}.typ");
            let filler = format!("filler{i}");
            let words: Vec<&str> = if i < 2 {
                vec![filler.as_str(), "mycelium", ".", "mycelium"]
            } else {
                vec![filler.as_str(), "other"]
            };
            stats.add_doc(Path::new(&p), &doc(&words));
            paths.push(p);
        }
        let refs: Vec<&str> = paths.iter().map(|s| s.as_str()).collect();
        let analysis = stats.analyze_neighborhood(
            &uniform_weights(&refs),
            &HashMap::new(),
            &MycelialConfig::default(),
        );
        assert!(
            analysis.emergent.iter().any(|c| c.term == "mycelium"),
            "df=2 term should surface in the 10–49 doc band: {:?}",
            analysis
                .emergent
                .iter()
                .map(|c| &c.term)
                .collect::<Vec<_>>()
        );

        // 9 docs: below the sparse floor, emergent stays off entirely.
        let mut small = CorpusStats::new(None);
        let mut small_paths: Vec<String> = Vec::new();
        for i in 0..9 {
            let p = format!("s{i}.typ");
            small.add_doc(Path::new(&p), &doc(&["mycelium", "threads"]));
            small_paths.push(p);
        }
        let refs: Vec<&str> = small_paths.iter().map(|s| s.as_str()).collect();
        let analysis = small.analyze_neighborhood(
            &uniform_weights(&refs),
            &HashMap::new(),
            &MycelialConfig::default(),
        );
        assert!(analysis.emergent.is_empty());
    }

    #[test]
    fn test_tfidf_basic() {
        let mut stats = CorpusStats::new(None);
        let tokens1 = vec![
            make_token("philosophy", 0),
            make_token("epistemology", 0),
            make_token("philosophy", 1),
        ];
        let tokens2 = vec![make_token("biology", 0), make_token("evolution", 0)];
        let tokens3 = vec![make_token("philosophy", 0), make_token("metaphysics", 0)];

        stats.add_doc(Path::new("note1.typ"), &tokens1);
        stats.add_doc(Path::new("note2.typ"), &tokens2);
        stats.add_doc(Path::new("note3.typ"), &tokens3);

        // "philosophy" appears in 2/3 docs, "biology" in 1/3
        assert!(stats.doc_freq["philosophy"] == 2);
        assert!(stats.doc_freq["biology"] == 1);

        // TF-IDF for "biology" should be higher than "philosophy" (rarer)
        let tfidf_bio = stats.tfidf("biology", 1, 2);
        let tfidf_phil = stats.tfidf("philosophy", 2, 3);
        assert!(tfidf_bio > tfidf_phil);
    }

    #[test]
    fn test_pmi_basic() {
        let mut stats = CorpusStats::new(None);
        // Create a corpus where "epistemic humility" co-occurs frequently
        for i in 0..10 {
            let tokens = vec![
                make_token("epistemic", 0),
                make_token("humility", 0),
                make_token("random", 1),
                make_token("words", 1),
            ];
            stats.add_doc(Path::new(&format!("note{i}.typ")), &tokens);
        }
        // Add some docs with only one of the words
        let tokens_e = vec![make_token("epistemic", 0), make_token("knowledge", 0)];
        stats.add_doc(Path::new("note_e.typ"), &tokens_e);

        let key = format!("epistemic{BIGRAM_SEP}humility");
        let pmi = stats.pmi(&key);
        // PMI should be positive (co-occur more than chance)
        assert!(pmi > 0.0, "PMI was {pmi}, expected > 0");
    }

    #[test]
    fn test_incremental_update() {
        let mut stats = CorpusStats::new(None);
        let path = Path::new("test.typ");
        let tokens_v1 = vec![make_token("alpha", 0), make_token("beta", 0)];
        let tokens_v2 = vec![make_token("gamma", 0), make_token("delta", 0)];

        stats.add_doc(path, &tokens_v1);
        assert_eq!(stats.doc_freq.get("alpha"), Some(&1));
        assert_eq!(stats.total_docs, 1);

        stats.update_doc(path, &tokens_v2);
        assert_eq!(stats.doc_freq.get("alpha"), None);
        assert_eq!(stats.doc_freq.get("gamma"), Some(&1));
        assert_eq!(stats.total_docs, 1);
    }

    #[test]
    fn update_doc_on_new_docs_grows_total_docs() {
        // `update_doc` is remove-then-add; adding new documents through it (as a
        // bulk import does) must still grow `total_docs`.
        let mut stats = CorpusStats::new(None);
        for i in 0..50 {
            let tokens = vec![make_token("alpha", 0), make_token(&format!("term{i}"), 0)];
            stats.update_doc(Path::new(&format!("note{i}.typ")), &tokens);
        }
        assert_eq!(stats.total_docs, 50);
        assert_eq!(stats.total_docs, stats.indexed_paths().len());
    }

    #[test]
    fn resync_total_docs_repairs_a_desynced_counter() {
        // Repairs historical snapshots written with the over-decrement bug.
        let mut stats = CorpusStats::new(None);
        for i in 0..10 {
            stats.add_doc(Path::new(&format!("note{i}.typ")), &[make_token("x", 0)]);
        }
        stats.total_docs = 1; // simulate a desynced persisted counter
        stats.resync_total_docs();
        assert_eq!(stats.total_docs, 10);
    }

    fn concept(term: &str, score: f64, sources: &[&str]) -> EmergentConcept {
        EmergentConcept {
            term: term.to_owned(),
            score,
            source_notes: sources.iter().map(|s| s.to_string()).collect(),
            doc_count: sources.len(),
            is_bigram: true,
            parts: ScoreParts::default(),
        }
    }

    #[test]
    fn stitch_merges_consecutive_shingles() {
        let mut emergent = vec![
            concept("a b c", 0.5, &["n1.typ"]),
            concept("b c d", 0.8, &["n1.typ"]),
            concept("c d e", 0.6, &["n1.typ"]),
            concept("unrelated phrase", 0.4, &["n2.typ"]),
        ];
        stitch_overlapping_shingles(&mut emergent);
        // The three windows fuse into one run; the unrelated bigram stays.
        assert_eq!(emergent.len(), 2, "got: {:?}", emergent);
        let run = emergent
            .iter()
            .find(|c| c.term == "a b c d e")
            .expect("stitched run");
        assert!((run.score - 0.8).abs() < 1e-9, "keeps the best score");
        assert!(emergent.iter().any(|c| c.term == "unrelated phrase"));
    }

    #[test]
    fn stitch_requires_a_shared_source_note() {
        // Same word overlap, but the windows come from different notes —
        // a coincidental match, not one run. Leave them apart.
        let mut emergent = vec![
            concept("a b c", 0.5, &["n1.typ"]),
            concept("b c d", 0.8, &["n2.typ"]),
        ];
        stitch_overlapping_shingles(&mut emergent);
        assert_eq!(emergent.len(), 2);
    }

    #[test]
    fn suppress_existing_page_phrases_drops_exact_and_subphrase() {
        let mut emergent = vec![
            // Exact 4-word page name (only the stitcher could reassemble it):
            // suppressed regardless of whether its page is in the neighborhood.
            concept("open access publishing policy", 0.9, &["a.typ"]),
            // Multi-word subphrase of a page that IS in the neighborhood:
            // suppressed.
            concept("collection development", 0.8, &["a.typ"]),
            // Multi-word subphrase of a page NOT in the neighborhood: kept
            // (the shared words may be coincidental).
            concept("organic rules", 0.7, &["a.typ"]),
            // Single word inside a neighborhood page: suppressed too.
            concept("development", 0.6, &["a.typ"]),
            // Single word inside a page NOT in the neighborhood: kept.
            concept("organic", 0.55, &["a.typ"]),
            // Shares nothing with any page: kept.
            concept("distinct idea", 0.5, &["a.typ"]),
        ];
        let mut pages = HashMap::new();
        pages.insert(
            "open access publishing policy".to_string(),
            "P1".to_string(),
        );
        pages.insert("collection development team".to_string(), "P2".to_string());
        pages.insert("organic rules of enabling".to_string(), "P4".to_string());
        // Only the "collection development team" page is in the neighborhood.
        let neighborhood: HashSet<String> = ["P2".to_string()].into_iter().collect();

        suppress_existing_page_phrases(&mut emergent, &pages, &neighborhood);

        let terms: Vec<&str> = emergent.iter().map(|c| c.term.as_str()).collect();
        assert!(
            !terms.contains(&"open access publishing policy"),
            "exact page name"
        );
        assert!(
            !terms.contains(&"collection development"),
            "subphrase of a neighborhood page"
        );
        assert!(
            terms.contains(&"organic rules"),
            "subphrase of a non-neighborhood page is kept: {terms:?}"
        );
        assert!(
            !terms.contains(&"development"),
            "a word of a neighborhood page's name"
        );
        assert!(
            terms.contains(&"organic"),
            "a word of a non-neighborhood page's name is kept: {terms:?}"
        );
        assert!(terms.contains(&"distinct idea"));
    }

    #[test]
    fn latent_recognizes_page_name_longer_than_three_words() {
        // A 4-word page name, found through its trigrams; two notes mention it
        // without linking, so it is a latent link.
        let phrase = ["quantum", "error", "correcting", "codes"];
        let mut stats = CorpusStats::new(None);
        stats.add_doc(Path::new("a.typ"), &doc(&phrase));
        stats.add_doc(Path::new("b.typ"), &doc(&phrase));
        stats.add_doc(Path::new("misc.typ"), &doc(&["unrelated", "words"]));

        let mut pages = HashMap::new();
        pages.insert(phrase.join(" "), "codes.typ".to_string());
        let weights = uniform_weights(&["a.typ", "b.typ", "misc.typ"]);
        let analysis = stats.analyze_neighborhood(&weights, &pages, &MycelialConfig::default());

        let latent = analysis
            .latent
            .iter()
            .find(|l| l.term == phrase.join(" "))
            .expect("4-word page name should surface as a latent link");
        assert_eq!(latent.target_path, "codes.typ");
        assert!(latent.source_notes.iter().any(|s| s.ends_with("a.typ")));
    }

    #[test]
    fn test_delete_doc() {
        let mut stats = CorpusStats::new(None);
        let path = Path::new("test.typ");
        let tokens = vec![make_token("concept", 0), make_token("theory", 0)];

        stats.add_doc(path, &tokens);
        assert_eq!(stats.total_docs, 1);

        stats.delete_doc(path);
        assert_eq!(stats.total_docs, 0);
        assert_eq!(stats.doc_freq.get("concept"), None);
    }

    #[test]
    fn resaving_a_note_does_not_inflate_word_counts() {
        let path = Path::new("a.typ");
        let mut stats = CorpusStats::new(None);
        let tokens = doc(&["mycelium", "threads", "mycelium"]);
        for _ in 0..5 {
            stats.update_doc(path, &tokens);
        }
        assert_eq!(stats.unigram_count.get("mycelium"), Some(&2));
        assert_eq!(
            stats.unigram_count.values().sum::<usize>(),
            stats.total_unigrams
        );

        // An edit that drops one occurrence subtracts exactly that one.
        stats.update_doc(path, &doc(&["mycelium", "threads"]));
        assert_eq!(stats.unigram_count.get("mycelium"), Some(&1));
        assert_eq!(
            stats.unigram_count.values().sum::<usize>(),
            stats.total_unigrams
        );
    }

    #[test]
    fn snapshot_of_an_older_layout_is_rebuilt_not_misread() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("corpus.bin");
        let mut stats = CorpusStats::new(None);
        stats.add_doc(Path::new("a.typ"), &doc(&["mycelium"]));

        PersistedCorpusStats::save_borrowed(&stats, 7, &path);
        let loaded = PersistedCorpusStats::load_from_file(&path).expect("current layout");
        assert_eq!(loaded.saved_at, 7);
        assert_eq!(loaded.stats.total_docs, 1);

        // An older snapshot starts with the stats themselves, no marker.
        std::fs::write(&path, bincode::serialize(&(&stats, 7_i64)).unwrap()).unwrap();
        assert!(PersistedCorpusStats::load_from_file(&path).is_none());
    }

    /// Twelve notes; the first three are the neighbourhood.
    fn neighbourhood_corpus(near: &[&str]) -> (CorpusStats, HashMap<PathBuf, f64>) {
        let mut stats = CorpusStats::new(None);
        let mut weights = HashMap::new();
        for i in 0..12 {
            let p = format!("n{i}.typ");
            let filler = format!("filler{i}");
            let mut words = vec![filler.as_str()];
            if i < 3 {
                words.extend_from_slice(near);
                weights.insert(PathBuf::from(&p), 1.0);
            }
            stats.add_doc(Path::new(&p), &doc(&words));
        }
        (stats, weights)
    }

    #[test]
    fn fragments_of_longer_phrases_and_numbers_are_not_concepts() {
        // "otlet" only ever follows "athena", so it is part of a name; "2026"
        // is a year; "mycelium" recurs on its own.
        let (stats, weights) = neighbourhood_corpus(&[
            "athena", "otlet", ".", "mycelium", "spreads", ".", "athena", "otlet", ".", "mycelium",
            "2026", ".", "2026",
        ]);
        let config = MycelialConfig {
            min_relative_score: 0.0,
            ..MycelialConfig::default()
        };
        let analysis = stats.analyze_neighborhood(&weights, &HashMap::new(), &config);
        let terms: Vec<&str> = analysis.emergent.iter().map(|c| c.term.as_str()).collect();
        assert!(terms.contains(&"mycelium"), "{terms:?}");
        assert!(terms.contains(&"athena otlet"), "{terms:?}");
        assert!(!terms.contains(&"otlet"), "fragment of a name: {terms:?}");
        assert!(!terms.contains(&"athena"), "fragment of a name: {terms:?}");
        assert!(
            !terms.iter().any(|t| t.contains("2026")),
            "number: {terms:?}"
        );
    }

    #[test]
    fn single_words_used_all_over_the_notebox_are_not_suggested() {
        // Forty notes. "change" is in 23 of them, "mycelium" only in the two
        // neighbourhood notes; both repeat within those notes.
        let mut stats = CorpusStats::new(None);
        let mut weights = HashMap::new();
        for i in 0..40 {
            let p = format!("n{i}.typ");
            let filler = format!("filler{i}");
            let mut words = vec![filler.as_str()];
            if i < 23 {
                words.extend_from_slice(&["change", ".", "change"]);
            }
            if i < 2 {
                words.extend_from_slice(&[".", "mycelium", ".", "mycelium"]);
                weights.insert(PathBuf::from(&p), 1.0);
            }
            stats.add_doc(Path::new(&p), &doc(&words));
        }
        let config = MycelialConfig {
            min_relative_score: 0.0,
            ..MycelialConfig::default()
        };
        let analysis = stats.analyze_neighborhood(&weights, &HashMap::new(), &config);
        let terms: Vec<&str> = analysis.emergent.iter().map(|c| c.term.as_str()).collect();
        assert!(terms.contains(&"mycelium"), "{terms:?}");
        assert!(!terms.contains(&"change"), "used all over: {terms:?}");
    }

    #[test]
    fn duplicate_terms_merge() {
        let mut emergent = vec![
            concept("print versions existed", 0.6, &["a.typ"]),
            concept("print versions existed", 0.9, &["b.typ"]),
        ];
        merge_duplicate_terms(&mut emergent);
        assert_eq!(emergent.len(), 1);
        assert_eq!(emergent[0].score, 0.9);
        assert_eq!(emergent[0].source_notes, vec!["a.typ", "b.typ"]);
    }
}

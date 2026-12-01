//! Configuration for the mycelial corpus analysis engine.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct MycelialConfig {
    /// Minimum number of documents a term must appear in to be considered.
    pub min_doc_freq: usize,
    /// Maximum ratio of documents containing a term (skip if too common).
    pub max_doc_freq_ratio: f64,
    /// Minimum corpus-wide frequency for bigrams.
    pub bigram_min_freq: usize,
    /// Whether to include single-word emergent concepts.
    pub include_unigrams: bool,
    /// Whether to include two-word (bigram) emergent concepts.
    pub include_bigrams: bool,
    /// Whether to include three-word (trigram) emergent concepts.
    pub include_trigrams: bool,
    /// Minimum number of documents a trigram must appear in to be considered.
    pub trigram_min_freq: usize,
    /// Score multiplier for trigrams — three-word phrases that recur are the
    /// strongest "unnamed concept" signal, so they rank above bigrams.
    pub trigram_boost: f64,
    /// Number of top suggestions to return.
    pub top_k: usize,
    /// No longer used: replaced by the corpus-size thresholds in
    /// `effective_thresholds()`. Kept so saved settings still load.
    pub min_corpus_size: usize,
    /// Weight for PMI score in composite ranking (bigrams).
    pub pmi_weight: f64,
    /// Weight for TF-IDF score in composite ranking (unigrams).
    pub tfidf_weight: f64,
    /// Weight for graph proximity (neighborhood presence ratio).
    pub proximity_weight: f64,
    /// Weight for focus: how much of a term's use is in notes close to the
    /// anchor (see `ScoreParts::focus`). Favours terms used mostly around the
    /// anchor over words used all over the notebox. Emergent concepts only.
    pub focus_weight: f64,
    /// Weight for specificity: how rare a term's words are in the notebox
    /// (see `ScoreParts::specificity`). Emergent concepts only.
    pub specificity_weight: f64,
    /// Lowest focus a single word may have to be suggested: a lone word must
    /// be used mostly near the anchor, where a phrase need not.
    pub min_single_word_focus: f64,
    /// A word or phrase is dropped as a fragment when one phrase a word
    /// longer accounts for at least this share of its occurrences (a first
    /// name of a full name, two words of a longer expression).
    pub nested_phrase_ratio: f64,
    /// Emergent concepts scoring below this share of the best one are left
    /// out, so a neighbourhood with a few strong suggestions doesn't pad the
    /// rest with weak ones.
    pub min_relative_score: f64,
    /// How many similar notes to add to the neighbourhood beyond linked ones,
    /// so a sparsely linked note can still show concepts from its context.
    pub semantic_neighbors: usize,
    /// Minimum number of neighborhood notes an emergent concept must appear
    /// in. A term in a single note is just a word, not an emergent concept.
    pub min_neighborhood_presence: usize,
    /// Score multiplier for bigrams — multi-word phrases are the "unnamed
    /// concepts" the view is really after, so they rank above bare words.
    pub bigram_boost: f64,
    /// MMR diversity penalty λ: when filling the `top_k` suggestion slots,
    /// a candidate's score is multiplied by `1 − λ · max Jaccard overlap`
    /// between its source-note set and each already-selected candidate's. 0
    /// disables diversity selection (pure score order).
    pub diversity_lambda: f64,
    /// Minimum cosine similarity to the anchor for a note to surface as a
    /// "kindred" node (semantically similar but with no link path).
    pub kindred_min_similarity: f64,
    /// Maximum kindred nodes shown per analysis — a hard cap so the graph
    /// stays readable.
    pub kindred_max: usize,
    /// Minimum backlink count for an under-developed-hub candidate.
    pub hub_min_backlinks: usize,
    /// Maximum indexed word count for an under-developed-hub candidate — a
    /// note referenced this often but this thin is the gap signal.
    pub hub_max_words: usize,
    /// Minimum prose tokens in a sentence for it to count as an open question
    /// (filters rhetorical fragments).
    pub question_min_words: usize,
    /// Maximum open questions collected per note.
    pub question_max_per_note: usize,
    /// Maximum open questions returned per analysis.
    pub question_max_total: usize,
}

impl Default for MycelialConfig {
    fn default() -> Self {
        Self {
            min_doc_freq: 3,
            max_doc_freq_ratio: 0.6,
            bigram_min_freq: 3,
            include_unigrams: true,
            include_bigrams: true,
            include_trigrams: true,
            trigram_min_freq: 2,
            trigram_boost: 2.0,
            top_k: 12,
            min_corpus_size: 20,
            pmi_weight: 0.4,
            tfidf_weight: 0.3,
            proximity_weight: 0.3,
            focus_weight: 0.3,
            specificity_weight: 0.3,
            min_single_word_focus: 0.1,
            nested_phrase_ratio: 0.7,
            min_relative_score: 0.5,
            semantic_neighbors: 12,
            min_neighborhood_presence: 2,
            bigram_boost: 1.6,
            diversity_lambda: 0.7,
            kindred_min_similarity: 0.15,
            kindred_max: 3,
            hub_min_backlinks: 3,
            hub_max_words: 200,
            question_min_words: 4,
            question_max_per_note: 3,
            question_max_total: 12,
        }
    }
}

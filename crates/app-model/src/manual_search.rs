//! Help ▸ Ask the manual: an offline search of the two user manuals that
//! answers everyday questions with the passages that explain them.
//!
//! # Method
//!
//! Both books (the Quick Guide and the Reference Manual) are embedded at
//! build time from their Markdown sources (`build.rs`). On first use each page
//! is split at its headings (levels 1–3) into *passages*, one per section,
//! and indexed. Text is cut into words at every character that is not a
//! letter or digit, lower-cased, stripped of English stop words
//! ([`stat_text::stop_words`]) and reduced to Porter stems
//! ([`stat_text::porter::porter_stem`]); adjacent stems also form two-word
//! *phrase terms*, so words that appear together score higher. A section's
//! heading counts [`HEADING_WEIGHT`] times as much as its body, and its
//! page's title [`PAGE_WEIGHT`] times.
//!
//! Passages are ranked by Okapi BM25 (Robertson & Zaragoza 2009, "The
//! Probabilistic Relevance Framework: BM25 and Beyond", *Foundations and
//! Trends in Information Retrieval* 3(4), eq. 3.15):
//!
//! ```text
//! score(D, Q) = Σ_{t ∈ Q} w_t · idf(t) · tf(t, D) · (k₁ + 1) / (tf(t, D) + k₁ · (1 − b + b · |D| / avgdl))
//! idf(t)      = ln(1 + (N − n(t) + 0.5) / (n(t) + 0.5))
//! ```
//!
//! with `k₁ = 1.2`, `b = 0.75`, `N` passages, `n(t)` of them containing
//! `t`, `tf` the (heading-weighted) count of `t` in the passage and `|D|` its
//! weighted length. `w_t` is the query term's weight: 1 for the words typed,
//! less for terms the query is widened with:
//!
//! * **Everyday words.** A fixed table ([`SYNONYMS`]) maps everyday words
//!   and phrases to the manuals' terms ("average" → mean, "bell curve" →
//!   normal distribution, "line of best fit" → linear regression), matched
//!   on stems so plurals and verb forms match too.
//! * **Typing in progress.** A last word not followed by a space also
//!   matches the indexed words it begins ("regre" → regression).
//! * **Spelling.** A word the manuals never use is replaced by the most
//!   frequent indexed word within one edit (two for words of eight letters
//!   or more), and the correction is reported.
//!
//! No language model is involved: results are the manuals' own text.
//!
//! # Failure modes
//!
//! None at run time: a query with no indexed words returns no hits.

use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::sync::OnceLock;

use stat_text::porter::porter_stem;
use stat_text::stop_words::is_stop_word;

mod embedded {
    include!(concat!(env!("OUT_DIR"), "/manual_sources.rs"));
}

/// How much more a word in a section's heading counts than one in its text.
pub const HEADING_WEIGHT: f64 = 3.0;
/// How much a word in the page title counts in each of the page's sections.
pub const PAGE_WEIGHT: f64 = 1.5;
/// BM25 term-frequency saturation.
pub const K1: f64 = 1.2;
/// BM25 length normalization.
pub const B: f64 = 0.75;
/// Weight of a term reached through the everyday-word table.
const SYNONYM_WEIGHT: f64 = 0.6;
/// Weight of a word completed from what has been typed so far.
const PREFIX_WEIGHT: f64 = 0.7;
/// Weight of a spelling correction.
const SPELLING_WEIGHT: f64 = 0.9;
/// Weight of a two-word phrase term formed from adjacent query words.
const PHRASE_WEIGHT: f64 = 1.0;

/// Which manual a passage comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Book {
    /// The Quick Guide (`docs/guide`): every menu item in plain language.
    QuickGuide,
    /// The Reference Manual (`docs/manual`): every option in detail.
    Reference,
    /// The iPhone app's Quick Guide (`docs/iphone-guide`).
    PhoneGuide,
    /// The iPhone app's Reference Manual (`docs/iphone-manual`).
    PhoneReference,
}

impl Book {
    /// The book's title, as on its cover.
    #[must_use]
    pub fn title(self) -> &'static str {
        match self {
            Self::QuickGuide | Self::PhoneGuide => "Quick Guide",
            Self::Reference | Self::PhoneReference => "Reference Manual",
        }
    }
}

/// A menu item a passage names, to be matched to the app's menus
/// ([`resolve_menu`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MenuMention {
    /// A path written with arrows, "Model ▸ Linear model… fits …": the text
    /// before the first arrow (ending in the top menu's name), the parts
    /// between arrows (submenus), and the text after the last arrow
    /// (beginning with the item's name).
    Arrow {
        /// Text before the first arrow.
        lead: String,
        /// The parts between arrows.
        inner: Vec<String>,
        /// Text after the last arrow.
        trail: String,
    },
    /// An item named in bold on a Quick Guide menu page: the page's menu
    /// and the item's text.
    GuideItem {
        /// The page's menu ("Model").
        menu: String,
        /// The item's text ("Linear model…").
        item: String,
    },
}

/// One section of a manual page.
#[derive(Clone, Debug)]
pub struct Passage {
    /// The book it belongs to.
    pub book: Book,
    /// The page's source file, from the repository root
    /// (`docs/manual/src/analyses/linear-models.md`).
    pub path: String,
    /// The page's title (its first heading).
    pub page: String,
    /// The section's heading; the page title for the text before the first
    /// section heading.
    pub heading: String,
    /// The heading's anchor as mdBook writes it (empty for a page's first
    /// passage).
    pub anchor: String,
    /// The heading's level, 1–3.
    pub level: u8,
    /// The section's Markdown, without its heading line.
    pub markdown: String,
    /// The section's text without Markdown, one paragraph per line.
    pub text: String,
    /// Menu items the section names.
    pub menus: Vec<MenuMention>,
}

/// Part of a passage's text to show in a list of results, with the matched
/// words marked.
#[derive(Clone, Debug, PartialEq)]
pub struct Snippet {
    /// The text: one or two sentences, cut to about 300 characters.
    pub text: String,
    /// Byte ranges of `text` holding matched words.
    pub highlights: Vec<Range<usize>>,
}

/// A passage found for a query.
#[derive(Clone, Debug)]
pub struct Hit {
    /// Index into [`ManualIndex::passages`].
    pub passage: usize,
    /// Its BM25 score.
    pub score: f64,
    /// The sentence or two that best match.
    pub snippet: Snippet,
}

/// The results of a query.
#[derive(Clone, Debug, Default)]
pub struct SearchResults {
    /// The passages found, best first.
    pub hits: Vec<Hit>,
    /// Spelling corrections made, as (typed, used) pairs.
    pub corrections: Vec<(String, String)>,
    /// Manual terms the everyday-word table added, for "Also searched for".
    pub also: Vec<String>,
    /// Every stem searched for, with its weight (single words only), for
    /// marking matches in a passage ([`highlight`]).
    pub stems: Vec<(String, f64)>,
}

/// What a query searches for ([`ManualIndex::query_terms`]).
#[derive(Clone, Debug, Default)]
pub struct QueryTerms {
    /// Terms (stems, or two stems with a space between) and their weights.
    pub terms: Vec<(String, f64)>,
    /// Spelling corrections made, as (typed, used) pairs.
    pub corrections: Vec<(String, String)>,
    /// Manual terms the everyday-word table added.
    pub also: Vec<String>,
}

/// The two manuals, split into passages and indexed.
#[derive(Debug)]
pub struct ManualIndex {
    /// Every passage, in reading order (Quick Guide first).
    pub passages: Vec<Passage>,
    /// Term → (passage, weighted count).
    postings: HashMap<String, Vec<(u32, f32)>>,
    /// Weighted length of each passage.
    lengths: Vec<f64>,
    /// Mean of `lengths`.
    mean_length: f64,
    /// The most frequent spelling of each single-word stem.
    surface: HashMap<String, String>,
}

/// The manuals built into the app, indexed on first use.
#[must_use]
pub fn manual_index() -> &'static ManualIndex {
    static INDEX: OnceLock<ManualIndex> = OnceLock::new();
    INDEX.get_or_init(|| ManualIndex::from_sources(embedded::SOURCES))
}

/// The iPhone app's two books (`docs/iphone-guide`, `docs/iphone-manual`),
/// indexed on first use, for the iPhone's Manual tab.
#[must_use]
pub fn phone_manual_index() -> &'static ManualIndex {
    static INDEX: OnceLock<ManualIndex> = OnceLock::new();
    INDEX.get_or_init(|| ManualIndex::from_book_sources(embedded::SOURCES, PHONE_BOOKS))
}

/// The desktop books and their source folders.
const DESKTOP_BOOKS: &[(Book, &str)] = &[(Book::QuickGuide, "docs/guide/src"), (Book::Reference, "docs/manual/src")];

/// The iPhone books and their source folders.
const PHONE_BOOKS: &[(Book, &str)] =
    &[(Book::PhoneGuide, "docs/iphone-guide/src"), (Book::PhoneReference, "docs/iphone-manual/src")];

impl ManualIndex {
    /// Split and index the manuals from their Markdown files, given as
    /// (path from the repository root, contents). Each book's pages are
    /// those its `SUMMARY.md` lists, in that order; the Reference Manual's
    /// "maintaining" pages (for developers) and its page about this search
    /// are left out. `{{#include}}`
    /// lines are replaced by the files they name.
    #[must_use]
    pub fn from_sources(sources: &[(&str, &str)]) -> Self {
        Self::from_book_sources(sources, DESKTOP_BOOKS)
    }

    /// As [`ManualIndex::from_sources`], for the given books and their
    /// source folders.
    #[must_use]
    pub fn from_book_sources(sources: &[(&str, &str)], books: &[(Book, &str)]) -> Self {
        let files: HashMap<&str, &str> = sources.iter().copied().collect();
        let mut passages = Vec::new();
        for &(book, dir) in books {
            let Some(summary) = files.get(format!("{dir}/SUMMARY.md").as_str()) else { continue };
            for page in summary_pages(summary) {
                // The developers' pages, and the page about this search (whose
                // examples of everyday words would match every such question).
                if book == Book::Reference
                    && (page.starts_with("maintaining/") || page == "getting-started/ask-the-manual.md")
                {
                    continue;
                }
                let path = normalize_path(&format!("{dir}/{page}"));
                let Some(contents) = files.get(path.as_str()) else { continue };
                let contents = resolve_includes(contents, &path, &files);
                split_page(book, &path, &contents, &mut passages);
            }
        }
        Self::from_passages(passages)
    }

    /// Index passages already split.
    #[must_use]
    pub fn from_passages(passages: Vec<Passage>) -> Self {
        let mut stems = StemCache::default();
        let mut postings: HashMap<String, Vec<(u32, f32)>> = HashMap::new();
        let mut lengths = Vec::with_capacity(passages.len());
        let mut spellings: HashMap<String, HashMap<String, u32>> = HashMap::new();
        for (i, passage) in passages.iter().enumerate() {
            let mut counts: HashMap<String, f64> = HashMap::new();
            let mut length = 0.0;
            // The page title counts once more for a page's sections (its first
            // passage has it as its heading already).
            let page = if passage.anchor.is_empty() { "" } else { passage.page.as_str() };
            let fields =
                [(passage.heading.as_str(), HEADING_WEIGHT), (page, PAGE_WEIGHT), (passage.text.as_str(), 1.0)];
            for (text, weight) in fields {
                let mut previous: Option<String> = None;
                for (word, _) in words(text) {
                    if is_stop_word(&word) {
                        previous = None;
                        continue;
                    }
                    let stem = stems.stem(&word);
                    *spellings.entry(stem.clone()).or_default().entry(word).or_default() += 1;
                    *counts.entry(stem.clone()).or_default() += weight;
                    length += weight;
                    if let Some(p) = previous.take() {
                        *counts.entry(format!("{p} {stem}")).or_default() += weight;
                    }
                    previous = Some(stem);
                }
            }
            let index = u32::try_from(i).unwrap_or(u32::MAX);
            for (term, count) in counts {
                #[allow(clippy::cast_possible_truncation)]
                postings.entry(term).or_default().push((index, count as f32));
            }
            lengths.push(length);
        }
        let mean_length =
            if lengths.is_empty() { 1.0 } else { (lengths.iter().sum::<f64>() / lengths.len() as f64).max(1.0) };
        let surface = spellings
            .into_iter()
            .filter_map(|(stem, forms)| {
                let best = forms.into_iter().max_by(|a, b| a.1.cmp(&b.1).then_with(|| b.0.cmp(&a.0)))?;
                Some((stem, best.0))
            })
            .collect();
        Self { passages, postings, lengths, mean_length, surface }
    }

    /// Number of passages containing `term` (a stem, or two stems with a
    /// space between).
    #[must_use]
    pub fn document_frequency(&self, term: &str) -> usize {
        self.postings.get(term).map_or(0, Vec::len)
    }

    /// BM25 inverse document frequency of `term` (see the module notes).
    #[must_use]
    pub fn idf(&self, term: &str) -> f64 {
        let n = self.passages.len() as f64;
        let df = self.document_frequency(term) as f64;
        (1.0 + (n - df + 0.5) / (df + 0.5)).ln()
    }

    /// BM25 score of passage `passage` for weighted query terms.
    #[must_use]
    pub fn score(&self, passage: usize, terms: &[(String, f64)]) -> f64 {
        terms
            .iter()
            .map(|(term, weight)| {
                let tf = self
                    .postings
                    .get(term)
                    .and_then(|p| p.iter().find(|(i, _)| *i as usize == passage))
                    .map_or(0.0, |(_, c)| f64::from(*c));
                weight * self.term_score(term, passage, tf)
            })
            .sum()
    }

    fn term_score(&self, term: &str, passage: usize, tf: f64) -> f64 {
        if tf <= 0.0 {
            return 0.0;
        }
        let norm = K1 * (1.0 - B + B * self.lengths[passage] / self.mean_length);
        self.idf(term) * tf * (K1 + 1.0) / (tf + norm)
    }

    /// The weighted terms a query searches for, with the corrections made
    /// and the everyday-word terms added (see the module notes).
    #[must_use]
    pub fn query_terms(&self, query: &str) -> QueryTerms {
        let mut stems = StemCache::default();
        let typed: Vec<String> = words(query).into_iter().map(|(w, _)| w).collect();
        let still_typing = !query.ends_with(char::is_whitespace);
        let content: Vec<&String> = typed.iter().filter(|w| !is_query_filler(w)).collect();
        // A query of filler words only ("how do I") still searches for them.
        let content: Vec<&String> = if content.is_empty() { typed.iter().collect() } else { content };
        let mut terms: Vec<(String, f64)> = Vec::new();
        let add = |terms: &mut Vec<(String, f64)>, term: String, weight: f64| match terms
            .iter_mut()
            .find(|(t, _)| *t == term)
        {
            Some(entry) => entry.1 = entry.1.max(weight),
            None => terms.push((term, weight)),
        };
        let mut corrections = Vec::new();
        let mut used: Vec<Option<String>> = Vec::new();
        for (k, word) in content.iter().enumerate() {
            let stem = stems.stem(word);
            if self.postings.contains_key(&stem) {
                add(&mut terms, stem.clone(), 1.0);
                used.push(Some(stem));
                continue;
            }
            let last = k + 1 == content.len() && still_typing && typed.last() == Some(*word);
            if last {
                let completions = self.completions(word, 3);
                if !completions.is_empty() {
                    for c in completions {
                        add(&mut terms, c, PREFIX_WEIGHT);
                    }
                    used.push(None);
                    continue;
                }
            }
            match self.correction(&stem) {
                Some(fixed) => {
                    let spelled = self.surface.get(&fixed).cloned().unwrap_or_else(|| fixed.clone());
                    corrections.push(((*word).clone(), spelled));
                    add(&mut terms, fixed.clone(), SPELLING_WEIGHT);
                    used.push(Some(fixed));
                }
                None => used.push(None),
            }
        }
        for pair in used.windows(2) {
            if let [Some(a), Some(b)] = pair {
                let phrase = format!("{a} {b}");
                if self.postings.contains_key(&phrase) {
                    add(&mut terms, phrase, PHRASE_WEIGHT);
                }
            }
        }
        // Everyday words and phrases, matched on stems.
        let mut also = Vec::new();
        let typed_stems: Vec<String> = typed
            .iter()
            .map(|w| match corrections.iter().find(|(typed, _)| typed == w) {
                Some((_, spelled)) => stems.stem(spelled),
                None => stems.stem(w),
            })
            .collect();
        for &(key, targets) in SYNONYMS {
            let key_stems: Vec<String> = words(key).into_iter().map(|(w, _)| stems.stem(&w)).collect();
            if key_stems.is_empty() || !contains_run(&typed_stems, &key_stems) {
                continue;
            }
            for target in targets.split(';').map(str::trim).filter(|t| !t.is_empty()) {
                let target_stems: Vec<String> =
                    words(target).into_iter().filter(|(w, _)| !is_stop_word(w)).map(|(w, _)| stems.stem(&w)).collect();
                if target_stems.iter().any(|s| self.postings.contains_key(s)) && !also.iter().any(|a| a == target) {
                    also.push(target.to_owned());
                }
                for s in &target_stems {
                    add(&mut terms, s.clone(), SYNONYM_WEIGHT);
                }
                for pair in target_stems.windows(2) {
                    add(&mut terms, format!("{} {}", pair[0], pair[1]), SYNONYM_WEIGHT);
                }
            }
        }
        terms.retain(|(t, _)| self.postings.contains_key(t));
        QueryTerms { terms, corrections, also }
    }

    /// Indexed single-word stems that begin with `prefix`, most frequent
    /// first (prefixes of three letters or more).
    fn completions(&self, prefix: &str, limit: usize) -> Vec<String> {
        if prefix.chars().count() < 3 {
            return Vec::new();
        }
        let mut found: Vec<(&String, usize)> = self
            .postings
            .iter()
            .filter(|(t, _)| !t.contains(' ') && t.starts_with(prefix) && t.as_str() != prefix)
            .map(|(t, p)| (t, p.len()))
            .collect();
        // Words beginning with the full typed text, or whose stem is shorter
        // than it ("probabilit" → probabl): both through the surface forms.
        for (stem, spelled) in &self.surface {
            if spelled.starts_with(prefix) && !found.iter().any(|(t, _)| *t == stem) {
                found.push((stem, self.document_frequency(stem)));
            }
        }
        found.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
        found.into_iter().take(limit).map(|(t, _)| t.clone()).collect()
    }

    /// The most frequent indexed stem within one edit of `stem` (two for
    /// eight letters or more); none for words under four letters.
    fn correction(&self, stem: &str) -> Option<String> {
        let n = stem.chars().count();
        if n < 4 || !stem.chars().all(char::is_alphabetic) {
            return None;
        }
        let limit = if n >= 8 { 2 } else { 1 };
        self.postings
            .iter()
            .filter(|(t, _)| !t.contains(' ') && t.chars().count().abs_diff(n) <= limit)
            .filter_map(|(t, p)| {
                let d = edit_distance(stem, t);
                (d <= limit).then_some((d, p.len(), t))
            })
            .min_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)).then_with(|| a.2.cmp(b.2)))
            .map(|(_, _, t)| t.clone())
    }

    /// The `limit` passages that best answer `query`, best first.
    #[must_use]
    pub fn search(&self, query: &str, limit: usize) -> SearchResults {
        let QueryTerms { terms, corrections, also } = self.query_terms(query);
        let mut scores: HashMap<u32, f64> = HashMap::new();
        for (term, weight) in &terms {
            let Some(postings) = self.postings.get(term) else { continue };
            for &(passage, count) in postings {
                *scores.entry(passage).or_default() +=
                    weight * self.term_score(term, passage as usize, f64::from(count));
            }
        }
        let mut ranked: Vec<(u32, f64)> = scores.into_iter().filter(|(_, s)| *s > 0.0).collect();
        ranked.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        let stems: Vec<(String, f64)> =
            terms.iter().filter(|(t, _)| !t.contains(' ')).map(|(t, w)| (t.clone(), w * self.idf(t))).collect();
        let hits = ranked
            .into_iter()
            .take(limit)
            .map(|(passage, score)| {
                let passage = passage as usize;
                Hit { passage, score, snippet: snippet(&self.passages[passage].text, &stems) }
            })
            .collect();
        SearchResults { hits, corrections, also, stems }
    }

    /// The passage a link in passage `from` leads to: a relative path to a
    /// page, with or without `#anchor`. A link to a page without an anchor
    /// (or with one no heading has) leads to its first passage.
    #[must_use]
    pub fn follow_link(&self, from: usize, href: &str) -> Option<usize> {
        if href.contains("://") || href.starts_with("mailto:") {
            return None;
        }
        let (file, anchor) = href.split_once('#').unwrap_or((href, ""));
        let base = &self.passages.get(from)?.path;
        let path = if file.is_empty() {
            base.clone()
        } else {
            let dir = base.rsplit_once('/').map_or("", |(d, _)| d);
            normalize_path(&format!("{dir}/{file}"))
        };
        let on_page = || self.passages.iter().enumerate().filter(|(_, p)| p.path == path);
        on_page().find(|(_, p)| !anchor.is_empty() && p.anchor == anchor).or_else(|| on_page().next()).map(|(i, _)| i)
    }
}

/// Byte ranges of `text` holding words whose stems are among `stems`.
#[must_use]
pub fn highlight(text: &str, stems: &[(String, f64)]) -> Vec<Range<usize>> {
    let mut cache = StemCache::default();
    words(text).into_iter().filter(|(w, _)| stems.iter().any(|(s, _)| *s == cache.stem(w))).map(|(_, r)| r).collect()
}

/// The sentence (and the next, when short) of `text` whose matched stems
/// carry the most weight, cut to about 300 characters.
fn snippet(text: &str, stems: &[(String, f64)]) -> Snippet {
    let mut cache = StemCache::default();
    let sentences = sentences(text);
    let weight_of = |range: &Range<usize>, cache: &mut StemCache| -> f64 {
        let mut seen = HashSet::new();
        words(&text[range.clone()])
            .into_iter()
            .filter_map(|(w, _)| {
                let s = cache.stem(&w);
                stems.iter().find(|(t, _)| *t == s).filter(|_| seen.insert(s.clone())).map(|(_, w)| *w)
            })
            .sum()
    };
    let best = (0..sentences.len())
        .map(|i| (i, weight_of(&sentences[i], &mut cache)))
        .max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)))
        .map_or(0, |(i, _)| i);
    let Some(first) = sentences.get(best) else {
        return Snippet { text: String::new(), highlights: Vec::new() };
    };
    let mut range = first.clone();
    if range.len() < 160
        && let Some(next) = sentences.get(best + 1) {
            range.end = next.end;
        }
    let mut cut = text[range.clone()].trim().to_owned();
    if cut.chars().count() > 300 {
        let end = cut.char_indices().nth(300).map_or(cut.len(), |(i, _)| i);
        let end = cut[..end].rfind(' ').unwrap_or(end);
        cut.truncate(end);
        cut.push('…');
    }
    let cut = cut.replace('\n', " ");
    let highlights = highlight(&cut, stems);
    Snippet { text: cut, highlights }
}

/// Byte ranges of the sentences of `text`: ends at ". ", "? ", "! ", or a
/// line break.
fn sentences(text: &str) -> Vec<Range<usize>> {
    let mut out = Vec::new();
    let mut start = 0;
    let bytes = text.as_bytes();
    for (i, &c) in bytes.iter().enumerate() {
        let end = match c {
            b'\n' => Some(i),
            b'.' | b'?' | b'!' if bytes.get(i + 1).is_none_or(|n| *n == b' ' || *n == b'\n') => Some(i + 1),
            _ => None,
        };
        if let Some(end) = end {
            if text[start..end].trim().len() > 1 {
                out.push(start..end);
            }
            start = end;
        }
    }
    if text[start..].trim().len() > 1 {
        out.push(start..text.len());
    }
    out
}

/// Whether `run` occurs as consecutive items of `words`.
fn contains_run(words: &[String], run: &[String]) -> bool {
    run.len() <= words.len() && words.windows(run.len()).any(|w| w == run)
}

/// Question words left out of a query's content ("how do I", "what is").
fn is_query_filler(word: &str) -> bool {
    is_stop_word(word)
        || matches!(
            word,
            "how"
                | "what"
                | "which"
                | "can"
                | "want"
                | "need"
                | "please"
                | "way"
                | "use"
                | "using"
                | "make"
                | "get"
                | "create"
                | "know"
                | "tell"
                | "work"
                | "works"
                | "possible"
                | "anovacraft"
        )
}

/// Edit distance between two words counting insertions, deletions,
/// substitutions and swaps of adjacent letters (optimal string alignment).
fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let width = b.len() + 1;
    let mut d = vec![0usize; (a.len() + 1) * width];
    for (j, cell) in d.iter_mut().enumerate().take(width) {
        *cell = j;
    }
    for i in 1..=a.len() {
        d[i * width] = i;
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            let mut best =
                (d[(i - 1) * width + j] + 1).min(d[i * width + j - 1] + 1).min(d[(i - 1) * width + j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                best = best.min(d[(i - 2) * width + j - 2] + 1);
            }
            d[i * width + j] = best;
        }
    }
    d[a.len() * width + b.len()]
}

/// Porter stems, remembered.
#[derive(Default)]
struct StemCache(HashMap<String, String>);

impl StemCache {
    fn stem(&mut self, word: &str) -> String {
        if let Some(s) = self.0.get(word) {
            return s.clone();
        }
        let s = porter_stem(word);
        self.0.insert(word.to_owned(), s.clone());
        s
    }
}

/// The words of `text`, lower-cased, with their byte ranges: runs of letters
/// and digits, an apostrophe inside a word kept and a final "'s" dropped.
#[must_use]
pub fn words(text: &str) -> Vec<(String, Range<usize>)> {
    let mut out = Vec::new();
    let mut start: Option<usize> = None;
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let is_word = |c: char| c.is_alphanumeric();
    for (k, &(i, c)) in chars.iter().enumerate() {
        let inner_apostrophe =
            (c == '\'' || c == '’') && start.is_some() && chars.get(k + 1).is_some_and(|&(_, n)| n.is_alphabetic());
        if is_word(c) || inner_apostrophe {
            start.get_or_insert(i);
        } else if let Some(s) = start.take() {
            push_word(text, s..i, &mut out);
        }
    }
    if let Some(s) = start {
        push_word(text, s..text.len(), &mut out);
    }
    out
}

fn push_word(text: &str, range: Range<usize>, out: &mut Vec<(String, Range<usize>)>) {
    let mut word = text[range.clone()].to_lowercase().replace('’', "'");
    if let Some(stripped) = word.strip_suffix("'s") {
        word = stripped.to_owned();
    }
    word.retain(|c| c != '\'');
    if !word.is_empty() {
        out.push((word, range));
    }
}

/// The pages a `SUMMARY.md` links to, in order.
fn summary_pages(summary: &str) -> Vec<String> {
    let mut pages = Vec::new();
    for line in summary.lines() {
        let mut rest = line;
        while let Some(open) = rest.find("](") {
            let after = &rest[open + 2..];
            let Some(close) = after.find(')') else { break };
            let target = after[..close].trim();
            if target.ends_with(".md") && !pages.iter().any(|p| p == target) {
                pages.push(target.to_owned());
            }
            rest = &after[close..];
        }
    }
    pages
}

/// `path` with `.` and `dir/..` parts removed.
fn normalize_path(path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            p => parts.push(p),
        }
    }
    parts.join("/")
}

/// `contents` with each `{{#include file}}` line replaced by that file.
fn resolve_includes(contents: &str, path: &str, files: &HashMap<&str, &str>) -> String {
    if !contents.contains("{{#include") {
        return contents.to_owned();
    }
    let dir = path.rsplit_once('/').map_or("", |(d, _)| d);
    contents
        .lines()
        .map(|line| {
            let trimmed = line.trim();
            if let Some(inner) = trimmed.strip_prefix("{{#include").and_then(|r| r.strip_suffix("}}")) {
                let (file, anchor) = match inner.trim().split_once(':') {
                    Some((file, anchor)) => (file, Some(anchor.trim())),
                    None => (inner.trim(), None),
                };
                let target = normalize_path(&format!("{dir}/{file}"));
                if let Some(text) = files.get(target.as_str()) {
                    return anchored_lines(text, anchor);
                }
            }
            line.to_owned()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// An included file's lines, as mdBook takes them: all of them, or those
/// between `<!-- ANCHOR: name -->` and `<!-- ANCHOR_END: name -->`; the
/// anchor lines themselves are left out.
fn anchored_lines(text: &str, anchor: Option<&str>) -> String {
    let is_marker = |line: &str, kind: &str| {
        let line = line.trim();
        line.strip_prefix("<!--")
            .and_then(|r| r.trim_start().strip_prefix(kind))
            .and_then(|r| r.trim_start().strip_prefix(':'))
            .map(|r| r.trim_end().trim_end_matches("-->").trim().to_owned())
    };
    let mut inside = anchor.is_none();
    let mut out = Vec::new();
    for line in text.lines() {
        if let Some(name) = is_marker(line, "ANCHOR_END") {
            if anchor == Some(name.as_str()) {
                inside = false;
            }
            continue;
        }
        if let Some(name) = is_marker(line, "ANCHOR") {
            if anchor == Some(name.as_str()) {
                inside = true;
            }
            continue;
        }
        if inside {
            out.push(line);
        }
    }
    out.join("\n")
}

/// The anchor mdBook gives a heading: lower case, letters, digits, `-` and
/// `_` kept, spaces turned into `-`, everything else dropped.
#[must_use]
pub fn anchor_of(heading: &str) -> String {
    let text = plain_inline(heading);
    text.trim()
        .chars()
        .filter_map(|c| {
            if c.is_alphanumeric() || c == '_' || c == '-' {
                Some(c.to_lowercase().next().unwrap_or(c))
            } else if c.is_whitespace() {
                Some('-')
            } else {
                None
            }
        })
        .collect()
}

/// Split a page into passages at its headings of levels 1–3 (outside code
/// blocks) and add them to `out`.
fn split_page(book: Book, path: &str, contents: &str, out: &mut Vec<Passage>) {
    let mut page = String::new();
    let mut sections: Vec<(String, u8, Vec<&str>)> = vec![(String::new(), 1, Vec::new())];
    let mut in_code = false;
    for line in contents.lines() {
        if line.trim_start().starts_with("```") {
            in_code = !in_code;
        }
        let level = if in_code { 0 } else { line.bytes().take_while(|&b| b == b'#').count() };
        if (1..=3).contains(&level) && line.as_bytes().get(level) == Some(&b' ') {
            let heading = line[level..].trim().to_owned();
            if page.is_empty() && level == 1 {
                page = plain_inline(&heading);
                if let Some(first) = sections.first_mut() {
                    first.0.clone_from(&page);
                }
                continue;
            }
            #[allow(clippy::cast_possible_truncation)]
            sections.push((heading, level as u8, Vec::new()));
        } else if let Some(last) = sections.last_mut() {
            last.2.push(line);
        }
    }
    let guide_menu_page = book == Book::QuickGuide && path.contains("/menus/");
    let mut seen_anchors: HashMap<String, usize> = HashMap::new();
    for (k, (heading, level, lines)) in sections.into_iter().enumerate() {
        let markdown = lines.join("\n").trim().to_owned();
        let text = plain_text(&markdown);
        let heading = plain_inline(&heading);
        let anchor = if k == 0 {
            String::new()
        } else {
            // mdBook numbers repeated anchors on a page: "x", "x-1", "x-2".
            let base = anchor_of(&heading);
            let n = seen_anchors.entry(base.clone()).or_default();
            let anchor = if *n == 0 { base } else { format!("{base}-{n}") };
            *n += 1;
            anchor
        };
        if text.split_whitespace().count() < 3 {
            continue;
        }
        let mut menus = arrow_mentions(&text);
        if guide_menu_page {
            menus.extend(
                bold_items(&markdown).into_iter().map(|item| MenuMention::GuideItem { menu: page.clone(), item }),
            );
        }
        out.push(Passage {
            book,
            path: path.to_owned(),
            page: page.clone(),
            heading: if heading.is_empty() { page.clone() } else { heading },
            anchor,
            level,
            markdown,
            text,
            menus,
        });
    }
}

/// Text in bold at the start of a paragraph (`**Linear model…** is …`).
fn bold_items(markdown: &str) -> Vec<String> {
    let mut items = Vec::new();
    for line in markdown.lines() {
        let line = line.trim_start().trim_start_matches("- ");
        if let Some(rest) = line.strip_prefix("**")
            && let Some(end) = rest.find("**") {
                let item = rest[..end].trim();
                if !item.is_empty() && !items.iter().any(|i| i == item) {
                    items.push(item.to_owned());
                }
            }
    }
    items
}

/// Menu paths written with arrows in `text`: every run of parts between
/// arrows, so that two paths in one sentence are both found.
fn arrow_mentions(text: &str) -> Vec<MenuMention> {
    const STOPS: [char; 9] = ['.', ';', ':', '(', ')', ',', '\n', '"', '“'];
    let mut out = Vec::new();
    for paragraph in text.lines() {
        let parts: Vec<&str> = paragraph.split('▸').collect();
        if parts.len() < 2 {
            continue;
        }
        for i in 0..parts.len() - 1 {
            for j in i + 1..parts.len().min(i + 5) {
                let lead = parts[i].rsplit(|c| STOPS.contains(&c)).next().unwrap_or("").trim();
                let trail = parts[j].split(|c| STOPS.contains(&c) && c != '.').next().unwrap_or("").trim();
                let inner: Vec<String> = parts[i + 1..j].iter().map(|p| p.trim().to_owned()).collect();
                if lead.is_empty() || trail.is_empty() || inner.iter().any(|p| p.is_empty() || p.len() > 48) {
                    continue;
                }
                let lead = tail_chars(lead, 48);
                let trail = head_chars(trail.split(". ").next().unwrap_or(trail).trim_end_matches('.'), 80);
                out.push(MenuMention::Arrow { lead, inner, trail });
            }
        }
    }
    out
}

fn tail_chars(s: &str, n: usize) -> String {
    let count = s.chars().count();
    s.chars().skip(count.saturating_sub(n)).collect()
}

fn head_chars(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

/// A menu item of the app, for [`resolve_menu`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuItemPath {
    /// The id the item answers to.
    pub id: String,
    /// The texts from the top menu to the item ("Model", "Linear model…").
    pub path: Vec<String>,
}

/// Lower case, "..." and "…" removed, spaces collapsed.
fn menu_norm(s: &str) -> String {
    s.replace("...", " ").replace('…', " ").to_lowercase().split_whitespace().collect::<Vec<_>>().join(" ")
}

fn starts_with_words(text: &str, prefix: &str) -> bool {
    !prefix.is_empty()
        && text.starts_with(prefix)
        && text[prefix.len()..].chars().next().is_none_or(|c| !c.is_alphanumeric())
}

fn ends_with_words(text: &str, suffix: &str) -> bool {
    !suffix.is_empty()
        && text.ends_with(suffix)
        && text[..text.len() - suffix.len()].chars().next_back().is_none_or(|c| !c.is_alphanumeric())
}

/// The menu items `mentions` name, as indices into `items`, without
/// repeats, in the order mentioned. An arrow path matches an item when the
/// text before its first arrow ends with the item's top menu, the parts
/// between arrows are the submenus holding it, and the text after the last
/// arrow begins with the item's own text (the longest such item is taken).
/// A Quick Guide item matches the item of that text anywhere under the
/// page's menu.
#[must_use]
pub fn resolve_menu(mentions: &[MenuMention], items: &[MenuItemPath]) -> Vec<usize> {
    let normalized: Vec<Vec<String>> = items.iter().map(|i| i.path.iter().map(|p| menu_norm(p)).collect()).collect();
    let mut found = Vec::new();
    for mention in mentions {
        let pick = match mention {
            MenuMention::Arrow { lead, inner, trail } => {
                let (lead, trail) = (menu_norm(lead), menu_norm(trail));
                let inner: Vec<String> = inner.iter().map(|p| menu_norm(p)).collect();
                normalized
                    .iter()
                    .enumerate()
                    .filter(|(_, path)| {
                        path.len() == inner.len() + 2
                            && ends_with_words(&lead, &path[0])
                            && path[1..path.len() - 1] == inner[..]
                            && starts_with_words(&trail, &path[path.len() - 1])
                    })
                    .max_by_key(|(i, path)| (path[path.len() - 1].len(), std::cmp::Reverse(*i)))
                    .map(|(i, _)| i)
            }
            MenuMention::GuideItem { menu, item } => {
                let (menu, item) = (menu_norm(menu), menu_norm(item));
                normalized.iter().position(|path| path.len() >= 2 && path[0] == menu && path[path.len() - 1] == item)
            }
        };
        if let Some(i) = pick
            && !found.contains(&i) {
                found.push(i);
            }
    }
    found
}

/// Inline Markdown as plain text: links and pictures by their text,
/// emphasis and code marks and HTML tags removed.
#[must_use]
pub fn plain_inline(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        match c {
            '!' if chars.get(i + 1) == Some(&'[') => {
                // A picture: dropped with its text.
                if let Some(end) = link_end(&chars, i + 1) {
                    i = end;
                    continue;
                }
                out.push(c);
            }
            '[' => {
                if let Some(close) = chars[i..].iter().position(|&c| c == ']').map(|p| p + i)
                    && chars.get(close + 1) == Some(&'(')
                        && let Some(end) = link_end(&chars, i) {
                            out.extend(&chars[i + 1..close]);
                            i = end;
                            continue;
                        }
                out.push(c);
            }
            '*' | '`' => {}
            '_' if chars.get(i + 1) == Some(&'_') => i += 1,
            '<' => {
                if let Some(close) = chars[i..].iter().position(|&c| c == '>') {
                    let tag: String = chars[i + 1..i + close].iter().collect();
                    if tag.starts_with('/')
                        || tag.starts_with('!')
                        || tag.chars().next().is_some_and(char::is_alphabetic)
                    {
                        i += close + 1;
                        continue;
                    }
                }
                out.push(c);
            }
            '\\' if chars.get(i + 1).is_some_and(|n| n.is_ascii_punctuation()) => {
                out.push(chars[i + 1]);
                i += 1;
            }
            _ => out.push(c),
        }
        i += 1;
    }
    out
}

/// Index just past a `[text](target)` starting at `open` (the `[`).
fn link_end(chars: &[char], open: usize) -> Option<usize> {
    let close = chars[open..].iter().position(|&c| c == ']')? + open;
    if chars.get(close + 1) != Some(&'(') {
        return None;
    }
    let end = chars[close + 1..].iter().position(|&c| c == ')')? + close + 1;
    Some(end + 1)
}

/// A section's Markdown as plain text, one paragraph (list item, table row
/// or code line) per line.
#[must_use]
pub fn plain_text(markdown: &str) -> String {
    let mut lines: Vec<String> = Vec::new();
    let mut paragraph = String::new();
    let mut in_code = false;
    let flush = |paragraph: &mut String, lines: &mut Vec<String>| {
        let p = paragraph.trim();
        if !p.is_empty() {
            lines.push(p.to_owned());
        }
        paragraph.clear();
    };
    for line in markdown.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            flush(&mut paragraph, &mut lines);
            in_code = !in_code;
            continue;
        }
        if in_code {
            if !trimmed.is_empty() {
                lines.push(trimmed.to_owned());
            }
            continue;
        }
        if trimmed.is_empty() || trimmed.starts_with("{{#") {
            flush(&mut paragraph, &mut lines);
            continue;
        }
        if trimmed.starts_with('|') {
            flush(&mut paragraph, &mut lines);
            if trimmed.chars().all(|c| matches!(c, '|' | '-' | ':' | ' ')) {
                continue;
            }
            let cells: Vec<String> = trimmed
                .trim_matches('|')
                .split('|')
                .map(|c| plain_inline(c.trim()))
                .filter(|c| !c.is_empty())
                .collect();
            lines.push(cells.join(" · "));
            continue;
        }
        let (item, rest) = list_item(trimmed);
        if item {
            flush(&mut paragraph, &mut lines);
        }
        let rest = rest.trim_start_matches('>').trim_start();
        let rest = rest.trim_start_matches('#').trim_start();
        let text = plain_inline(rest);
        if text.trim().is_empty() {
            continue;
        }
        if !paragraph.is_empty() {
            paragraph.push(' ');
        }
        paragraph.push_str(text.trim());
    }
    flush(&mut paragraph, &mut lines);
    lines.join("\n")
}

/// Whether a line starts a list item, and the line without its marker.
fn list_item(line: &str) -> (bool, &str) {
    for marker in ["- ", "* ", "+ "] {
        if let Some(rest) = line.strip_prefix(marker) {
            return (true, rest);
        }
    }
    let digits = line.bytes().take_while(u8::is_ascii_digit).count();
    if digits > 0 && line[digits..].starts_with(". ") {
        return (true, &line[digits + 2..]);
    }
    (false, line)
}

/// Everyday words and phrases, and the manuals' terms they stand for
/// (separated by `;`). Keys and terms are matched on Porter stems, so
/// "averages" and "averaging" match "average".
pub const SYNONYMS: &[(&str, &str)] = &[
    // Describing data
    ("average", "mean; summary statistics"),
    ("typical value", "mean; median"),
    ("middle value", "median"),
    ("midpoint", "median"),
    ("most common", "mode; frequency"),
    ("spread", "standard deviation; variance; range"),
    ("variability", "standard deviation; variance"),
    ("variation", "standard deviation; variance"),
    ("sd", "standard deviation"),
    ("stdev", "standard deviation"),
    ("std dev", "standard deviation"),
    ("percentile", "quantile"),
    ("quartile", "quantile; box plot"),
    ("summary", "summary statistics; describe"),
    ("describe", "summary statistics; distribution"),
    ("bell curve", "normal distribution"),
    ("bell shaped", "normal distribution"),
    ("gaussian", "normal distribution"),
    ("normality", "normal distribution; goodness of fit"),
    ("is it normal", "normal distribution; goodness of fit"),
    ("skewed", "skewness; transformation; nonparametric"),
    ("lopsided", "skewness"),
    ("non normal", "nonparametric; transformation; distribution"),
    ("log transform", "transformation; log"),
    ("box cox", "transformation"),
    ("frequencies", "frequency; tabulate"),
    ("counts", "frequency; count"),
    ("tally", "frequency; tabulate"),
    ("crosstab", "contingency table"),
    ("cross tab", "contingency table"),
    ("pivot table", "tabulate; summary table"),
    ("pivot", "tabulate"),
    ("two way table", "contingency table"),
    ("percentage", "proportion"),
    ("percent", "proportion"),
    ("odd values", "outlier"),
    ("unusual values", "outlier"),
    ("weird points", "outlier"),
    ("extreme", "outlier"),
    // Comparing
    ("compare groups", "analysis of variance; two or more groups"),
    ("compare two groups", "two-sample t test"),
    ("difference between groups", "analysis of variance; two-sample t test"),
    ("two groups", "two-sample t test; two groups"),
    ("three groups", "analysis of variance; two or more groups"),
    ("several groups", "analysis of variance; two or more groups"),
    ("before and after", "paired"),
    ("before after", "paired"),
    ("same subjects", "paired; repeated measures"),
    ("matched pairs", "paired"),
    ("t-test", "t test"),
    ("ttest", "t test"),
    ("anova", "analysis of variance"),
    ("significant", "p-value; significance"),
    ("significance", "p-value"),
    ("p value", "p-value"),
    ("confidence", "confidence interval"),
    ("ci", "confidence interval"),
    ("margin of error", "confidence interval"),
    ("error bars", "error bar; confidence interval"),
    ("sample size", "power; sample size"),
    ("how many samples", "power; sample size"),
    ("how many subjects", "power; sample size"),
    ("ranks", "nonparametric; rank"),
    ("non parametric", "nonparametric"),
    ("mann whitney", "wilcoxon rank sum"),
    ("post hoc", "pairwise comparisons; multiple comparisons"),
    ("posthoc", "pairwise comparisons"),
    ("which groups differ", "pairwise comparisons"),
    ("pairwise", "pairwise comparisons"),
    ("equal variances", "equal variances; levene"),
    ("chi squared", "chi-square"),
    ("chi square", "chi-square"),
    ("yes no", "binary; logistic regression; proportion"),
    ("pass fail", "binary; proportion; logistic regression"),
    ("success rate", "proportion"),
    ("equivalent", "equivalence test"),
    // Models
    ("line of best fit", "linear regression; fit line"),
    ("best fit line", "linear regression; fit line"),
    ("trend line", "linear regression; fit line"),
    ("trendline", "linear regression; fit line"),
    ("straight line", "linear regression"),
    ("regression line", "linear regression; fit line"),
    ("relationship", "correlation; regression"),
    ("related", "correlation; regression"),
    ("association", "correlation; contingency"),
    ("correlate", "correlation"),
    ("predict", "prediction; model"),
    ("prediction", "model"),
    ("forecast", "forecast; time series"),
    ("r squared", "r²"),
    ("rsquared", "r²"),
    ("r2", "r²"),
    ("goodness of fit", "r²; goodness of fit"),
    ("how well does it fit", "r²; goodness of fit"),
    ("curve fit", "nonlinear regression; curve"),
    ("curve fitting", "nonlinear regression; curve"),
    ("fit a curve", "nonlinear regression; curve"),
    ("exponential", "nonlinear regression; exponential"),
    ("logistic", "logistic regression"),
    ("binary outcome", "logistic regression"),
    ("glm", "generalized linear model"),
    ("ols", "least squares; linear model"),
    ("least squares", "linear model"),
    ("multiple regression", "linear model"),
    ("variable selection", "stepwise selection; best subsets"),
    ("choose predictors", "stepwise selection; best subsets"),
    ("which variables matter", "effect tests; stepwise; importance"),
    ("important factors", "effect pareto; screening"),
    ("what if", "response explorer"),
    ("profiler", "response explorer"),
    ("slice plot", "response explorer"),
    ("residual", "residuals; diagnostics"),
    ("leftover", "residuals"),
    ("lasso", "penalized regression; lasso"),
    ("ridge", "penalized regression; ridge"),
    ("regularized", "penalized regression"),
    ("random effects", "mixed model"),
    ("mixed effects", "mixed model"),
    ("repeated measures", "mixed model; repeated measures"),
    ("decision tree", "decision tree; partition"),
    ("machine learning", "decision tree; random forest; boosted trees; neural network; model search"),
    ("ai", "neural network; model search"),
    ("neural net", "neural network"),
    ("svm", "support vector machine"),
    ("pls", "partial least squares"),
    ("cross validation", "validation; k-fold"),
    ("holdout", "validation"),
    ("training set", "validation; training"),
    ("test set", "validation"),
    ("overfitting", "validation"),
    ("dose response", "dose-response"),
    ("ec50", "dose-response; four-parameter logistic"),
    ("ic50", "dose-response; four-parameter logistic"),
    ("standard curve", "curve templates; inverse prediction"),
    ("calibration curve", "inverse prediction; calibration"),
    ("bland altman", "method comparison; agreement"),
    ("agreement", "method comparison; agreement"),
    ("bayes", "bayesian"),
    ("bayes factor", "bayesian; bayes factor"),
    ("posterior", "bayesian; posterior"),
    // Multivariate
    ("reduce dimensions", "principal components"),
    ("too many columns", "principal components"),
    ("pca", "principal components"),
    ("principal component analysis", "principal components"),
    ("clusters", "clustering"),
    ("group similar", "clustering"),
    ("segment", "clustering"),
    ("kmeans", "k-means clustering"),
    ("k means", "k-means clustering"),
    ("dendrogram", "hierarchical clustering"),
    ("factor analysis", "factor analysis"),
    ("classify", "discriminant analysis; classification"),
    ("reliability of a scale", "cronbach alpha; item analysis"),
    ("cronbach", "cronbach alpha; item analysis"),
    ("questionnaire", "item analysis; multiple response"),
    ("survey", "multiple response; item analysis"),
    ("check all that apply", "multiple response"),
    ("words", "text analysis"),
    ("sentiment", "text analysis; sentiment"),
    ("topics", "topic model; text analysis"),
    // Design of experiments
    ("experiment", "design"),
    ("doe", "design of experiments; design"),
    ("design of experiments", "design"),
    ("plan an experiment", "design"),
    ("which runs", "design"),
    ("screening", "screening design; definitive screening"),
    ("full factorial", "full factorial"),
    ("fractional", "fractional factorial"),
    ("recipe", "mixture design"),
    ("blend", "mixture design"),
    ("formulation", "mixture design"),
    ("optimize", "optimization; desirability; response surface"),
    ("optimise", "optimization; desirability; response surface"),
    ("best settings", "desirability; optimization"),
    ("maximize", "optimization; desirability"),
    ("minimize", "optimization; desirability"),
    ("curvature", "response surface; center points"),
    ("rsm", "response surface"),
    ("taguchi", "orthogonal array; signal-to-noise"),
    ("next experiment", "propose next runs; sequential"),
    ("bayesian optimization", "propose next runs; gaussian process"),
    // Quality
    ("spc", "control chart"),
    ("process control", "control chart"),
    ("control limits", "control chart"),
    ("out of control", "control chart; run rules"),
    ("western electric", "run rules"),
    ("nelson rules", "run rules"),
    ("specification limits", "capability; specification"),
    ("spec limits", "capability; specification"),
    ("tolerance", "capability; specification; tolerance interval"),
    ("cpk", "capability"),
    ("ppk", "capability"),
    ("six sigma", "capability"),
    ("defects", "attribute chart; defects; pareto"),
    ("defectives", "attribute chart; p chart"),
    ("measurement error", "gauge r&r; measurement systems"),
    ("gauge", "gauge r&r; measurement systems"),
    ("gage", "gauge r&r; measurement systems"),
    ("msa", "measurement systems; gauge r&r"),
    ("repeatability", "gauge r&r"),
    ("pareto", "pareto chart"),
    ("acceptance sampling", "acceptance sampling; sampling plan"),
    ("aql", "acceptance sampling"),
    // Reliability
    ("survival", "survival curves; kaplan-meier"),
    ("kaplan meier", "kaplan-meier; survival curves"),
    ("time to failure", "life distribution; reliability"),
    ("lifetime", "life distribution; reliability"),
    ("failure", "reliability; life distribution"),
    ("censored", "censoring"),
    ("weibull", "weibull; life distribution"),
    ("mtbf", "reliability; repairable systems"),
    ("warranty", "warranty"),
    ("hazard", "proportional hazards; survival"),
    ("cox", "proportional hazards"),
    // Series and signals
    ("over time", "time series; run chart"),
    ("time series", "time series"),
    ("seasonal", "seasonal; decomposition"),
    ("seasonality", "seasonal; decomposition"),
    ("arima", "arima; time series"),
    ("moving average", "moving average; smoothing"),
    ("smooth", "smoothing; filter"),
    ("noise", "smoothing; filter"),
    ("fft", "spectrum; fourier"),
    ("frequency content", "spectrum; periodogram"),
    ("peaks", "peak finding; peaks"),
    ("baseline", "baseline correction"),
    ("wavelet", "wavelet"),
    ("photo", "image"),
    ("picture", "image"),
    // Graphs
    ("bar chart", "bars; bar chart; graph canvas"),
    ("bar graph", "bars; bar chart"),
    ("column chart", "bars"),
    ("pie chart", "pie"),
    ("line chart", "line; run chart"),
    ("line graph", "line"),
    ("scatterplot", "scatter plot"),
    ("scatter", "scatter plot"),
    ("box and whisker", "box plot"),
    ("boxplot", "box plot"),
    ("heatmap", "heat map"),
    ("3d", "3-d; surface; scatter"),
    ("three dimensional", "3-d; surface"),
    ("contour", "contour plot"),
    ("zoom", "axis; reset view; plot navigation"),
    ("pan", "axis; drag"),
    ("highlight points", "select; brushing"),
    ("select points", "select; brushing; row states"),
    ("brush", "brushing; select"),
    ("legend", "key"),
    ("axis title", "axis; plot settings"),
    ("axis range", "axis; plot settings"),
    ("log scale", "axis scale; log"),
    ("colors", "colour"),
    ("color", "colour"),
    ("colour by", "colour; group"),
    ("save graph", "export; saving plots"),
    ("save plot", "export; saving plots"),
    ("export graph", "export; saving plots"),
    ("copy plot", "copy; clipboard; saving plots"),
    ("png", "export; image"),
    ("svg", "export"),
    ("powerpoint", "export; report"),
    ("word document", "export; report"),
    ("dashboard", "dashboards"),
    // Data
    ("import", "open; import"),
    ("load", "open"),
    ("csv", "csv; open; export"),
    ("excel", "xlsx; spreadsheet; workbook"),
    ("spreadsheet", "workbook; xlsx; data grid"),
    ("database", "databases; sql"),
    ("sql", "databases"),
    ("web page", "web; import"),
    ("new column", "add column; formula column"),
    ("calculate", "formula column"),
    ("calculated column", "formula column"),
    ("compute", "formula column"),
    ("formula", "formula column"),
    ("equation", "formula; prediction formula"),
    ("rename", "rename column"),
    ("delete column", "delete column; columns"),
    ("delete rows", "delete rows; rows"),
    ("remove rows", "exclude; delete rows"),
    ("ignore rows", "exclude; row states"),
    ("hide rows", "hide; row states"),
    ("filter", "filter; subset; row filter"),
    ("subset", "subset; filter"),
    ("sort", "sort"),
    ("merge", "join; concatenate"),
    ("combine tables", "join; concatenate"),
    ("vlookup", "join"),
    ("lookup", "join"),
    ("append", "concatenate"),
    ("reshape", "stack; split; transpose"),
    ("wide to long", "stack"),
    ("long to wide", "split; unstack"),
    ("unstack", "split"),
    ("transpose", "transpose"),
    ("recode", "recode"),
    ("bin", "binning; recode"),
    ("categories", "categorical; nominal; levels"),
    ("category", "categorical; nominal"),
    ("factor", "categorical; nominal; factor"),
    ("measurement level", "measurement level; continuous; nominal; ordinal"),
    ("data type", "data type; measurement level"),
    ("dates", "dates and times"),
    ("date", "dates and times"),
    ("missing", "missing values"),
    ("blanks", "missing values"),
    ("empty cells", "missing values"),
    ("na", "missing values"),
    ("fill in missing", "imputation; missing values"),
    ("impute", "imputation"),
    ("random sample", "random; sample; subset"),
    ("simulate", "simulation; random"),
    ("random numbers", "random; simulate"),
    ("bootstrap", "bootstrap; resampling"),
    ("permutation", "permutation test; resampling"),
    ("example data", "sample data"),
    ("example dataset", "sample data"),
    ("demo", "sample data"),
    ("practice data", "sample data"),
    ("try it", "sample data"),
    ("undo", "undo"),
    ("copy", "copy; clipboard"),
    ("paste", "paste; clipboard"),
    ("project", "project; acraft"),
    ("save my work", "save; project"),
    ("autosave", "recovery"),
    ("crash", "crash reports; recovery"),
    ("lost work", "recovery"),
    // Automation and the app
    ("script", "scripting; rhai"),
    ("automate", "scripting; recording"),
    ("macro", "scripting; recording"),
    ("record", "recording; scripting"),
    ("batch", "scripting; batch"),
    ("command line", "anovacraft-run; scripting"),
    ("dark mode", "dark; appearance; settings"),
    ("light mode", "light; appearance; settings"),
    ("font size", "text size; settings"),
    ("bigger text", "text size; settings"),
    ("preferences", "settings"),
    ("options", "settings; options"),
    ("shortcut", "keyboard shortcuts"),
    ("hotkey", "keyboard shortcuts"),
    ("window", "open in window; windows"),
    ("side by side", "side by side"),
    ("report", "report; results"),
    ("results", "report"),
    ("output", "report; results"),
    ("table of results", "report"),
    ("help", "manual; quick guide"),
    ("manual", "reference manual; quick guide"),
    ("start", "getting started; first analysis"),
    ("beginner", "first analysis; quick guide"),
    ("tutorial", "first analysis"),
    ("which test", "which analysis"),
    ("which analysis", "which analysis"),
    ("what test should i use", "which analysis"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn includes_take_an_anchors_lines_without_the_markers() {
        let files: HashMap<&str, &str> =
            [("docs/x.md", "Before\n<!-- ANCHOR: part -->\nInside\n<!-- ANCHOR_END: part -->\nAfter")]
                .into_iter()
                .collect();
        assert_eq!(resolve_includes("{{#include ../x.md:part}}", "docs/book/p.md", &files), "Inside");
        assert_eq!(resolve_includes("{{#include ../x.md}}", "docs/book/p.md", &files), "Before\nInside\nAfter");
    }

    #[test]
    fn the_iphone_books_are_indexed_apart_from_the_desktop_books() {
        let phone = phone_manual_index();
        assert!(phone.passages.iter().any(|p| p.book == Book::PhoneGuide));
        assert!(phone.passages.iter().any(|p| p.book == Book::PhoneReference));
        assert!(phone.passages.iter().all(|p| p.path.starts_with("docs/iphone-")));
        // The formula reference comes in through its anchor, without the
        // desktop window's sections.
        assert!(phone.passages.iter().any(|p| p.heading == "Writing formulas"));
        assert!(manual_index().passages.iter().all(|p| matches!(p.book, Book::QuickGuide | Book::Reference)));
    }

    fn toy() -> ManualIndex {
        let passage = |heading: &str, text: &str| Passage {
            book: Book::Reference,
            path: "docs/manual/src/x.md".into(),
            page: String::new(),
            heading: heading.into(),
            anchor: anchor_of(heading),
            level: 2,
            markdown: text.into(),
            text: text.into(),
            menus: Vec::new(),
        };
        ManualIndex::from_passages(vec![
            passage("Means", "The mean is the sum divided by the count. The mean of a sample."),
            passage("Medians", "The median is the middle value of sorted data."),
            passage("Variance", "Variance measures spread around the mean."),
            passage("Normal distribution", "The normal distribution is symmetric."),
        ])
    }

    #[test]
    fn words_split_lower_case_and_drop_possessives() {
        let w: Vec<String> = words("Tukey's HSD, R² and Box–Cox (λ).").into_iter().map(|(w, _)| w).collect();
        assert_eq!(w, ["tukey", "hsd", "r²", "and", "box", "cox", "λ"]);
        let ranges: Vec<Range<usize>> = words("a bc").into_iter().map(|(_, r)| r).collect();
        assert_eq!(ranges, [0..1, 2..4]);
    }

    #[test]
    fn bm25_matches_the_formula_by_hand() {
        // Robertson & Zaragoza (2009) eq. 3.15 with k1 = 1.2, b = 0.75,
        // worked out by hand for the toy corpus.
        let index = toy();
        // Lengths (non-stop words, heading ×3): "means" 3 + "mean sum divided count mean sample" 6 = 9;
        // "medians" 3 + "median middle value sorted data" 5 = 8;
        // "variance" 3 + "variance measures spread around mean" 5 = 8;
        // "normal distribution" 6 + "normal distribution symmetric" 3 = 9.
        assert_eq!(index.lengths, [9.0, 8.0, 8.0, 9.0]);
        let avg = 34.0 / 4.0;
        // "mean": in passages 0 (heading "means" ×3 + 2 in text = 5) and 2 (1).
        assert_eq!(index.document_frequency("mean"), 2);
        let idf = (1.0f64 + (4.0 - 2.0 + 0.5) / (2.0 + 0.5)).ln();
        assert!((index.idf("mean") - idf).abs() < 1e-15);
        let by_hand = |tf: f64, len: f64| idf * tf * 2.2 / (tf + 1.2 * (0.25 + 0.75 * len / avg));
        let terms = vec![("mean".to_owned(), 1.0)];
        assert!((index.score(0, &terms) - by_hand(5.0, 9.0)).abs() < 1e-12);
        assert!((index.score(2, &terms) - by_hand(1.0, 8.0)).abs() < 1e-12);
        assert_eq!(index.score(1, &terms), 0.0);
        let results = index.search("mean", 5);
        assert_eq!(results.hits.iter().map(|h| h.passage).collect::<Vec<_>>(), [0, 2]);
        assert!((results.hits[0].score - by_hand(5.0, 9.0)).abs() < 1e-6);
    }

    #[test]
    fn everyday_words_reach_the_manual_terms() {
        let index = toy();
        assert_eq!(index.search("average", 1).hits[0].passage, 0);
        assert_eq!(index.search("bell curve", 1).hits[0].passage, 3);
        assert_eq!(index.search("middle value", 1).hits[0].passage, 1);
        let results = index.search("averages", 3);
        assert_eq!(results.also, ["mean"]);
    }

    #[test]
    fn spelling_and_unfinished_words() {
        let index = toy();
        let results = index.search("varience", 1);
        assert_eq!(results.hits[0].passage, 2);
        assert_eq!(results.corrections, [("varience".to_owned(), "variance".to_owned())]);
        // Still typing: "distrib" completes to "distribution".
        assert_eq!(index.search("distrib", 1).hits[0].passage, 3);
        // Nothing indexed: no hits.
        assert!(index.search("zzzz qqqq", 5).hits.is_empty());
        assert!(index.search("", 5).hits.is_empty());
    }

    #[test]
    fn snippets_pick_the_best_sentence_and_mark_matches() {
        let stems = vec![("median".to_owned(), 1.0)];
        let s = snippet("First sentence here. The median is robust. Last one.", &stems);
        assert!(s.text.starts_with("The median is robust."), "{}", s.text);
        assert_eq!(&s.text[s.highlights[0].clone()], "median");
    }

    #[test]
    fn markdown_becomes_plain_text() {
        let md = "**Bold** and *it* with [a link](x.md#y) and `code`.\n\
                  ![A picture](p.png)\n\n- item one\n- item two\n\n| A | B |\n|---|---|\n| 1 | 2 |";
        assert_eq!(plain_text(md), "Bold and it with a link and code.\nitem one\nitem two\nA · B\n1 · 2");
        assert_eq!(anchor_of("Two or more groups (one-way)"), "two-or-more-groups-one-way");
        assert_eq!(anchor_of("Dose–response"), "doseresponse");
    }

    #[test]
    fn pages_split_at_headings_with_includes_and_anchors() {
        let sources = [
            ("docs/manual/src/SUMMARY.md", "# Summary\n- [Page](a/page.md)\n- [Dev](maintaining/dev.md)"),
            (
                "docs/manual/src/a/page.md",
                "# The page\n\nIntro text of the page.\n\n## First part\n\nModel ▸ Linear model… fits lines.\n\n\
                 ```\n# not a heading in code\n```\n\n## First part\n\nSecond copy of the same heading.\n\n{{#include ../../../inc.md}}",
            ),
            ("docs/manual/src/maintaining/dev.md", "# Dev\n\nDeveloper notes go here."),
            ("docs/inc.md", "## Included\n\nText from the included file."),
            ("docs/guide/src/SUMMARY.md", "- [Model](menus/model.md)"),
            (
                "docs/guide/src/menus/model.md",
                "# Model\n\n## Linear models\n\n**Linear model…** is the workhorse of models.",
            ),
        ];
        let index = ManualIndex::from_sources(&sources);
        let headings: Vec<(&str, &str, &str)> =
            index.passages.iter().map(|p| (p.page.as_str(), p.heading.as_str(), p.anchor.as_str())).collect();
        assert_eq!(
            headings,
            [
                ("Model", "Linear models", "linear-models"),
                ("The page", "The page", ""),
                ("The page", "First part", "first-part"),
                ("The page", "First part", "first-part-1"),
                ("The page", "Included", "included"),
            ]
        );
        assert!(index.passages[2].text.contains("# not a heading in code"));
        assert_eq!(
            index.passages[0].menus,
            [MenuMention::GuideItem { menu: "Model".into(), item: "Linear model…".into() }]
        );
        assert_eq!(
            index.passages[2].menus,
            [MenuMention::Arrow { lead: "Model".into(), inner: vec![], trail: "Linear model… fits lines".into() }]
        );
        // Links between pages.
        assert_eq!(index.follow_link(1, "page.md#first-part-1"), Some(3));
        assert_eq!(index.follow_link(0, "../../../manual/src/a/page.md"), Some(1));
        assert_eq!(index.follow_link(1, "#included"), Some(4));
        assert_eq!(index.follow_link(1, "https://example.org"), None);
    }

    #[test]
    fn menu_mentions_resolve_to_items() {
        let item = |id: &str, path: &[&str]| MenuItemPath {
            id: id.into(),
            path: path.iter().map(|s| (*s).to_owned()).collect(),
        };
        let items = [
            item("Model/Linear model…", &["Model", "Linear model…"]),
            item("Model/Linear", &["Model", "Linear"]),
            item("Design/Classical/Full factorial…", &["Design", "Classical", "Full factorial…"]),
            item("Help/Keyboard shortcuts", &["Help", "Keyboard shortcuts"]),
        ];
        let mentions = arrow_mentions(
            "Use Model ▸ Linear model… for lines, then Design ▸ Classical ▸ Full factorial… and Help ▸ Keyboard shortcuts.",
        );
        assert_eq!(resolve_menu(&mentions, &items), [0, 2, 3]);
        let guide = [MenuMention::GuideItem { menu: "Design".into(), item: "Full factorial...".into() }];
        assert_eq!(resolve_menu(&guide, &items), [2]);
        let none = [MenuMention::GuideItem { menu: "Model".into(), item: "Full factorial…".into() }];
        assert!(resolve_menu(&none, &items).is_empty());
    }

    /// Prints the top results for `MANUAL_QUERIES` (one per line), to tune
    /// the synonym table: `MANUAL_QUERIES="…" cargo test -p app-model --lib
    /// manual_search::tests::print_queries -- --ignored --nocapture`.
    #[test]
    #[ignore = "a tuning aid"]
    fn print_queries() {
        let index = manual_index();
        println!("{} passages", index.passages.len());
        for q in std::env::var("MANUAL_QUERIES").unwrap_or_default().lines() {
            let r = index.search(q, 5);
            println!("\n== {q}   (also {:?}, fixed {:?})", r.also, r.corrections);
            for h in r.hits {
                let p = &index.passages[h.passage];
                println!("  {:6.2} [{}] {} › {}", h.score, p.book.title(), p.page, p.heading);
            }
        }
    }

    /// Everyday questions and a heading that should be among the first three
    /// passages found, on the manuals built into the app.
    #[test]
    fn everyday_questions_find_their_sections() {
        let index = manual_index();
        let cases = [
            ("merge two tables", "Merge"),
            ("control chart", "Control charts"),
            ("process capability cpk", "Process capability"),
            ("survival curves", "Survival curves"),
            ("how many samples do I need", "Power and sample size"),
            ("find peaks", "Peak finding"),
            ("is my data normal", "Identify distribution"),
            ("before and after measurements", "Paired or repeated measures"),
            ("line of best fit", "Linear model"),
            ("recipe experiment", "Mixture"),
            ("undo", "Undo and redo"),
            ("group similar customers", "Clusters"),
            ("how do I make a pie chart", "Pie, radar, polar, ternary and other charts"),
            ("time to failure", "Life distributions"),
        ];
        let mut misses = Vec::new();
        for (query, heading) in cases {
            let hits = index.search(query, 3).hits;
            if !hits.iter().any(|h| index.passages[h.passage].heading == heading) {
                let found: Vec<&str> = hits.iter().map(|h| index.passages[h.passage].heading.as_str()).collect();
                misses.push(format!("{query:?}: wanted {heading:?}, found {found:?}"));
            }
        }
        assert!(misses.is_empty(), "{}", misses.join("\n"));
        assert_eq!(index.search("anvoa", 3).corrections, [("anvoa".to_owned(), "anova".to_owned())]);
    }

    /// Every passage of the built-in manuals has text, and the Quick Guide's
    /// menu pages name the items they describe.
    #[test]
    fn the_built_in_manuals_are_indexed() {
        let index = manual_index();
        assert!(index.passages.len() > 300, "{}", index.passages.len());
        assert!(index.passages.iter().all(|p| !p.text.trim().is_empty() && !p.page.is_empty()));
        assert!(index.passages.iter().any(|p| p.book == Book::QuickGuide));
        assert!(!index.passages.iter().any(|p| p.path.contains("/maintaining/")));
        let model = index
            .passages
            .iter()
            .find(|p| p.book == Book::QuickGuide && p.heading == "Linear models")
            .expect("guide section");
        assert!(model.menus.contains(&MenuMention::GuideItem { menu: "Model".into(), item: "Linear model…".into() }));
    }

    #[test]
    fn edit_distance_counts_insertions_deletions_and_substitutions() {
        assert_eq!(edit_distance("kitten", "sitting"), 3);
        assert_eq!(edit_distance("anova", "anvoa"), 1);
        assert_eq!(edit_distance("", "abc"), 3);
    }
}

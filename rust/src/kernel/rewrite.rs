//! Language bases: words are attachable label links, never identity.
//!
//! A lexicon is data: `ru.type: тип type` says that in the `ru` base the
//! concept `type` is spelled `тип`. Rendering a network into a base is a
//! consistent renaming; it is lossless when the lexicon is injective on the
//! names used and every name has an entry, which is verified by rendering
//! back and by comparing structural canonical hashes.

use std::collections::{BTreeMap, BTreeSet};

use std::sync::Arc;

use super::bisimulation::Mode;
use super::foundation::role;
use super::network::{KernelError, Network};
use super::term::Term;

/// A language base: concept name to word, with its inverse.
#[derive(Clone, Debug, Default)]
pub struct Lexicon {
    /// Base name (`en`, `ru`, `es`, ...).
    pub base: String,
    words: BTreeMap<String, String>,
    concepts: BTreeMap<String, String>,
}

/// Report of a lossless-rewriting check.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RewriteReport {
    /// Base rendered into.
    pub base: String,
    /// Names renamed.
    pub renamed: usize,
    /// Names with no entry in the lexicon (kept verbatim).
    pub missing: Vec<String>,
    /// Words used for more than one concept (rendering would not be
    /// invertible).
    pub ambiguous: Vec<String>,
    /// Structural canonical hash of the input (equal to the output's).
    pub structural_hash: String,
    /// Named hash of the input.
    pub source_hash: String,
    /// Named hash of the rendered output.
    pub rendered_hash: String,
    /// True when rendering back yields exactly the input.
    pub lossless: bool,
}

impl Lexicon {
    /// Collect the lexicon for `base` from a network: facts whose id is
    /// `base.X` with a word as source and the concept `X` as target.
    #[must_use]
    pub fn from_network(net: &Network, base: &str) -> Self {
        let prefix = format!("{base}.");
        let mut lex = Self {
            base: base.to_owned(),
            ..Self::default()
        };
        for f in net.facts() {
            let (Term::Name(id), Term::Name(word), Term::Name(concept)) =
                (&f.duplet.id, &f.duplet.source, &f.duplet.target)
            else {
                continue;
            };
            if id.strip_prefix(&prefix) == Some(&**concept) {
                lex.words
                    .entry(concept.to_string())
                    .or_insert_with(|| word.to_string());
                lex.concepts
                    .entry(word.to_string())
                    .or_insert_with(|| concept.to_string());
            }
        }
        lex
    }

    /// Number of entries.
    #[must_use]
    pub fn len(&self) -> usize {
        self.words.len()
    }

    /// True when the lexicon has no entries.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.words.is_empty()
    }

    /// Word for a concept.
    #[must_use]
    pub fn word(&self, concept: &str) -> Option<&str> {
        self.words.get(concept).map(String::as_str)
    }

    /// Concept for a word.
    #[must_use]
    pub fn concept(&self, word: &str) -> Option<&str> {
        self.concepts.get(word).map(String::as_str)
    }

    /// Lexicon mapping concepts to the base's words.
    #[must_use]
    pub const fn words(&self) -> &BTreeMap<String, String> {
        &self.words
    }

    /// Words that several concepts share (non-injective entries).
    #[must_use]
    pub fn ambiguous_words(&self) -> Vec<String> {
        let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
        for w in self.words.values() {
            *seen.entry(w).or_insert(0) += 1;
        }
        seen.into_iter()
            .filter(|(_, n)| *n > 1)
            .map(|(w, _)| w.to_owned())
            .collect()
    }

    /// Render `net` into this base: every known concept name is replaced by
    /// its word; unknown names stay verbatim.
    ///
    /// The foundation is rendered with the network: when the lexicon
    /// renames one of its words (`rule`, `not`, `and`, ...) the result
    /// carries the foundation `name.base` that binds the renamed words, so
    /// the rendered rules still fire and the rendered text still reads back
    /// to the rendered links. Proofs survive rendering, not only topology.
    #[must_use]
    pub fn render(&self, net: &Network) -> Network {
        let to_word = |n: &str| self.words.get(n).cloned().unwrap_or_else(|| n.to_owned());
        let mut out = net.map_names(&to_word);
        let foundation = net.foundation().rendered(&self.base, &to_word);
        if !foundation.same_words(net.foundation()) {
            out.set_foundation(Arc::new(foundation));
        }
        out
    }

    /// Render a network in this base back into concept names.
    #[must_use]
    pub fn unrender(&self, net: &Network) -> Network {
        let to_concept = |w: &str| {
            self.concepts
                .get(w)
                .cloned()
                .unwrap_or_else(|| w.to_owned())
        };
        let mut out = net.map_names(&to_concept);
        let foundation = net.foundation().unrendered(&self.base, &to_concept);
        if foundation != *out.foundation() {
            out.set_foundation(Arc::new(foundation));
        }
        out
    }

    /// Lexicon translating `self`'s words into `other`'s words directly.
    #[must_use]
    pub fn compose(&self, other: &Self) -> Self {
        let mut out = Self {
            base: other.base.clone(),
            ..Self::default()
        };
        for (concept, word) in &self.words {
            if let Some(target) = other.words.get(concept) {
                out.words.insert(word.clone(), target.clone());
                out.concepts.insert(target.clone(), word.clone());
            }
        }
        out
    }

    /// Render and verify losslessness.
    #[must_use]
    pub fn check(&self, net: &Network) -> RewriteReport {
        let used: BTreeSet<String> = net.names();
        let missing: Vec<String> = used
            .iter()
            .filter(|n| !n.starts_with('$') && !self.words.contains_key(*n))
            .cloned()
            .collect();
        let renamed = used.len() - missing.len();
        let used_words: BTreeMap<&str, Vec<&str>> =
            used.iter().fold(BTreeMap::new(), |mut acc, n| {
                let w = self.words.get(n).map_or(n.as_str(), String::as_str);
                acc.entry(w).or_default().push(n);
                acc
            });
        let mut ambiguous: Vec<String> = used_words
            .iter()
            .filter(|(_, ns)| ns.len() > 1)
            .map(|(w, _)| (*w).to_owned())
            .collect();
        let rendered = self.render(net);
        // A lexicon that spells two foundation words alike (say `and` and
        // `or`) would make the rendered text unreadable.
        for word in rendered.foundation().collisions() {
            if !net.foundation().collisions().contains(&word) && !ambiguous.contains(&word) {
                ambiguous.push(word);
            }
        }
        ambiguous.sort();
        let back = self.unrender(&rendered);
        let lossless = ambiguous.is_empty()
            && back.duplets() == net.duplets()
            && back.foundation().same_words(net.foundation());
        RewriteReport {
            base: self.base.clone(),
            renamed,
            missing,
            ambiguous,
            structural_hash: net.canonical_hash(Mode::Structural),
            source_hash: net.canonical_hash(Mode::Named),
            rendered_hash: rendered.canonical_hash(Mode::Named),
            lossless,
        }
    }

    /// Render, failing unless the rewriting is lossless.
    pub fn render_lossless(&self, net: &Network) -> Result<(Network, RewriteReport), KernelError> {
        let report = self.check(net);
        if !report.lossless {
            return Err(KernelError::Rewrite(format!(
                "base `{}`: ambiguous words {:?}",
                self.base, report.ambiguous
            )));
        }
        Ok((self.render(net), report))
    }
}

impl Network {
    /// Bases declared in the network: every `X` with `X: lexicon X`.
    #[must_use]
    pub fn lexicon_bases(&self) -> Vec<String> {
        let mut bases: Vec<String> = self
            .instances_of(&self.foundation().term(role::LEXICON))
            .into_iter()
            .filter_map(|t| t.as_name().map(str::to_owned))
            .collect();
        bases.sort();
        bases
    }

    /// The lexicon of `base` declared in this network.
    #[must_use]
    pub fn lexicon(&self, base: &str) -> Lexicon {
        Lexicon::from_network(self, base)
    }
}

#[cfg(test)]
#[path = "../../tests/internal/kernel/rewrite.rs"]
mod tests;

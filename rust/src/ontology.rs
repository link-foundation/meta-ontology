//! Core ontology types and queries.

use std::collections::{BTreeMap, BTreeSet};

use meta_language::LinkNetwork;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::catalog::{ConceptId, Governance, Provenance, Relationship, CURRENT_SCHEMA_VERSION};
use crate::StructuralDefinition;

/// A single concept in the meta-ontology.
///
/// Cycles between concepts are allowed and expected — `thing`, `concept`,
/// and `link` all reference each other in seed data.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Concept {
    /// Stable opaque identity. Names and labels may change without changing it.
    pub id: ConceptId,
    /// Canonical lowercase identifier, e.g. `thing`.
    pub name: String,
    /// Human‑readable label (English by default), e.g. `Thing`.
    pub label: String,
    /// Origin tag: `lino`, `nsm`, `schema`, `owl`, …
    pub origin: String,
    /// NSM category (substantive, quantifier, …) or empty.
    pub category: String,
    /// Allolexes (alternate surface forms in NSM theory).
    pub allolexes: Vec<String>,
    /// Explicit lookup aliases. Unlike NSM allolexes, these must be globally
    /// unambiguous.
    pub aliases: Vec<String>,
    /// All definitions, in insertion order.
    pub definitions: Vec<Definition>,
    /// Ordered, machine-readable definitions alongside the human glosses.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub structural_definitions: Vec<StructuralDefinition>,
    /// Cross‑ontology mappings.
    pub mappings: Vec<Mapping>,
    /// Per‑language exponents loaded from `data/primes/exponents/<lang>.lino`.
    pub exponents: BTreeMap<String, String>,
    /// Evidence describing where this entity came from.
    pub provenance: Provenance,
    /// Ownership, lifecycle, classification, and tags.
    pub governance: Governance,
}

/// One natural‑language definition of a concept.
///
/// A definition is a flat list of words (concept names) — the loader
/// preserves them in document order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Definition {
    /// Ordered concept words used by the definition.
    pub words: Vec<String>,
}

/// A cross‑ontology mapping: the line `mapping schema.Thing` under `thing`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Mapping {
    /// External name as the importers write it: `schema.Thing`, `wd.Q35120`.
    pub external: String,
    /// Relation kind: `~` (equivalent), `<` (narrower), `>` (broader),
    /// or `value_of` (an external property can name values of the local concept).
    pub kind: String,
}

/// In‑memory representation of the meta‑ontology.
///
/// Built by [`crate::loader`] from `.lino` files.
#[derive(Debug, Clone)]
pub struct Ontology {
    /// Version of the public catalog/interchange contract.
    pub(crate) schema_version: u32,
    /// All concepts, keyed by canonical name. `BTreeMap` keeps `names()`
    /// alphabetical without an extra sort.
    pub(crate) concepts: BTreeMap<String, Concept>,
    /// Explicit, typed edges between stable concept identities.
    pub(crate) relationships: Vec<Relationship>,
    /// Words that never need a concept — proper nouns, identifiers, etc.
    pub(crate) allowlist: BTreeSet<String>,
    /// Languages declared in any exponent file.
    pub(crate) languages: BTreeSet<String>,
    /// Normalized links-network representation supplied by `meta-language`.
    pub(crate) network: LinkNetwork,
}

impl Default for Ontology {
    fn default() -> Self {
        Self {
            schema_version: CURRENT_SCHEMA_VERSION,
            concepts: BTreeMap::new(),
            relationships: Vec::new(),
            allowlist: BTreeSet::new(),
            languages: BTreeSet::new(),
            network: LinkNetwork::new(),
        }
    }
}

impl Ontology {
    pub(crate) fn concept_mut_or_insert(
        &mut self,
        name: &str,
        source_uri: &str,
        source_line: usize,
    ) -> &mut Concept {
        self.concepts
            .entry(name.to_string())
            .or_insert_with(|| Concept {
                id: ConceptId::from_name(name),
                name: name.to_string(),
                provenance: Provenance::for_source(source_uri, source_line),
                ..Concept::default()
            })
    }

    /// Iterate every concept name, alphabetically.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.concepts.keys().map(String::as_str)
    }

    /// Look up a concept by name (case sensitive — names are canonical
    /// lowercase identifiers).
    #[must_use]
    pub fn find(&self, name: &str) -> Option<&Concept> {
        self.concepts.get(name)
    }

    /// Number of concepts in the ontology.
    #[must_use]
    pub fn len(&self) -> usize {
        self.concepts.len()
    }

    /// Whether the ontology has no concepts.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.concepts.is_empty()
    }

    /// Iterate the names of concepts referenced by `name`'s definitions
    /// (out‑neighbours in the definition graph).
    ///
    /// Returns resolved prose words followed by structural references. Use
    /// [`Self::definition_edges`] for positions and unresolved references, and
    /// [`Self::validate`] for diagnostics. Unknown names have no neighbors.
    pub fn neighbors<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Concept> + 'a {
        self.concepts
            .get(name)
            .into_iter()
            .flat_map(|c| c.definitions.iter())
            .flat_map(|def| def.words.iter())
            .filter_map(move |word| self.concepts.get(word.as_str()))
            .chain(
                self.definition_edges(name)
                    .filter_map(|edge| self.find(&edge.target)),
            )
    }

    /// Check whether a lower‑cased word is allow‑listed (proper noun,
    /// identifier, version string, etc.).
    #[must_use]
    pub fn is_allowed(&self, word: &str) -> bool {
        self.allowlist.contains(word)
    }

    /// Whether a lower‑cased word is either a known concept (or its
    /// allolex) or on the allow‑list.
    #[must_use]
    pub fn covers(&self, word: &str) -> bool {
        if self.concepts.contains_key(word) || self.is_allowed(word) {
            return true;
        }
        // Match allolexes
        self.concepts
            .values()
            .any(|c| c.allolexes.iter().any(|a| a == word))
    }

    /// Iterate declared languages, including provisional lexicons.
    pub fn languages(&self) -> impl Iterator<Item = &str> {
        self.languages.iter().map(String::as_str)
    }
}

#[cfg(test)]
#[path = "../tests/internal/ontology.rs"]
mod tests;

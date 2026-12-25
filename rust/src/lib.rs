//! Meta‑ontology library.
//!
//! With the default features, loads `.lino` files into an in-memory ontology and exposes
//! lookups and graph traversals. The data layer is a network (cycles
//! allowed), backed by a name → concept map plus a list of
//! parsed links.
//!
//! Disable default features to embed only [`kernel`] without CLI, importer,
//! HTTP, codec, catalog or schema dependencies. Add `importers` for foreign
//! format adapters, or `catalog` for the catalog APIs. The default `cli` and
//! `codec` features preserve the complete application.
//!
//! See `docs/plan/02-library.md` for the design.

#[cfg(feature = "catalog")]
pub mod catalog;
#[cfg(feature = "catalog")]
mod definitions;
#[cfg(feature = "importers")]
pub mod import;
#[cfg(feature = "catalog")]
pub mod ingestion;
pub mod kernel;
#[cfg(feature = "catalog")]
pub mod loader;
#[cfg(feature = "catalog")]
pub mod ontology;
#[cfg(feature = "catalog")]
pub mod surface;
#[cfg(feature = "catalog")]
pub mod words;

#[cfg(all(feature = "catalog", feature = "importers"))]
use import::api as host_api;
#[cfg(all(feature = "catalog", not(feature = "importers")))]
use kernel::api as host_api;

#[cfg(feature = "catalog")]
pub use catalog::{
    CatalogError, ConceptId, Diagnostic, DiagnosticCode, Governance, ImportObjectKind,
    InterchangeDocument, LifecycleState, Provenance, Relationship, ReviewState, ValidationReport,
};
#[cfg(feature = "catalog")]
pub use definitions::{DefinitionEdge, DefinitionNode, StructuralDefinition};
#[cfg(feature = "catalog")]
pub use ontology::{Concept, Definition, Mapping, Ontology};

//! The frozen trust kernel.
//!
//! The kernel hardcodes exactly four capabilities and nothing else:
//!
//! 1. duplet storage and indexing ([`network`], read from text and written
//!    back by [`notation`]);
//! 2. associative pattern matching ([`pattern`], driven by rules that are
//!    themselves data, [`rules`]);
//! 3. cycle-safe bisimulation and canonical normalisation
//!    ([`bisimulation`]);
//! 4. context-relative evaluation ([`prover`]).
//!
//! The words the kernel reacts to while doing so (`and`, `or`, `rule`, the
//! truth values, the bounds) are not hardcoded either: a [`foundation`]
//! binds them, it is data, and the default one can be replaced.
//!
//! Everything else (set theories, type theories, OWL, RDF, merge policies,
//! inference rules, lexicons) lives in `.lino` data under `networks/` and is
//! verified by the self-hosted conformance corpus ([`conformance`]). The JSON
//! command surface ([`api`]) is shared by the CLI, the WASM build and the JS
//! runner so that every runtime can be checked for parity.

pub mod api;
pub mod bisimulation;
pub mod conformance;
pub mod foundation;
mod grounded;
pub mod merge;
pub mod network;
pub mod notation;
pub mod pattern;
pub mod prover;
pub mod rewrite;
pub mod rules;
pub mod term;

pub use bisimulation::{Mode, Partition, Proof, Verdict};
pub use conformance::{run_cases, run_document, Case, Report};
pub use foundation::{Binding, Foundation};
pub use merge::{merge, Conflict, Merged, Plan, Policy};
pub use network::{
    lint, parse_document, parse_duplet, parse_duplet_in, parse_term, redefinitions, Fact,
    KernelError, Network, Redefinition,
};
pub use pattern::Substitution;
pub use prover::{Belnap, Evaluation};
pub use rewrite::{Lexicon, RewriteReport};
pub use rules::{Bounds, Derivation, Rule, Step, Stop};
pub use term::{Duplet, Term};

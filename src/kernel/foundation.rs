//! Redefinable foundations: the vocabulary the kernel reads its data with.
//!
//! The four kernel capabilities are frozen, but none of the *words* they
//! react to is. Which name spells a conjunction, a negation, a rule marker,
//! a merge policy or a truth value, how much work a derivation may do and
//! which evidence counts as a proof are all bindings of a **foundation**,
//! and a foundation is ordinary `.lino` data:
//!
//! ```lino
//! closed-world: foundation closed-world
//!   extends core
//!   evidence-none false
//!   verdict-none refuted
//! ```
//!
//! The first line defines the link: `closed-world` is a foundation. The
//! indented lines describe it: each is a binding `role word`, stored as the
//! anonymous link `(closed-world (role word))`. A binding written as a
//! second definition of the name (`closed-world: evidence-none false`) is
//! an explicit error.
//!
//! The default foundation is [`DEFAULT`] (`core`): it is always active until
//! another one is selected, and it is itself redefinable (a network that
//! declares `core` overrides the host seed binding by binding). This mirrors
//! the `(foundation ...)` registry of `relative-meta-logic`: repeated
//! declarations merge, `extends` inherits, and an unknown foundation is an
//! explicit diagnostic rather than a silent fallback.

use std::fmt::Write as _;
use std::sync::{Arc, OnceLock};

use super::bisimulation::Verdict;
use super::network::{KernelError, Network};
use super::term::Term;

/// Name of the default foundation.
pub const DEFAULT: &str = "core";
/// Type of a foundation, in its definition: `name: foundation name`.
pub const MARKER: &str = "foundation";
/// Inheritance between foundations, a description of the child:
/// `extends parent` indented under its definition.
pub const EXTENDS: &str = "extends";

/// The irreducible capabilities of the host kernel. They are the only
/// `host-primitive` constructs and cannot be redefined by data.
pub const CAPABILITIES: [&str; 4] = [
    "kernel.store",
    "kernel.match",
    "kernel.bisimulate",
    "kernel.evaluate",
];

/// What a role binds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    /// A notation keyword that groups several statements under one name.
    Notation,
    /// A word the evaluator reacts to (negation, markers, policy relations).
    Word,
    /// The name of a context the kernel writes into.
    Context,
    /// A resource bound (a positive whole number).
    Bound,
    /// The name of a truth value.
    Value,
    /// The verdict (`proven`, `refuted`, `unknown`) an evidence state earns.
    Verdict,
}

impl Kind {
    /// Lower-case name used in reports.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Notation => "notation",
            Self::Word => "word",
            Self::Context => "context",
            Self::Bound => "bound",
            Self::Value => "value",
            Self::Verdict => "verdict",
        }
    }
}

/// Role names. A role is a fixed slot of the kernel; the foundation decides
/// which word fills it.
pub mod role {
    /// Keyword that lists several statements of one name (`and`).
    pub const CONJUNCTION: &str = "conjunction";
    /// Keyword that lists alternative statements of one name (`or`).
    pub const DISJUNCTION: &str = "disjunction";
    /// Head of a negated link: `(not goal)`.
    pub const NEGATION: &str = "negation";
    /// Kind of a rule: `r: rule premises conclusions`.
    pub const RULE: &str = "rule";
    /// Kind of a pattern type: `p: pattern shape`.
    pub const PATTERN: &str = "pattern";
    /// Type of a lexicon: `ru: lexicon ru`.
    pub const LEXICON: &str = "lexicon";
    /// Policy relation between two names that cannot hold together.
    pub const EXCLUSIVE: &str = "exclusive";
    /// Policy marker of a relation with at most one target per source.
    pub const FUNCTIONAL: &str = "functional";
    /// Id of the provenance records written by a merge.
    pub const PROVENANCE: &str = "provenance";
    /// Id of the isolation records written by a merge.
    pub const ISOLATED: &str = "isolated";
    /// Id of the conflict records written by a merge.
    pub const CONFLICT: &str = "conflict";
    /// Context that receives derived facts.
    pub const DERIVED: &str = "derived";
    /// Largest number of facts a derivation may hold.
    pub const MAX_FACTS: &str = "max-facts";
    /// Largest number of derivation rounds.
    pub const MAX_ROUNDS: &str = "max-rounds";
    /// Deepest term a rule may build.
    pub const MAX_DEPTH: &str = "max-depth";
    /// Value of a goal with evidence for it only.
    pub const EVIDENCE_FOR: &str = "evidence-for";
    /// Value of a goal with evidence against it only.
    pub const EVIDENCE_AGAINST: &str = "evidence-against";
    /// Value of a goal with evidence both for and against it.
    pub const EVIDENCE_BOTH: &str = "evidence-both";
    /// Value of a goal with no evidence either way.
    pub const EVIDENCE_NONE: &str = "evidence-none";
    /// Verdict of a goal with evidence for it only.
    pub const VERDICT_FOR: &str = "verdict-for";
    /// Verdict of a goal with evidence against it only.
    pub const VERDICT_AGAINST: &str = "verdict-against";
    /// Verdict of a goal with evidence both for and against it.
    pub const VERDICT_BOTH: &str = "verdict-both";
    /// Verdict of a goal with no evidence either way.
    pub const VERDICT_NONE: &str = "verdict-none";
}

/// Every role with its kind and the binding of the host seed. The file
/// `networks/kernel/foundation.lino` states the same bindings as data and
/// the conformance corpus checks that the two agree.
pub const ROLES: [(&str, Kind, &str); 23] = [
    (role::CONJUNCTION, Kind::Notation, "and"),
    (role::DISJUNCTION, Kind::Notation, "or"),
    (role::NEGATION, Kind::Word, "not"),
    (role::RULE, Kind::Word, "rule"),
    (role::PATTERN, Kind::Word, "pattern"),
    (role::LEXICON, Kind::Word, "lexicon"),
    (role::EXCLUSIVE, Kind::Word, "exclusive"),
    (role::FUNCTIONAL, Kind::Word, "functional"),
    (role::PROVENANCE, Kind::Word, "provenance"),
    (role::ISOLATED, Kind::Word, "isolated"),
    (role::CONFLICT, Kind::Word, "conflict"),
    (role::DERIVED, Kind::Context, "derived"),
    (role::MAX_FACTS, Kind::Bound, "10000"),
    (role::MAX_ROUNDS, Kind::Bound, "64"),
    (role::MAX_DEPTH, Kind::Bound, "16"),
    (role::EVIDENCE_FOR, Kind::Value, "true"),
    (role::EVIDENCE_AGAINST, Kind::Value, "false"),
    (role::EVIDENCE_BOTH, Kind::Value, "both"),
    (role::EVIDENCE_NONE, Kind::Value, "neither"),
    (role::VERDICT_FOR, Kind::Verdict, "proven"),
    (role::VERDICT_AGAINST, Kind::Verdict, "refuted"),
    (role::VERDICT_BOTH, Kind::Verdict, "unknown"),
    (role::VERDICT_NONE, Kind::Verdict, "unknown"),
];

/// Where a binding comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Status {
    /// The host seed: no data has (re)defined the role.
    HostSeed,
    /// Declared by a foundation in data, agreeing with the host seed.
    LinksDefined,
    /// Declared by a foundation in data, replacing the host seed.
    UserOverridden,
}

impl Status {
    /// Lower-case name used in reports.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::HostSeed => "host-seed",
            Self::LinksDefined => "links-defined",
            Self::UserOverridden => "user-overridden",
        }
    }
}

/// One role of a foundation with the word bound to it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Binding {
    /// Role name.
    pub role: &'static str,
    /// What the role binds.
    pub kind: Kind,
    /// The bound word.
    pub value: String,
    /// Foundation whose declaration supplied the word (`host` for the seed).
    pub defined_by: String,
    /// Provenance class of the binding.
    pub status: Status,
}

/// A resolved foundation: every role bound to a word.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Foundation {
    name: String,
    lineage: Vec<String>,
    bindings: Vec<Binding>,
    bounds: [usize; 3],
    verdicts: [Verdict; 4],
}

/// Name of the pseudo-foundation that owns the host seed bindings.
const HOST: &str = "host";

fn parse_verdict(word: &str) -> Option<Verdict> {
    match word {
        "proven" => Some(Verdict::Proven),
        "refuted" => Some(Verdict::Refuted),
        "unknown" => Some(Verdict::Unknown),
        _ => None,
    }
}

impl Default for Foundation {
    fn default() -> Self {
        Self::seed()
    }
}

impl Foundation {
    /// The host seed: the simple default `core` foundation, with every role
    /// bound to its English word.
    #[must_use]
    pub fn seed() -> Self {
        let bindings = ROLES
            .iter()
            .map(|&(role, kind, value)| Binding {
                role,
                kind,
                value: value.to_owned(),
                defined_by: HOST.to_owned(),
                status: Status::HostSeed,
            })
            .collect();
        let mut out = Self {
            name: DEFAULT.to_owned(),
            lineage: vec![DEFAULT.to_owned()],
            bindings,
            bounds: [0; 3],
            verdicts: [Verdict::Unknown; 4],
        };
        out.refresh().expect("the host seed is well formed");
        out
    }

    /// The shared default foundation.
    #[must_use]
    pub fn core() -> Arc<Self> {
        static CORE: OnceLock<Arc<Foundation>> = OnceLock::new();
        Arc::clone(CORE.get_or_init(|| Arc::new(Self::seed())))
    }

    /// Names of the foundations declared in `registry`, plus the default.
    #[must_use]
    pub fn registered(registry: &Network) -> Vec<String> {
        Self::registered_in(&[registry])
    }

    /// Like [`Self::registered`], over several registries.
    #[must_use]
    pub fn registered_in(registries: &[&Network]) -> Vec<String> {
        let marker = Term::name(MARKER);
        let mut names: Vec<String> = registries
            .iter()
            .flat_map(|r| r.with_source(&marker))
            .filter(|f| f.duplet.id == f.duplet.target)
            .filter_map(|f| f.duplet.id.as_name().map(str::to_owned))
            .collect();
        names.push(DEFAULT.to_owned());
        names.sort();
        names.dedup();
        names
    }

    /// What the registries say of the foundation `name`: whether it is
    /// defined (`name: foundation name`), and the `(role word)` bindings
    /// that describe it, in registry order.
    ///
    /// A binding is a description of `name` in a context that defines it:
    /// what other networks say of the same name (a word `small` of a
    /// grammar or of an imported text, say) does not change the
    /// foundation. To redefine a foundation in another network, define it
    /// there too and describe it there.
    fn declarations(
        registries: &[&Network],
        name: &str,
    ) -> Result<(bool, Vec<(Term, Term)>), KernelError> {
        let id = Term::name(name);
        let marker = Term::name(MARKER);
        let contexts: Vec<&str> = registries
            .iter()
            .flat_map(|r| r.with_id(&id))
            .filter(|f| f.duplet.source == marker && f.duplet.target == id)
            .map(|f| &*f.context)
            .collect();
        let mut out: Vec<(Term, Term)> = Vec::new();
        if contexts.is_empty() {
            return Ok((false, out));
        }
        for registry in registries {
            if let Some(f) = registry
                .with_id(&id)
                .find(|f| f.duplet.source != marker || f.duplet.target != id)
            {
                return Err(KernelError::Invalid(format!(
                    "foundation `{name}` is defined a second time as `{}`; a foundation is defined \
                     once, `{name}: {MARKER} {name}`, and a binding describes it: write \
                     `{} {}` on an indented line under it",
                    f.duplet, f.duplet.source, f.duplet.target
                )));
            }
            for f in registry.with_source(&id) {
                if !f.duplet.is_anonymous() || !contexts.contains(&&*f.context) {
                    continue;
                }
                let Term::Pair(role, word) = &f.duplet.target else {
                    return Err(KernelError::Invalid(format!(
                        "foundation `{name}` is described by `{}`, which is not a binding \
                         `role word`",
                        f.duplet.target
                    )));
                };
                let pair = ((**role).clone(), (**word).clone());
                if !out.contains(&pair) {
                    out.push(pair);
                }
            }
        }
        Ok((true, out))
    }

    /// Resolve `name` against the declarations in `registry`.
    ///
    /// The default foundation always resolves (to the host seed, overridden
    /// by whatever `registry` declares for it). Any other name must be
    /// declared, otherwise the result is [`KernelError::NotFound`] listing
    /// the known foundations. Inheritance is cycle-safe: a foundation that
    /// (transitively) extends itself simply stops at the repetition.
    pub fn resolve(name: &str, registry: &Network) -> Result<Self, KernelError> {
        Self::resolve_in(name, &[registry])
    }

    /// Like [`Self::resolve`], over several registries read as one: the
    /// declarations of a name are collected from all of them, in order.
    pub fn resolve_in(name: &str, registries: &[&Network]) -> Result<Self, KernelError> {
        let registry = registries;
        let mut out = Self::seed();
        name.clone_into(&mut out.name);
        out.lineage.clear();
        let mut stack = Vec::new();
        out.overlay(name, registry, &mut stack)?;
        if !out.lineage.iter().any(|n| n == DEFAULT) {
            out.lineage.push(DEFAULT.to_owned());
        }
        out.refresh()?;
        Ok(out)
    }

    /// Apply the declarations of `name` (parents first, own bindings last).
    fn overlay(
        &mut self,
        name: &str,
        registry: &[&Network],
        stack: &mut Vec<String>,
    ) -> Result<(), KernelError> {
        if stack.iter().any(|n| n == name) {
            return Ok(());
        }
        let (declared, facts) = Self::declarations(registry, name)?;
        if !declared {
            if name == DEFAULT {
                if !self.lineage.iter().any(|n| n == DEFAULT) {
                    self.lineage.push(DEFAULT.to_owned());
                }
                return Ok(());
            }
            return Err(KernelError::NotFound(format!(
                "foundation `{name}` is not declared; known foundations: {}",
                Self::registered_in(registry).join(", ")
            )));
        }
        stack.push(name.to_owned());
        for (source, target) in &facts {
            if source.as_name() == Some(EXTENDS) {
                let parent = target.as_name().ok_or_else(|| {
                    KernelError::Invalid(format!(
                        "foundation `{name}` extends `{target}`, which is not a name"
                    ))
                })?;
                self.overlay(parent, registry, stack)?;
            }
        }
        if !self.lineage.iter().any(|n| n == name) {
            self.lineage.insert(0, name.to_owned());
        }
        for (source, target) in facts {
            let Some(role) = source.as_name() else {
                return Err(KernelError::Invalid(format!(
                    "foundation `{name}` binds `{source}`, which is not a role name"
                )));
            };
            if role == EXTENDS {
                continue;
            }
            let Some(binding) = self.bindings.iter_mut().find(|b| b.role == role) else {
                let known: Vec<&str> = ROLES.iter().map(|r| r.0).collect();
                return Err(KernelError::Invalid(format!(
                    "foundation `{name}` binds unknown role `{role}`; roles: {}",
                    known.join(", ")
                )));
            };
            let Some(word) = target.as_name().filter(|w| !w.starts_with('$')) else {
                return Err(KernelError::Invalid(format!(
                    "foundation `{name}` binds role `{role}` to `{target}`, which is not a plain name"
                )));
            };
            word.clone_into(&mut binding.value);
            name.clone_into(&mut binding.defined_by);
        }
        stack.pop();
        Ok(())
    }

    /// Validate the bindings and recompute the derived tables.
    fn refresh(&mut self) -> Result<(), KernelError> {
        let name = self.name.clone();
        for (binding, seed) in self.bindings.iter_mut().zip(ROLES.iter()) {
            binding.status = if binding.value != seed.2 {
                Status::UserOverridden
            } else if binding.defined_by == HOST {
                Status::HostSeed
            } else {
                Status::LinksDefined
            };
        }
        for (slot, role) in [role::MAX_FACTS, role::MAX_ROUNDS, role::MAX_DEPTH]
            .into_iter()
            .enumerate()
        {
            let word = self.word(role);
            self.bounds[slot] = word.parse().ok().filter(|n| *n > 0).ok_or_else(|| {
                KernelError::Invalid(format!(
                    "foundation `{name}` binds `{role}` to `{word}`, which is not a positive whole number"
                ))
            })?;
        }
        for (slot, role) in [
            role::VERDICT_FOR,
            role::VERDICT_AGAINST,
            role::VERDICT_BOTH,
            role::VERDICT_NONE,
        ]
        .into_iter()
        .enumerate()
        {
            let word = self.word(role);
            self.verdicts[slot] = parse_verdict(word).ok_or_else(|| {
                KernelError::Invalid(format!(
                    "foundation `{name}` binds `{role}` to `{word}`; verdicts are proven, refuted and unknown"
                ))
            })?;
        }
        if self.word(role::CONJUNCTION) == self.word(role::DISJUNCTION) {
            return Err(KernelError::Invalid(format!(
                "foundation `{name}` binds conjunction and disjunction to the same word `{}`",
                self.word(role::CONJUNCTION)
            )));
        }
        Ok(())
    }

    /// Name of the foundation.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The foundation followed by everything it inherits from, nearest first.
    #[must_use]
    pub fn lineage(&self) -> &[String] {
        &self.lineage
    }

    /// Every binding, in role order.
    #[must_use]
    pub fn bindings(&self) -> &[Binding] {
        &self.bindings
    }

    /// The word bound to `role`, or `None` when `role` is not one of
    /// [`ROLES`]. This is the lookup for a role name that comes from data.
    #[must_use]
    pub fn try_word(&self, role: &str) -> Option<&str> {
        self.bindings
            .iter()
            .find(|b| b.role == role)
            .map(|b| b.value.as_str())
    }

    /// The word bound to `role`, for a role named by a constant of [`role`].
    ///
    /// # Panics
    ///
    /// Panics when `role` is not one of [`ROLES`]; use [`Self::try_word`]
    /// for a role name that is not known to be one.
    #[must_use]
    pub fn word(&self, role: &str) -> &str {
        self.try_word(role)
            .unwrap_or_else(|| panic!("unknown foundation role `{role}`"))
    }

    /// The word bound to `role` as a term.
    #[must_use]
    pub fn term(&self, role: &str) -> Term {
        Term::name(self.word(role))
    }

    /// Default resource bounds: facts, rounds, depth.
    #[must_use]
    pub const fn bounds(&self) -> [usize; 3] {
        self.bounds
    }

    /// Verdicts earned by evidence for, against, both and none.
    #[must_use]
    pub const fn verdicts(&self) -> [Verdict; 4] {
        self.verdicts
    }

    /// True when every role still has its seed word.
    #[must_use]
    pub fn is_seed(&self) -> bool {
        self.bindings
            .iter()
            .zip(ROLES.iter())
            .all(|(b, seed)| b.value == seed.2)
    }

    /// The same foundation with every vocabulary word renamed by `f`
    /// (bounds and verdicts are not words and stay as they are). This is
    /// what keeps rules, policies and negations operative after a network
    /// is rendered into another language base. The name is kept; use
    /// [`Self::rendered`] to obtain a separately named foundation.
    #[must_use]
    pub fn map_names(&self, f: &dyn Fn(&str) -> String) -> Self {
        let mut out = self.clone();
        for (binding, seed) in out.bindings.iter_mut().zip(ROLES.iter()) {
            if !matches!(binding.kind, Kind::Bound | Kind::Verdict) {
                binding.value = f(&binding.value);
            }
            binding.status = if binding.value != seed.2 {
                Status::UserOverridden
            } else if binding.defined_by == HOST {
                Status::HostSeed
            } else {
                Status::LinksDefined
            };
        }
        out
    }

    /// True when both foundations bind every role to the same word.
    #[must_use]
    pub fn same_words(&self, other: &Self) -> bool {
        self.bindings
            .iter()
            .zip(other.bindings.iter())
            .all(|(a, b)| a.value == b.value)
    }

    /// This foundation rendered into the language base `base`: the words
    /// renamed by `f`, under the name `name.base`. When `f` changes no word
    /// the foundation is returned as it is.
    #[must_use]
    pub fn rendered(&self, base: &str, f: &dyn Fn(&str) -> String) -> Self {
        let mut out = self.map_names(f);
        if !out.same_words(self) {
            out.name = format!("{}.{base}", self.name);
            out.lineage.insert(0, out.name.clone());
        }
        out
    }

    /// Inverse of [`Self::rendered`]: the words renamed back by `f`, and
    /// the `.base` suffix dropped from the name when it is there.
    #[must_use]
    pub fn unrendered(&self, base: &str, f: &dyn Fn(&str) -> String) -> Self {
        let mut out = self.map_names(f);
        let suffix = format!(".{base}");
        if let Some(parent) = self.name.strip_suffix(&suffix) {
            if out.lineage.first() == Some(&self.name) && out.lineage.len() > 1 {
                out.lineage.remove(0);
                parent.clone_into(&mut out.name);
            }
        }
        out
    }

    /// Roles whose words collide: two roles bound to one word. A foundation
    /// resolved from declarations never has colliding notation words; a
    /// renaming through a non-injective lexicon can produce them.
    #[must_use]
    pub fn collisions(&self) -> Vec<String> {
        let mut seen: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
        for b in &self.bindings {
            if !matches!(b.kind, Kind::Bound | Kind::Verdict | Kind::Value) {
                *seen.entry(b.value.as_str()).or_insert(0) += 1;
            }
        }
        seen.into_iter()
            .filter(|(_, n)| *n > 1)
            .map(|(w, _)| w.to_owned())
            .collect()
    }

    /// The foundation as a `.lino` declaration that resolves back to it.
    #[must_use]
    pub fn to_lino(&self) -> String {
        let mut out = String::new();
        let _ = writeln!(out, "{0}: {MARKER} {0}", self.name);
        for binding in &self.bindings {
            let _ = writeln!(out, "  {} {}", binding.role, binding.value);
        }
        out
    }

    /// Deterministic plain-text report, identical on every runtime.
    #[must_use]
    pub fn report(&self, registries: &[&Network]) -> String {
        let mut out = String::new();
        let _ = writeln!(out, "foundation {}", self.name);
        let _ = writeln!(out, "lineage {}", self.lineage.join(" "));
        let _ = writeln!(
            out,
            "registered {}",
            Self::registered_in(registries).join(" ")
        );
        for capability in CAPABILITIES {
            let _ = writeln!(out, "capability {capability} host-primitive");
        }
        for b in &self.bindings {
            let _ = writeln!(
                out,
                "role {} {} {} {} {}",
                b.role,
                b.kind.as_str(),
                b.value,
                b.status.as_str(),
                b.defined_by
            );
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_is_the_host_seed() {
        let core = Foundation::core();
        assert_eq!(core.name(), "core");
        assert_eq!(core.word(role::CONJUNCTION), "and");
        assert_eq!(core.word(role::NEGATION), "not");
        assert_eq!(core.try_word(role::NEGATION), Some("not"));
        assert_eq!(core.try_word("no-such-role"), None);
        assert_eq!(core.bounds(), [10_000, 64, 16]);
        assert_eq!(
            core.verdicts(),
            [
                Verdict::Proven,
                Verdict::Refuted,
                Verdict::Unknown,
                Verdict::Unknown
            ]
        );
        assert!(core.is_seed());
        assert!(core.bindings().iter().all(|b| b.status == Status::HostSeed));
        let empty = Network::new();
        assert_eq!(Foundation::resolve("core", &empty).unwrap(), *core);
        assert_eq!(Foundation::registered(&empty), ["core"]);
    }

    #[test]
    fn the_seed_declaration_resolves_back_to_the_seed() {
        let seed = Foundation::seed();
        let net = Network::from_lino("f", &seed.to_lino()).unwrap();
        let resolved = Foundation::resolve("core", &net).unwrap();
        assert!(resolved.is_seed());
        assert!(resolved
            .bindings()
            .iter()
            .all(|b| b.status == Status::LinksDefined && b.defined_by == "core"));
    }

    #[test]
    fn foundations_extend_and_override() {
        let net = Network::from_lino(
            "f",
            "closed-world: foundation closed-world\n  extends core\n  evidence-none false\n  verdict-none refuted\nstrict: foundation strict\n  extends closed-world\n  max-rounds 8\n",
        )
        .unwrap();
        let strict = Foundation::resolve("strict", &net).unwrap();
        assert_eq!(strict.lineage(), ["strict", "closed-world", "core"]);
        assert_eq!(strict.word(role::EVIDENCE_NONE), "false");
        assert_eq!(strict.verdicts()[3], Verdict::Refuted);
        assert_eq!(strict.bounds(), [10_000, 8, 16]);
        assert!(!strict.is_seed());
        let by = |role: &str| {
            let b = strict.bindings().iter().find(|b| b.role == role).unwrap();
            (b.defined_by.clone(), b.status)
        };
        assert_eq!(
            by(role::EVIDENCE_NONE),
            ("closed-world".to_owned(), Status::UserOverridden)
        );
        assert_eq!(
            by(role::MAX_ROUNDS),
            ("strict".to_owned(), Status::UserOverridden)
        );
        assert_eq!(by(role::RULE), ("host".to_owned(), Status::HostSeed));
        assert_eq!(
            Foundation::registered(&net),
            ["closed-world", "core", "strict"]
        );
        let report = strict.report(&[&net]);
        assert!(report.starts_with("foundation strict\nlineage strict closed-world core\n"));
        assert!(report.contains("capability kernel.store host-primitive\n"));
        assert!(report.contains("role max-rounds bound 8 user-overridden strict\n"));
    }

    #[test]
    fn the_default_itself_is_redefinable() {
        let net = Network::from_lino("f", "core: foundation core\n  max-depth 4\n").unwrap();
        let core = Foundation::resolve("core", &net).unwrap();
        assert_eq!(core.bounds(), [10_000, 64, 4]);
        assert_eq!(core.lineage(), ["core"]);
    }

    #[test]
    fn cyclic_inheritance_terminates() {
        let net = Network::from_lino(
            "f",
            "a: foundation a\n  extends b\n  negation no\nb: foundation b\n  extends a\n  rule law\n",
        )
        .unwrap();
        let a = Foundation::resolve("a", &net).unwrap();
        assert_eq!(a.word(role::NEGATION), "no");
        assert_eq!(a.word(role::RULE), "law");
        assert_eq!(a.lineage(), ["a", "b", "core"]);
    }

    #[test]
    fn broken_declarations_are_explicit_errors() {
        let net = Network::from_lino(
            "f",
            "typo: foundation typo\n  negatoin no\nbad-bound: foundation bad-bound\n  max-facts many\nbad-verdict: foundation bad-verdict\n  verdict-for maybe\nsame: foundation same\n  disjunction and\norphan: foundation orphan\n  extends nowhere\n",
        )
        .unwrap();
        let err = |name: &str| Foundation::resolve(name, &net).unwrap_err().to_string();
        assert!(err("missing").contains("foundation `missing` is not declared"));
        assert!(err("missing").contains("known foundations: bad-bound, bad-verdict, core"));
        assert!(err("typo").contains("unknown role `negatoin`"));
        assert!(err("bad-bound").contains("not a positive whole number"));
        assert!(err("bad-verdict").contains("verdicts are proven, refuted and unknown"));
        assert!(err("same").contains("same word `and`"));
        assert!(err("orphan").contains("foundation `nowhere` is not declared"));
        let twice = Network::from_lino("f", "old: foundation old\nold: negation no\n").unwrap();
        let message = Foundation::resolve("old", &twice).unwrap_err().to_string();
        assert!(message.contains("defined a second time as `old: negation no`"));
        assert!(message.contains("write `negation no` on an indented line under it"));
        let word = Network::from_lino("f", "odd: foundation odd\n  strange\n").unwrap();
        let message = Foundation::resolve("odd", &word).unwrap_err().to_string();
        assert!(message.contains("described by `strange`, which is not a binding"));
    }

    #[test]
    fn renaming_keeps_bounds_and_verdicts() {
        let core = Foundation::seed();
        let ru = core.map_names(&|n| match n {
            "and" => "и".to_owned(),
            "rule" => "правило".to_owned(),
            other => other.to_owned(),
        });
        assert_eq!(ru.word(role::CONJUNCTION), "и");
        assert_eq!(ru.word(role::RULE), "правило");
        assert_eq!(ru.bounds(), core.bounds());
        assert_eq!(ru.verdicts(), core.verdicts());
    }
}

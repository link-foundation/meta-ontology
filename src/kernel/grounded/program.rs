//! Decoding and bounded replay of a duplet program in one selected frame.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::graph::{Id, Poles};
use super::{invalid, MAX_LINKS};
use crate::kernel::network::KernelError;

const MAX_PATTERN_DEPTH: usize = 32;
const MAX_RULE_TERMS: usize = 32;
type Binding = BTreeMap<Id, Id>;

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Receipt {
    digest: String,
    steps: Vec<Step>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Step {
    rule: Id,
    premises: Vec<Id>,
    binding: Binding,
    conclusion: usize,
    fact: Id,
}

pub(super) struct Budget {
    pub(super) rounds: usize,
    pub(super) work: usize,
}

impl Budget {
    fn tick(&mut self) -> Result<(), KernelError> {
        self.work = self
            .work
            .checked_sub(1)
            .ok_or_else(|| invalid("RESOURCE_LIMIT: rule work"))?;
        Ok(())
    }
}

enum Pattern {
    Literal(Id),
    Variable(Id),
    Pair(Box<[Self; 2]>),
}

impl Pattern {
    fn decode(
        code: Id,
        poles: &[Poles],
        grammar: Grammar,
        budget: &mut Budget,
        depth: usize,
    ) -> Result<Self, KernelError> {
        if depth == MAX_PATTERN_DEPTH {
            return Err(invalid("INVALID_RULE: cyclic or too deeply nested pattern"));
        }
        budget.tick()?;
        let [tag, payload] = poles[code];
        if tag == grammar.literal {
            Ok(Self::Literal(payload))
        } else if tag == grammar.variable {
            Ok(Self::Variable(payload))
        } else if tag == grammar.pair {
            let [a, b] = poles[payload];
            Ok(Self::Pair(Box::new([
                Self::decode(a, poles, grammar, budget, depth + 1)?,
                Self::decode(b, poles, grammar, budget, depth + 1)?,
            ])))
        } else {
            Err(invalid("INVALID_RULE: unknown pattern tag"))
        }
    }

    fn variables(&self, out: &mut BTreeSet<Id>) {
        match self {
            Self::Variable(v) => {
                out.insert(*v);
            }
            Self::Pair(children) => {
                for child in &**children {
                    child.variables(out);
                }
            }
            Self::Literal(_) => (),
        }
    }

    fn matches(
        &self,
        id: Id,
        poles: &[Poles],
        binding: &mut Binding,
        budget: &mut Budget,
    ) -> Result<bool, KernelError> {
        budget.tick()?;
        Ok(match self {
            Self::Literal(value) => id == *value,
            Self::Variable(v) => *binding.entry(*v).or_insert(id) == id,
            Self::Pair(children) => {
                let [a, b] = poles[id];
                children[0].matches(a, poles, binding, budget)?
                    && children[1].matches(b, poles, binding, budget)?
            }
        })
    }

    fn instantiate(
        &self,
        binding: &Binding,
        store: &mut Store,
        budget: &mut Budget,
    ) -> Result<Id, KernelError> {
        budget.tick()?;
        match self {
            Self::Literal(value) => Ok(*value),
            Self::Variable(v) => Ok(binding[v]),
            Self::Pair(children) => {
                let a = children[0].instantiate(binding, store, budget)?;
                let b = children[1].instantiate(binding, store, budget)?;
                store.intern([a, b])
            }
        }
    }
}

struct Rule {
    premises: Vec<Pattern>,
    conclusions: Vec<Pattern>,
}

#[derive(Clone, Copy)]
struct Grammar {
    nil: Id,
    literal: Id,
    variable: Id,
    pair: Id,
    rule: Id,
}

struct Typing {
    declares: Id,
    member: Id,
    subtype: Id,
    types: BTreeSet<Id>,
}

impl Typing {
    fn check(&self, store: &Store, fact: Id) -> Result<(), KernelError> {
        let [tag, payload] = store.poles[fact];
        if !(tag == self.member || tag == self.subtype) {
            return Ok(());
        }
        let [a, b] = store.poles[payload];
        if !self.types.contains(&b) || (tag == self.subtype && !self.types.contains(&a)) {
            return Err(invalid(
                "INVALID_FACT: membership or subtype uses an undeclared type",
            ));
        }
        Ok(())
    }
}

struct Store {
    poles: Vec<Poles>,
    index: BTreeMap<Poles, Id>,
}

impl Store {
    fn new(poles: Vec<Poles>) -> Result<Self, KernelError> {
        let index: BTreeMap<_, _> = poles.iter().copied().zip(0..).collect();
        if index.len() != poles.len() {
            return Err(invalid(
                "INVALID_PROFILE: executable pairs need unique occurrences",
            ));
        }
        Ok(Self { poles, index })
    }

    fn intern(&mut self, poles: Poles) -> Result<Id, KernelError> {
        if let Some(&id) = self.index.get(&poles) {
            return Ok(id);
        }
        if self.poles.len() == MAX_LINKS {
            return Err(invalid("RESOURCE_LIMIT: generated links"));
        }
        let id = self.poles.len();
        self.poles.push(poles);
        self.index.insert(poles, id);
        Ok(id)
    }

    fn r1(&self, root: Id) -> Result<(Grammar, Typing), KernelError> {
        let invalid_basis = || invalid("INVALID_PROFILE: incomplete or ambiguous R1 basis");
        if self.poles[root] != [root, root] {
            return Err(invalid(
                "INVALID_PROFILE: R1 needs a fully self-incident anchor",
            ));
        }
        let one = |first: bool| {
            let mut candidates = self.poles.iter().enumerate().filter_map(|(id, &ends)| {
                let expected = if first { [id, root] } else { [root, id] };
                (id != root && ends == expected).then_some(id)
            });
            let id = candidates.next().ok_or_else(invalid_basis)?;
            if candidates.next().is_some() {
                return Err(invalid_basis());
            }
            Ok(id)
        };
        let find = |ends| self.index.get(&ends).copied().ok_or_else(invalid_basis);
        let mut code = find([one(true)?, one(false)?])?;
        let mut chain = Vec::new();
        for _ in 0..15 {
            code = find([root, code])?;
            chain.push(code);
        }
        Ok((
            Grammar {
                nil: root,
                literal: chain[11],
                variable: chain[12],
                pair: chain[13],
                rule: chain[14],
            },
            Typing {
                declares: chain[4],
                member: chain[2],
                subtype: chain[3],
                types: BTreeSet::new(),
            },
        ))
    }

    fn list(&self, mut id: Id, nil: Id, budget: &mut Budget) -> Result<Vec<Id>, KernelError> {
        let mut items = Vec::new();
        let mut seen = BTreeSet::new();
        while id != nil {
            budget.tick()?;
            if !seen.insert(id) {
                return Err(invalid("INVALID_PROGRAM: cyclic list"));
            }
            let [item, tail] = self.poles[id];
            if item == nil {
                return Err(invalid("INVALID_PROGRAM: list item equals terminator"));
            }
            items.push(item);
            id = tail;
        }
        Ok(items)
    }

    fn grammar(
        &self,
        nil: Id,
        descriptor: Id,
        budget: &mut Budget,
    ) -> Result<Grammar, KernelError> {
        let tags = self.list(descriptor, nil, budget)?;
        let [literal, variable, pair, rule] = tags.as_slice() else {
            return Err(invalid("INVALID_PROFILE: grammar needs four tags"));
        };
        if tags.iter().collect::<BTreeSet<_>>().len() != tags.len() {
            return Err(invalid("INVALID_PROFILE: grammar tags must be distinct"));
        }
        Ok(Grammar {
            nil,
            literal: *literal,
            variable: *variable,
            pair: *pair,
            rule: *rule,
        })
    }

    fn rule(&self, body: Id, g: Grammar, budget: &mut Budget) -> Result<Rule, KernelError> {
        let decode = |head, budget: &mut Budget| {
            let items = self.list(head, g.nil, budget)?;
            if items.len() > MAX_RULE_TERMS {
                return Err(invalid("INVALID_RULE: too many patterns"));
            }
            items
                .into_iter()
                .map(|code| Pattern::decode(code, &self.poles, g, budget, 0))
                .collect::<Result<Vec<_>, _>>()
        };
        let [premises, conclusions] = self.poles[body];
        let premises = decode(premises, budget)?;
        let conclusions = decode(conclusions, budget)?;
        let mut bound = BTreeSet::new();
        for pat in &premises {
            pat.variables(&mut bound);
        }
        let mut outputs = BTreeSet::new();
        for pat in &conclusions {
            pat.variables(&mut outputs);
        }
        if !outputs.is_subset(&bound) || conclusions.is_empty() {
            return Err(invalid(
                "INVALID_RULE: unbound output variable or empty output",
            ));
        }
        Ok(Rule {
            premises,
            conclusions,
        })
    }
}

/// A selected theory and its initial admissions.
pub(super) struct Program {
    store: Store,
    rules: BTreeMap<Id, Rule>,
    facts: BTreeSet<Id>,
    typing: Option<Typing>,
    digest: String,
}

impl Program {
    pub(super) fn read(
        poles: Vec<Poles>,
        names: &[String],
        nil: Id,
        grammar: Option<Id>,
        marker: Id,
        package: Id,
        budget: &mut Budget,
    ) -> Result<Self, KernelError> {
        let [context, entries] = poles[package];
        if context != marker {
            return Err(invalid(
                "INVALID_PROGRAM: package belongs to another context",
            ));
        }
        // Pin numeric IDs to this named package, resolved frame and grammar.
        let pinned =
            serde_json::to_vec(&("grounded-v1", names, &poles, nil, grammar, marker, package))
                .map_err(|error| invalid(error.to_string()))?;
        let digest = format!("{:x}", Sha256::digest(pinned));

        let store = Store::new(poles)?;
        let (g, mut typing) = if let Some(id) = grammar {
            (store.grammar(nil, id, budget)?, None)
        } else {
            let (grammar, typing) = store.r1(nil)?;
            (grammar, Some(typing))
        };
        let mut facts = BTreeSet::new();
        let mut rules = BTreeMap::new();
        for entry in store.list(entries, nil, budget)? {
            let [context, payload] = store.poles[entry];
            if context != marker {
                return Err(invalid(
                    "INVALID_PROGRAM: admission belongs to another context",
                ));
            }
            let [tag, body] = store.poles[payload];
            if tag == g.rule {
                if let std::collections::btree_map::Entry::Vacant(slot) = rules.entry(payload) {
                    slot.insert(store.rule(body, g, budget)?);
                }
            } else {
                facts.insert(payload);
            }
        }
        if let Some(typing) = &mut typing {
            typing.types = facts
                .iter()
                .filter_map(|&id| {
                    let [tag, payload] = store.poles[id];
                    (tag == typing.declares).then_some(payload)
                })
                .collect();
            for &fact in &facts {
                typing.check(&store, fact)?;
            }
        }
        Ok(Self {
            store,
            rules,
            facts,
            typing,
            digest,
        })
    }

    pub(super) fn run(&mut self, budget: &mut Budget) -> Result<Receipt, KernelError> {
        let mut steps = Vec::new();
        for _ in 0..budget.rounds {
            let before = steps.len();
            let snapshot: Vec<_> = self.facts.iter().copied().collect();
            for (&id, rule) in &self.rules {
                let mut join = Join {
                    id,
                    rule,
                    snapshot: &snapshot,
                    facts: &mut self.facts,
                    store: &mut self.store,
                    typing: self.typing.as_ref(),
                    steps: &mut steps,
                    budget,
                };
                join.visit(&Binding::new(), &mut Vec::new())?;
            }
            if before == steps.len() {
                return Ok(Receipt {
                    digest: self.digest.clone(),
                    steps,
                });
            }
        }
        Err(invalid("RESOURCE_LIMIT: rule rounds"))
    }

    /// Check only the supplied rule steps. The checker performs no search.
    pub(super) fn verify(
        &mut self,
        receipt: &Receipt,
        budget: &mut Budget,
    ) -> Result<(), KernelError> {
        if receipt.digest != self.digest {
            return Err(invalid("INVALID_PROOF: theory digest differs"));
        }
        for step in &receipt.steps {
            budget.tick()?;
            let rule = self
                .rules
                .get(&step.rule)
                .ok_or_else(|| invalid("INVALID_PROOF: unadmitted rule"))?;
            let conclusion = rule
                .conclusions
                .get(step.conclusion)
                .ok_or_else(|| invalid("INVALID_PROOF: unknown conclusion"))?;
            if step.premises.len() != rule.premises.len() {
                return Err(invalid("INVALID_PROOF: incorrect premise count"));
            }
            let mut binding = Binding::new();
            for (&fact, pattern) in step.premises.iter().zip(&rule.premises) {
                if !self.facts.contains(&fact)
                    || !pattern.matches(fact, &self.store.poles, &mut binding, budget)?
                {
                    return Err(invalid("INVALID_PROOF: unsupported premise"));
                }
            }
            if step.binding != binding {
                return Err(invalid("INVALID_PROOF: incorrect substitution"));
            }
            let result = conclusion.instantiate(&binding, &mut self.store, budget)?;
            if result != step.fact || !self.facts.insert(result) {
                return Err(invalid("INVALID_PROOF: incorrect or duplicate conclusion"));
            }
            if let Some(typing) = &self.typing {
                typing.check(&self.store, result)?;
            }
        }
        Ok(())
    }

    pub(super) fn contains(&self, id: Id) -> bool {
        self.facts.contains(&id)
    }

    pub(super) fn supports_relation(&self, tag: Id, left: Id, right: Id) -> bool {
        self.store
            .index
            .get(&[left, right])
            .and_then(|&pair| self.store.index.get(&[tag, pair]))
            .is_some_and(|id| self.contains(*id))
    }

    pub(super) fn objects(&self, tag: Id, subject: Id) -> BTreeSet<Id> {
        self.facts
            .iter()
            .filter_map(|&id| {
                let [role, pair] = self.store.poles[id];
                let [left, right] = self.store.poles[pair];
                (role == tag && left == subject).then_some(right)
            })
            .collect()
    }

    pub(super) fn counts(&self) -> (usize, usize) {
        (self.store.poles.len(), self.facts.len())
    }
}

struct Join<'a> {
    id: Id,
    rule: &'a Rule,
    snapshot: &'a [Id],
    facts: &'a mut BTreeSet<Id>,
    store: &'a mut Store,
    typing: Option<&'a Typing>,
    steps: &'a mut Vec<Step>,
    budget: &'a mut Budget,
}

impl Join<'_> {
    fn visit(&mut self, binding: &Binding, witnesses: &mut Vec<Id>) -> Result<(), KernelError> {
        self.budget.tick()?;
        if let Some(pattern) = self.rule.premises.get(witnesses.len()) {
            for &fact in self.snapshot {
                let mut next = binding.clone();
                if pattern.matches(fact, &self.store.poles, &mut next, self.budget)? {
                    witnesses.push(fact);
                    self.visit(&next, witnesses)?;
                    witnesses.pop();
                }
            }
        } else {
            for (conclusion, output) in self.rule.conclusions.iter().enumerate() {
                let fact = output.instantiate(binding, self.store, self.budget)?;
                if self.facts.insert(fact) {
                    if let Some(typing) = self.typing {
                        typing.check(self.store, fact)?;
                    }
                    self.steps.push(Step {
                        rule: self.id,
                        premises: witnesses.clone(),
                        conclusion,
                        fact,
                        binding: binding.clone(),
                    });
                }
            }
        }
        Ok(())
    }
}

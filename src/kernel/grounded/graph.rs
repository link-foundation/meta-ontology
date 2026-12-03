//! Finite occurrence graphs and their structural projections.

use std::collections::{BTreeMap, BTreeSet};

use links_notation::LiNo;

use super::{invalid, MAX_LINKS, MAX_SOURCE};
use crate::kernel::network::{parse_document, KernelError};

pub(super) type Id = usize;
pub(super) type Poles = [Id; 2];

/// A strict package has one declaration per name, with both references resolved.
pub(super) struct Graph {
    pub(super) poles: Vec<Poles>,
    pub(super) names: Vec<String>,
    pub(super) ordinals: Vec<usize>,
    ids: BTreeMap<String, Id>,
}

impl Graph {
    pub(super) fn read(text: &str, materialize: bool) -> Result<Self, KernelError> {
        if text.len() > MAX_SOURCE {
            return Err(invalid("RESOURCE_LIMIT: source bytes"));
        }
        let nodes = parse_document("grounded", text)?;
        let mut definitions = BTreeMap::new();
        let mut pending: Vec<_> = nodes.iter().rev().collect();
        while let Some(node) = pending.pop() {
            if definitions.len() == MAX_LINKS {
                return Err(invalid("RESOURCE_LIMIT: input links"));
            }
            let LiNo::Link {
                id: Some(name),
                values,
            } = node
            else {
                return Err(invalid("expected a named duplet declaration"));
            };
            let [a, b] = values.as_slice() else {
                return Err(invalid(format!("`{name}` needs two explicit poles")));
            };
            let ordinal = definitions.len();
            if definitions
                .insert(
                    name,
                    (
                        [
                            reference(a, name, materialize)?,
                            reference(b, name, materialize)?,
                        ],
                        ordinal,
                    ),
                )
                .is_some()
            {
                return Err(invalid(format!("duplicate declaration `{name}`")));
            }
            if materialize {
                pending.extend(
                    [b, a]
                        .into_iter()
                        .filter(|n| matches!(n, LiNo::Link { .. })),
                );
            }
        }
        let names: Vec<_> = definitions.keys().map(|name| (*name).clone()).collect();
        let ids: BTreeMap<_, _> = names.iter().cloned().zip(0..).collect();
        let mut poles = Vec::with_capacity(names.len());
        let mut ordinals = Vec::with_capacity(names.len());
        for ([a, b], ordinal) in definitions.values() {
            let resolve = |name| {
                ids.get(name)
                    .copied()
                    .ok_or_else(|| invalid(format!("undeclared reference `{name}`")))
            };
            poles.push([resolve(*a)?, resolve(*b)?]);
            ordinals.push(*ordinal);
        }
        Ok(Self {
            poles,
            names,
            ordinals,
            ids,
        })
    }

    pub(super) fn id(&self, name: &str) -> Result<Id, KernelError> {
        self.ids
            .get(name)
            .copied()
            .ok_or_else(|| KernelError::NotFound(name.to_owned()))
    }

    pub(super) fn frame(&self, body: Id, marker: Option<Id>) -> Result<(Id, bool), KernelError> {
        let candidates = |id| {
            let [a, b] = self.poles[id];
            match (a == id && b == body, b == id && a == body) {
                (true, false) => Some((id, false)),
                (false, true) => Some((id, true)),
                _ => None,
            }
        };
        if let Some(id) = marker {
            return candidates(id).ok_or_else(|| invalid("INVALID_CONTEXT: marker and body"));
        }
        let mut markers = (0..self.poles.len()).filter_map(candidates);
        let selected = markers
            .next()
            .ok_or_else(|| invalid("INVALID_CONTEXT: no orientation marker"))?;
        if markers.next().is_some() {
            return Err(invalid("AMBIGUOUS_CONTEXT: select an orientation marker"));
        }
        Ok(selected)
    }

    pub(super) fn local(&self, reversed: bool) -> Vec<Poles> {
        self.poles
            .iter()
            .map(|&[a, b]| if reversed { [b, a] } else { [a, b] })
            .collect()
    }
}

fn reference<'a>(
    value: &'a LiNo<String>,
    owner: &str,
    materialize: bool,
) -> Result<&'a str, KernelError> {
    match value {
        LiNo::Ref(name) => Ok(name),
        LiNo::Link { id: Some(name), .. } if materialize => Ok(name),
        LiNo::Link { .. } => Err(invalid(format!("`{owner}` needs two named references"))),
    }
}

/// Canonical numbering in first-visit order. The table preserves sharing and cycles.
pub(super) fn canonical(poles: &[Poles], root: Id) -> Vec<Poles> {
    let mut traversal = vec![root];
    let mut names = BTreeMap::from([(root, 0)]);
    let mut rows = Vec::new();
    while let Some(&next) = traversal.get(rows.len()) {
        rows.push(poles[next].map(|pole| {
            *names.entry(pole).or_insert_with(|| {
                let index = traversal.len();
                traversal.push(pole);
                index
            })
        }));
    }
    rows
}

/// Least closure of links whose non-self poles are grounded. Each structural
/// class has a signature formed from the classes of its non-self poles.
pub(super) fn grounded(poles: &[Poles]) -> (Vec<Option<Id>>, Vec<Poles>) {
    let mut dependents = vec![Vec::new(); poles.len()];
    let mut remaining = vec![0; poles.len()];
    let mut queue = Vec::new();
    for (id, ends) in poles.iter().enumerate() {
        for &pole in ends.iter().filter(|&&pole| pole != id) {
            dependents[pole].push(id);
            remaining[id] += 1;
        }
        if remaining[id] == 0 {
            queue.push(id);
        }
    }

    let mut classes = vec![None; poles.len()];
    let mut signatures = BTreeMap::new();
    let mut forms = Vec::new();
    let mut next = 0;
    while let Some(&id) = queue.get(next) {
        next += 1;
        let signature = poles[id].map(|pole| classes[pole]);
        let class = *signatures.entry(signature).or_insert_with(|| {
            let class = forms.len();
            forms.push(signature.map(|end| end.unwrap_or(class)));
            class
        });
        classes[id] = Some(class);
        for &dependent in &dependents[id] {
            remaining[dependent] -= 1;
            if remaining[dependent] == 0 {
                queue.push(dependent);
            }
        }
    }
    (classes, forms)
}

/// Bisimulation observing self-incidence in each position, including on cycles.
pub(super) fn observed(
    poles: &[Poles],
    a: Id,
    b: Id,
    mut work: usize,
) -> Result<bool, KernelError> {
    let mut pending = vec![(a, b)];
    let mut visited = BTreeSet::new();
    while let Some((x, y)) = pending.pop() {
        work = work
            .checked_sub(1)
            .ok_or_else(|| invalid("RESOURCE_LIMIT: comparisons"))?;
        if x == y || !visited.insert((x, y)) {
            continue;
        }
        for (u, v) in poles[x].into_iter().zip(poles[y]) {
            if (u == x) != (v == y) {
                return Ok(false);
            }
            pending.push((u, v));
        }
    }
    Ok(true)
}

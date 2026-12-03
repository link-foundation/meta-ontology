//! Finite class projection, stable class keys and source occurrence provenance.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use super::graph::{grounded, Graph, Id, Poles};
use super::invalid;
use crate::kernel::network::KernelError;

pub(super) const NORMALIZATION: &str = "grounded-dag-v1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum Identity {
    Occurrence,
    Semantic,
}

#[derive(Deserialize, Serialize)]
pub(super) struct Occurrence {
    source: Option<String>,
    ordinal: usize,
    name: String,
    original: String,
}

pub(super) fn provenance(
    graph: &Graph,
    union: Option<&Value>,
) -> Result<Vec<Occurrence>, KernelError> {
    let occurrences: Vec<Occurrence> = union
        .map_or_else(
            || Ok(Vec::new()),
            |result| Vec::deserialize(&result["provenance"]),
        )
        .map_err(|error| invalid(error.to_string()))?;
    let mut scoped: BTreeMap<_, _> = occurrences
        .into_iter()
        .map(|occurrence| (occurrence.name.clone(), occurrence))
        .collect();
    Ok(graph
        .names
        .iter()
        .zip(&graph.ordinals)
        .map(|(name, &ordinal)| {
            scoped.remove(name).unwrap_or_else(|| Occurrence {
                source: None,
                ordinal,
                name: name.clone(),
                original: name.clone(),
            })
        })
        .collect())
}

pub(super) struct Projection {
    pub(super) classes: Vec<Option<Id>>,
    pub(super) forms: Vec<Poles>,
}

impl Projection {
    pub(super) fn new(poles: &[Poles]) -> Self {
        let (classes, forms) = grounded(poles);
        Self { classes, forms }
    }

    pub(super) fn describe(&self, occurrences: Vec<Occurrence>) -> Value {
        let keys = ClassKeys::new(&self.forms);
        let mut members: Vec<_> = (0..self.forms.len()).map(|_| Vec::new()).collect();
        let mut ungrounded = Vec::new();
        for (occurrence, class) in occurrences.into_iter().zip(&self.classes) {
            if let Some(class) = class {
                members[*class].push(occurrence);
            } else {
                ungrounded.push(occurrence);
            }
        }
        let classes: BTreeMap<_, _> = members
            .into_iter()
            .zip(&self.forms)
            .enumerate()
            .map(|(id, (occurrences, poles))| {
                (
                    keys.label(id),
                    json!({
                        "poles": poles.map(|pole| keys.label(pole)),
                        "occurrences": occurrences,
                    }),
                )
            })
            .collect();
        json!({
            "normalization": NORMALIZATION,
            "classes": classes,
            "ungrounded": ungrounded,
        })
    }
}

pub(super) fn project(classes: &[Option<Id>], id: Id, names: &[String]) -> Result<Id, KernelError> {
    classes[id].ok_or_else(|| {
        invalid(format!(
            "UNGROUNDED_VALUE: `{}` has no finite grounded form",
            names[id]
        ))
    })
}

/// Presentation keys are independent of class allocation order. Equality
/// internally uses the exact interned signature, even if a hash collides.
pub(super) struct ClassKeys(Vec<[u8; 32]>);

impl ClassKeys {
    pub(super) fn new(forms: &[Poles]) -> Self {
        let mut keys = Self(Vec::with_capacity(forms.len()));
        for &poles in forms {
            keys.push(poles);
        }
        keys
    }

    pub(super) fn push(&mut self, poles: Poles) {
        let id = self.0.len();
        let mut hash = Sha256::new();
        hash.update(NORMALIZATION);
        for pole in poles {
            if pole == id {
                hash.update([0]);
            } else {
                hash.update([1]);
                hash.update(self.0[pole]);
            }
        }
        self.0.push(hash.finalize().into());
    }

    pub(super) fn label(&self, id: Id) -> String {
        let mut key = String::with_capacity(64);
        for byte in self.0[id] {
            let _ = write!(key, "{byte:02x}");
        }
        key
    }
}

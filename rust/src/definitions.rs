//! Ordered references in a structural definition, independent of its prose gloss.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use links_notation::LiNo;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{Concept, ConceptId, Ontology};

/// One description of a concept by an ordered link of references.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct StructuralDefinition {
    /// File containing this description, which may differ from the declaration.
    pub source_uri: String,
    /// One-based line of the enclosing statement or record.
    pub source_line: usize,
    /// Children of the link, in document order.
    pub children: Vec<DefinitionNode>,
}

/// A child of a structural definition. Only references require resolution.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum DefinitionNode {
    /// A named reference bound to a stable identity once the catalog is complete.
    Reference {
        /// Canonical name, or the unresolved spelling.
        name: String,
        /// Preserves the target through renames in interchange documents.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        id: Option<ConceptId>,
    },
    /// An explicitly marked leaf, even if its text names a concept.
    Literal(String),
    /// An ordered anonymous sublink.
    Link(Vec<Self>),
}

/// A single reference occurrence, including unresolved and repeated targets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DefinitionEdge {
    /// Canonical name of the defining concept.
    pub concept: String,
    /// Zero-based index in the concept's structural definitions.
    pub definition_index: usize,
    /// Zero-based child indices from the root link to this reference.
    pub child_path: Vec<usize>,
    /// Referenced canonical name, or the unresolved spelling.
    pub target: String,
    /// Stable identity if the reference has been bound.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_id: Option<ConceptId>,
}

/// Read a structural field indented under a concept.
pub fn structural_description(link: &LiNo<String>) -> Option<&[LiNo<String>]> {
    let LiNo::Link { id: None, values } = link else {
        return None;
    };
    let [_, field] = values.as_slice() else {
        return None;
    };
    structural_field(field)
}

/// Return the ordered arguments of a structural field.
pub fn structural_field(field: &LiNo<String>) -> Option<&[LiNo<String>]> {
    let LiNo::Link { id: None, values } = field else {
        return None;
    };
    match values.as_slice() {
        [LiNo::Ref(key), children @ ..] if key == "structural_definition" => Some(children),
        _ => None,
    }
}

impl StructuralDefinition {
    pub(crate) fn parse(
        children: &[LiNo<String>],
        source_uri: &str,
        source_line: usize,
    ) -> Result<Self, String> {
        if children.is_empty() {
            return Err("structural_definition requires at least one child".into());
        }
        Ok(Self {
            source_uri: source_uri.to_owned(),
            source_line,
            children: children
                .iter()
                .map(DefinitionNode::parse)
                .collect::<Result<_, _>>()?,
        })
    }

    /// The field in Links Notation, including its keyword.
    #[must_use]
    pub fn to_lino(&self) -> LiNo<String> {
        LiNo::Link {
            id: None,
            values: std::iter::once(LiNo::Ref("structural_definition".into()))
                .chain(self.children.iter().map(DefinitionNode::to_lino))
                .collect(),
        }
    }
}

impl DefinitionNode {
    fn parse(node: &LiNo<String>) -> Result<Self, String> {
        match node {
            LiNo::Ref(name) => Ok(Self::Reference {
                name: name.clone(),
                id: None,
            }),
            LiNo::Link { id: Some(id), .. } => Err(format!(
                "structural_definition requires anonymous sublinks, found {id}:"
            )),
            LiNo::Link { values, .. } => match values.as_slice() {
                [LiNo::Ref(key), rest @ ..] if key == "literal" => match rest {
                    [LiNo::Ref(value)] => Ok(Self::Literal(value.clone())),
                    _ => Err("expected (literal value) in structural_definition".into()),
                },
                _ => Ok(Self::Link(
                    values.iter().map(Self::parse).collect::<Result<_, _>>()?,
                )),
            },
        }
    }

    fn to_lino(&self) -> LiNo<String> {
        match self {
            Self::Reference { name, .. } => LiNo::Ref(name.clone()),
            Self::Literal(value) => LiNo::Link {
                id: None,
                values: vec![LiNo::Ref("literal".into()), LiNo::Ref(value.clone())],
            },
            Self::Link(children) => LiNo::Link {
                id: None,
                values: children.iter().map(Self::to_lino).collect(),
            },
        }
    }
}

/// Bind names after loading all files. On import an existing ID follows
/// renames, even when the previous name has been reassigned.
pub fn normalize_identities<'a>(
    concepts: impl Iterator<Item = &'a mut Concept>,
    from_interchange: bool,
) {
    fn bind(
        node: &mut DefinitionNode,
        ids: &BTreeMap<&str, &ConceptId>,
        names: Option<&BTreeMap<&ConceptId, &String>>,
    ) {
        match node {
            DefinitionNode::Reference { name, id } => {
                if let (Some(names), Some(key)) = (names, id.as_ref()) {
                    if let Some(current) = names.get(key) {
                        name.clone_from(current);
                    }
                } else {
                    *id = ids.get(name.as_str()).copied().cloned();
                }
            }
            DefinitionNode::Link(children) => {
                for child in children {
                    bind(child, ids, names);
                }
            }
            DefinitionNode::Literal(_) => {}
        }
    }

    let mut ids = BTreeMap::new();
    let mut names = from_interchange.then(BTreeMap::new);
    let mut definitions = Vec::new();
    for concept in concepts {
        if concept.id.is_empty() {
            concept.id = ConceptId::from_name(&concept.name);
        }
        ids.insert(concept.name.as_str(), &concept.id);
        if let Some(names) = &mut names {
            names.insert(&concept.id, &concept.name);
        }
        definitions.extend(&mut concept.structural_definitions);
    }
    for definition in definitions {
        for child in &mut definition.children {
            bind(child, &ids, names.as_ref());
        }
    }
}

// Keep only the active path and its remaining siblings while walking a link.
fn references(
    children: &[DefinitionNode],
) -> impl Iterator<Item = (Vec<usize>, &str, Option<&ConceptId>)> {
    let mut stack = vec![children.iter().enumerate()];
    let mut path = Vec::new();
    std::iter::from_fn(move || loop {
        match stack.last_mut()?.next() {
            Some((index, DefinitionNode::Reference { name, id })) => {
                let mut child_path = path.clone();
                child_path.push(index);
                return Some((child_path, name.as_str(), id.as_ref()));
            }
            Some((index, DefinitionNode::Link(link))) => {
                path.push(index);
                stack.push(link.iter().enumerate());
            }
            Some((_, DefinitionNode::Literal(_))) => {}
            None => {
                stack.pop();
                path.pop();
            }
        }
    })
}

impl Ontology {
    /// Iterate direct structural references in document order, including missing targets.
    pub fn definition_edges(&self, name: &str) -> impl Iterator<Item = DefinitionEdge> + '_ {
        self.find(name).into_iter().flat_map(|concept| {
            concept.structural_definitions.iter().enumerate().flat_map(
                move |(definition_index, definition)| {
                    references(&definition.children).map(move |(child_path, target, id)| {
                        DefinitionEdge {
                            concept: concept.name.clone(),
                            definition_index,
                            child_path,
                            target: target.to_owned(),
                            target_id: id.cloned(),
                        }
                    })
                },
            )
        })
    }

    /// Walk structural definitions breadth first. Expand each concept once,
    /// emitting every occurrence even if the target has already been visited.
    pub fn walk_definition_edges(&self, root: &str) -> impl Iterator<Item = DefinitionEdge> + '_ {
        let mut visited = BTreeSet::from([root.to_owned()]);
        let mut pending = VecDeque::new();
        let mut edges = self.definition_edges(root);
        std::iter::from_fn(move || loop {
            if let Some(edge) = edges.next() {
                if visited.insert(edge.target.clone()) {
                    pending.push_back(edge.target.clone());
                }
                return Some(edge);
            }
            let name: String = pending.pop_front()?;
            edges = self.definition_edges(&name);
        })
    }
}

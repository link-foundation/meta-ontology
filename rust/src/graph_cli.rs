use std::collections::{BTreeMap, BTreeSet};

use meta_ontology::{Concept, ConceptId, Ontology};
use serde::Serialize;

#[derive(Serialize)]
pub struct Graph<'a> {
    nodes: Vec<Node<'a>>,
    edges: Vec<Edge<'a>>,
}

#[derive(Serialize)]
struct Node<'a> {
    name: &'a str,
    id: &'a ConceptId,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
struct Edge<'a> {
    source: &'a str,
    target: &'a str,
}

impl<'a> Graph<'a> {
    pub fn from_catalog(catalog: &'a Ontology) -> Self {
        let concepts: Vec<&Concept> = catalog
            .names()
            .filter_map(|name| catalog.find(name))
            .collect();
        let names_by_id: BTreeMap<_, _> = concepts
            .iter()
            .map(|concept| (&concept.id, concept.name.as_str()))
            .collect();
        let mut edges = BTreeSet::new();
        for concept in &concepts {
            edges.extend(catalog.neighbors(&concept.name).map(|target| Edge {
                source: &concept.name,
                target: &target.name,
            }));
        }
        edges.extend(catalog.relationships().filter_map(|relationship| {
            Some(Edge {
                source: names_by_id.get(&relationship.from)?,
                target: names_by_id.get(&relationship.to)?,
            })
        }));
        let nodes = concepts
            .into_iter()
            .map(|concept| Node {
                name: &concept.name,
                id: &concept.id,
            })
            .collect();
        Self {
            nodes,
            edges: edges.into_iter().collect(),
        }
    }

    pub fn print_dot(&self) {
        println!("digraph ontology {{");
        for node in &self.nodes {
            println!("  {};", serde_json::json!(node.name));
        }
        for edge in &self.edges {
            println!(
                "  {} -> {};",
                serde_json::json!(edge.source),
                serde_json::json!(edge.target)
            );
        }
        println!("}}");
    }
}

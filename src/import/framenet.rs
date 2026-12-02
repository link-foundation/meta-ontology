//! `FrameNet`: the XML its frame database is released in.
//!
//! Three kinds of document are read, told apart by their document element:
//! a frame (`frame/Abandonment.xml`), the relations between frames
//! (`frRelation.xml`) and the semantic types (`semTypes.xml`). A frame, its
//! elements and its lexical units each get a name, and what the file says
//! about them is one link each, a description of that name:
//!
//! ```text
//! framenet.frame/Abandonment
//!   rdf.type framenet.Frame
//!   framenet.frameElement framenet.fe/Abandonment/Agent
//!   framenet.Inheritance framenet.frame/Intentionally_affect
//!   framenet.lexicalUnit framenet.lu/Abandonment/abandon.v
//! ```
//!
//! A relation is written from its *sub* frame to its *super* frame under
//! the name of its type, the way `frRelation.xml` records it, and the roles
//! `FrameNet` gives the two ends are written on the type
//! (`(framenet.Precedes (framenet.subFrameName (xsd.string Later)))`): so
//! `(a (framenet.Precedes b))` says that `a` is the later frame. A frame file
//! names the same relations from the frame's side ("Inherits from",
//! "Is Inherited by"); they are read into the same links. "See also" is the
//! exception: both frames of a pair list it, so a frame file does not say
//! which of them is the main entry, and it is kept from the file's frame as
//! `framenet.seeAlso`; the directed `framenet.See_also` is what
//! `frRelation.xml` records.
//!
//! What `FrameNet` records about keeping and showing an entry (its number,
//! author, date, colours, abbreviation, status and sentence counts) is not
//! read, and how many entries had it is reported. The indexes and the
//! annotated sentences (`lu/*.xml`, `fulltext/*.xml`) are corpus data, not
//! ontology, and are refused by name.

use super::names::{Node, Sink, RDF};
use super::xml::{self, Element};
use super::ImportError;
use crate::kernel::network::nest;
use crate::kernel::Term;

/// The XML namespace of every `FrameNet` document.
const XMLNS: &str = "http://framenet.icsi.berkeley.edu";
/// The namespace the names are in (the prefix `framenet`).
const BASE: &str = "http://framenet.icsi.berkeley.edu/";

/// How a frame file names a relation, as the type `frRelation.xml` gives it
/// and whether the frame of the file is the sub frame; `None` is a relation
/// the file lists from both of its frames, kept from the frame of the file.
const SIDES: [(&str, &str, Option<bool>); 13] = [
    ("Inherits from", "Inheritance", Some(true)),
    ("Is Inherited by", "Inheritance", Some(false)),
    ("Perspective on", "Perspective_on", Some(true)),
    ("Is Perspectivized in", "Perspective_on", Some(false)),
    ("Uses", "Using", Some(true)),
    ("Is Used by", "Using", Some(false)),
    ("Subframe of", "Subframe", Some(true)),
    ("Has Subframe(s)", "Subframe", Some(false)),
    ("Precedes", "Precedes", Some(false)),
    ("Is Preceded by", "Precedes", Some(true)),
    ("Is Inchoative of", "Inchoative_of", Some(false)),
    ("Is Causative of", "Causative_of", Some(false)),
    ("See also", "seeAlso", None),
];

/// True when an XML text is a `FrameNet` document rather than RDF/XML.
#[must_use]
pub fn looks_like(text: &str) -> bool {
    let mut end = text.len().min(4096);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    let head = &text[..end];
    head.contains(XMLNS) && !head.contains("rdf:RDF")
}

fn word(name: &str) -> String {
    format!("{BASE}{name}")
}

fn entry(kind: &str, path: &[&str]) -> Node {
    Node::iri(format!("{BASE}{kind}/{}", path.join("/")))
}

fn required<'e>(element: &'e Element, name: &str) -> Result<&'e str, ImportError> {
    element
        .attribute("", name)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| {
            ImportError::at(
                element.line,
                format!("`<{}>` has no `{name}`", element.local),
            )
        })
}

fn is_a(node: &Node, class: &str, sink: &mut Sink) {
    sink.triple(node, &format!("{RDF}type"), &Node::iri(word(class)), None);
    sink.count(
        "entries whose number, author, date, colours, abbreviation, status and sentence counts were not read",
    );
}

/// The parts every kind of entry may have: a definition and semantic types.
/// True when `child` was one of them.
fn described(node: &Node, child: &Element, sink: &mut Sink) -> Result<bool, ImportError> {
    match child.local.as_str() {
        "definition" => {
            let text = child.text();
            if !text.trim().is_empty() {
                sink.triple(node, &word("definition"), &Node::string(text), None);
            }
        }
        "semType" => {
            let kind = entry("semType", &[required(child, "name")?]);
            sink.triple(node, &word("semType"), &kind, None);
        }
        _ => return Ok(false),
    }
    Ok(true)
}

fn skipped(child: &Element, sink: &mut Sink) {
    sink.count(&format!("`<{}>` elements, which are not read", child.local));
}

fn frame_element(
    frame: &Node,
    name: &str,
    fe: &Element,
    sink: &mut Sink,
) -> Result<(), ImportError> {
    let node = entry("fe", &[name, required(fe, "name")?]);
    sink.triple(frame, &word("frameElement"), &node, None);
    is_a(&node, "FrameElement", sink);
    if let Some(core) = fe.attribute("", "coreType").filter(|c| !c.is_empty()) {
        sink.triple(&node, &word("coreType"), &entry("coreType", &[core]), None);
    }
    for child in fe.elements() {
        let relation = match child.local.as_str() {
            "requiresFE" => "requires",
            "excludesFE" => "excludes",
            _ => {
                if !described(&node, child, sink)? {
                    skipped(child, sink);
                }
                continue;
            }
        };
        let other = entry("fe", &[name, required(child, "name")?]);
        sink.triple(&node, &word(relation), &other, None);
    }
    Ok(())
}

fn lexical_unit(
    frame: &Node,
    name: &str,
    unit: &Element,
    sink: &mut Sink,
) -> Result<(), ImportError> {
    let node = entry("lu", &[name, required(unit, "name")?]);
    sink.triple(frame, &word("lexicalUnit"), &node, None);
    is_a(&node, "LexicalUnit", sink);
    if let Some(pos) = unit.attribute("", "POS").filter(|p| !p.is_empty()) {
        sink.triple(&node, &word("partOfSpeech"), &entry("pos", &[pos]), None);
    }
    for child in unit.elements() {
        match child.local.as_str() {
            "lexeme" => {
                let lexeme = Node::string(required(child, "name")?);
                sink.triple(&node, &word("lexeme"), &lexeme, None);
            }
            // Part of the housekeeping `is_a` reports.
            "sentenceCount" => {}
            _ => {
                if !described(&node, child, sink)? {
                    skipped(child, sink);
                }
            }
        }
    }
    Ok(())
}

fn frame(root: &Element, sink: &mut Sink) -> Result<(), ImportError> {
    let name = required(root, "name")?;
    let node = entry("frame", &[name]);
    is_a(&node, "Frame", sink);
    for child in root.elements() {
        match child.local.as_str() {
            "FE" => frame_element(&node, name, child, sink)?,
            "lexUnit" => lexical_unit(&node, name, child, sink)?,
            "FEcoreSet" => {
                let mut members = Vec::new();
                for member in child.elements() {
                    let member = entry("fe", &[name, required(member, "name")?]);
                    members.push(sink.namer.term(&member));
                }
                if !members.is_empty() {
                    let set = Term::name(sink.namer.iri(&word("coreSet")));
                    let subject = sink.namer.term(&node);
                    sink.link(Term::pair(subject, Term::pair(set, nest(members))).to_duplet());
                }
            }
            "frameRelation" => {
                let said = required(child, "type")?;
                let side = SIDES.iter().find(|(name, _, _)| *name == said);
                for related in child.elements() {
                    let other = related.text();
                    let other = entry("frame", &[other.trim()]);
                    match side {
                        Some((_, kind, Some(true) | None)) => {
                            sink.triple(&node, &word(kind), &other, None);
                        }
                        Some((_, kind, Some(false))) => {
                            sink.triple(&other, &word(kind), &node, None);
                        }
                        None => {
                            // A relation this reader has no type for keeps
                            // the words of the file, from the file's frame.
                            sink.triple(&node, &word(&said.replace(' ', "_")), &other, None);
                        }
                    }
                }
            }
            _ => {
                if !described(&node, child, sink)? {
                    skipped(child, sink);
                }
            }
        }
    }
    Ok(())
}

fn relations(root: &Element, sink: &mut Sink) -> Result<(), ImportError> {
    for kind in root.elements() {
        if kind.local != "frameRelationType" {
            skipped(kind, sink);
            continue;
        }
        let relation = word(required(kind, "name")?);
        let node = Node::iri(relation.clone());
        sink.triple(
            &node,
            &format!("{RDF}type"),
            &Node::iri(word("FrameRelationType")),
            None,
        );
        for end in ["subFrameName", "superFrameName"] {
            if let Some(role) = kind.attribute("", end).filter(|r| !r.is_empty()) {
                sink.triple(&node, &word(end), &Node::string(role), None);
            }
        }
        for pair in kind.elements() {
            if pair.local != "frameRelation" {
                skipped(pair, sink);
                continue;
            }
            let sub = required(pair, "subFrameName")?;
            let sup = required(pair, "superFrameName")?;
            sink.triple(
                &entry("frame", &[sub]),
                &relation,
                &entry("frame", &[sup]),
                None,
            );
            for fe in pair.elements() {
                if fe.local != "FERelation" {
                    skipped(fe, sink);
                    continue;
                }
                let lower = entry("fe", &[sub, required(fe, "subFEName")?]);
                let upper = entry("fe", &[sup, required(fe, "superFEName")?]);
                sink.triple(&lower, &relation, &upper, None);
            }
        }
    }
    Ok(())
}

fn semantic_types(root: &Element, sink: &mut Sink) -> Result<(), ImportError> {
    for kind in root.elements() {
        if kind.local != "semType" {
            skipped(kind, sink);
            continue;
        }
        let node = entry("semType", &[required(kind, "name")?]);
        is_a(&node, "SemanticType", sink);
        for child in kind.elements() {
            if child.local == "superType" {
                let upper = entry("semType", &[required(child, "superTypeName")?]);
                sink.triple(&node, &word("superType"), &upper, None);
            } else if !described(&node, child, sink)? {
                skipped(child, sink);
            }
        }
    }
    Ok(())
}

/// Read a `FrameNet` frame, relation or semantic type document into `sink`.
pub fn read(text: &str, sink: &mut Sink) -> Result<(), ImportError> {
    let document = xml::parse(text)?;
    for note in &document.notes {
        sink.note(note.clone());
    }
    let root = &document.root;
    if root.namespace != XMLNS {
        return Err(ImportError::at(
            root.line,
            format!(
                "the document element `<{}>` is not in the FrameNet namespace `{XMLNS}`",
                root.local
            ),
        ));
    }
    match root.local.as_str() {
        "frame" => frame(root, sink),
        "frameRelations" => relations(root, sink),
        "semTypes" => semantic_types(root, sink),
        other => Err(ImportError::at(
            root.line,
            format!(
                "FrameNet `<{other}>` documents (indexes and annotated sentences) are not read; frames (`frame/*.xml`), `frRelation.xml` and `semTypes.xml` are"
            ),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::super::{import, Format, Options};
    use super::looks_like;

    const FRAME: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<?xml-stylesheet type="text/xsl" href="frame.xsl"?>
<frame cBy="KmG" cDate="03/05/2008" name="Abandonment" ID="2031" xmlns="http://framenet.icsi.berkeley.edu" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xsi:schemaLocation="../schema/frame.xsd">
    <definition>&lt;def-root&gt;An &lt;fex name="Agent"&gt;Agent&lt;/fex&gt; leaves behind a Theme.&lt;/def-root&gt;</definition>
    <semType name="Non-perspectivalized_frame" ID="52"/>
    <FE bgColor="FF0000" fgColor="FFFFFF" coreType="Core" abbrev="Age" name="Agent" ID="12338">
        <definition>The one who leaves.</definition>
        <semType name="Sentient" ID="5"/>
        <excludesFE name="Cause" ID="1"/>
    </FE>
    <FE coreType="Core" name="Cause" ID="1">
        <requiresFE name="Theme" ID="12339"/>
    </FE>
    <FE coreType="Peripheral" name="Theme" ID="12339"/>
    <FEcoreSet>
        <memberFE name="Agent" ID="12338"/>
        <memberFE name="Cause" ID="1"/>
    </FEcoreSet>
    <frameRelation type="Inherits from">
        <relatedFrame ID="1">Intentionally_affect</relatedFrame>
    </frameRelation>
    <frameRelation type="Is Inherited by"/>
    <frameRelation type="Precedes">
        <relatedFrame>Regret</relatedFrame>
    </frameRelation>
    <frameRelation type="Is Preceded by">
        <relatedFrame>Possession</relatedFrame>
    </frameRelation>
    <frameRelation type="See also">
        <relatedFrame>Quitting_a_place</relatedFrame>
    </frameRelation>
    <frameRelation type="Resembles">
        <relatedFrame>Departing</relatedFrame>
    </frameRelation>
    <lexUnit status="Finished_Initial" POS="V" name="give up.v" ID="14839" lemmaID="74">
        <definition>FN: leave behind</definition>
        <sentenceCount annotated="24" total="178"/>
        <lexeme order="1" headword="false" POS="V" name="give"/>
        <lexeme order="2" headword="false" POS="ADV" name="up"/>
        <semType name="Intentional_act" ID="181"/>
        <valences/>
    </lexUnit>
</frame>
"#;

    fn links(text: &str) -> Vec<String> {
        import(Format::FrameNet, text, &Options::named("fn"))
            .unwrap()
            .links
            .iter()
            .map(|(_, d)| d.to_string())
            .collect()
    }

    #[test]
    fn a_frame_names_its_elements_units_and_relations() {
        assert_eq!(
            links(FRAME),
            [
                "(framenet.frame/Abandonment (rdf.type framenet.Frame))",
                "(framenet.frame/Abandonment (framenet.definition (xsd.string '<def-root>An <fex name=\"Agent\">Agent</fex> leaves behind a Theme.</def-root>')))",
                "(framenet.frame/Abandonment (framenet.semType framenet.semType/Non-perspectivalized_frame))",
                "(framenet.frame/Abandonment (framenet.frameElement framenet.fe/Abandonment/Agent))",
                "(framenet.fe/Abandonment/Agent (rdf.type framenet.FrameElement))",
                "(framenet.fe/Abandonment/Agent (framenet.coreType framenet.coreType/Core))",
                "(framenet.fe/Abandonment/Agent (framenet.definition (xsd.string 'The one who leaves.')))",
                "(framenet.fe/Abandonment/Agent (framenet.semType framenet.semType/Sentient))",
                "(framenet.fe/Abandonment/Agent (framenet.excludes framenet.fe/Abandonment/Cause))",
                "(framenet.frame/Abandonment (framenet.frameElement framenet.fe/Abandonment/Cause))",
                "(framenet.fe/Abandonment/Cause (rdf.type framenet.FrameElement))",
                "(framenet.fe/Abandonment/Cause (framenet.coreType framenet.coreType/Core))",
                "(framenet.fe/Abandonment/Cause (framenet.requires framenet.fe/Abandonment/Theme))",
                "(framenet.frame/Abandonment (framenet.frameElement framenet.fe/Abandonment/Theme))",
                "(framenet.fe/Abandonment/Theme (rdf.type framenet.FrameElement))",
                "(framenet.fe/Abandonment/Theme (framenet.coreType framenet.coreType/Peripheral))",
                "(framenet.frame/Abandonment (framenet.coreSet (framenet.fe/Abandonment/Agent framenet.fe/Abandonment/Cause)))",
                "(framenet.frame/Abandonment (framenet.Inheritance framenet.frame/Intentionally_affect))",
                "(framenet.frame/Regret (framenet.Precedes framenet.frame/Abandonment))",
                "(framenet.frame/Abandonment (framenet.Precedes framenet.frame/Possession))",
                "(framenet.frame/Abandonment (framenet.seeAlso framenet.frame/Quitting_a_place))",
                "(framenet.frame/Abandonment (framenet.Resembles framenet.frame/Departing))",
                "(framenet.frame/Abandonment (framenet.lexicalUnit 'framenet.lu/Abandonment/give up.v'))",
                "('framenet.lu/Abandonment/give up.v' (rdf.type framenet.LexicalUnit))",
                "('framenet.lu/Abandonment/give up.v' (framenet.partOfSpeech framenet.pos/V))",
                "('framenet.lu/Abandonment/give up.v' (framenet.definition (xsd.string 'FN: leave behind')))",
                "('framenet.lu/Abandonment/give up.v' (framenet.lexeme (xsd.string give)))",
                "('framenet.lu/Abandonment/give up.v' (framenet.lexeme (xsd.string up)))",
                "('framenet.lu/Abandonment/give up.v' (framenet.semType framenet.semType/Intentional_act))",
                "framenet: namespace 'http://framenet.icsi.berkeley.edu/'",
                "rdf: namespace 'http://www.w3.org/1999/02/22-rdf-syntax-ns#'",
                "xsd: namespace 'http://www.w3.org/2001/XMLSchema#'",
            ]
        );
        let imported = import(Format::FrameNet, FRAME, &Options::named("fn")).unwrap();
        assert_eq!(
            imported.notes,
            [
                "`<valences>` elements, which are not read: 1",
                "entries whose number, author, date, colours, abbreviation, status and sentence counts were not read: 5",
            ]
        );
    }

    #[test]
    fn relations_run_from_the_sub_frame_to_the_super_frame() {
        let text = r#"<frameRelations xmlns="http://framenet.icsi.berkeley.edu">
    <frameRelationType subFrameName="Child" superFrameName="Parent" name="Inheritance" ID="1">
        <frameRelation subID="2031" supID="1" subFrameName="Abandonment" superFrameName="Intentionally_affect" ID="9">
            <FERelation subID="1" supID="2" subFEName="Agent" superFEName="Agent" ID="3"/>
            <FERelation subID="4" supID="5" subFEName="Theme" superFEName="Patient" ID="6"/>
        </frameRelation>
    </frameRelationType>
    <frameRelationType subFrameName="Later" superFrameName="Earlier" name="Precedes" ID="8"/>
</frameRelations>
"#;
        assert_eq!(
            links(text),
            [
                "(framenet.Inheritance (rdf.type framenet.FrameRelationType))",
                "(framenet.Inheritance (framenet.subFrameName (xsd.string Child)))",
                "(framenet.Inheritance (framenet.superFrameName (xsd.string Parent)))",
                "(framenet.frame/Abandonment (framenet.Inheritance framenet.frame/Intentionally_affect))",
                "(framenet.fe/Abandonment/Agent (framenet.Inheritance framenet.fe/Intentionally_affect/Agent))",
                "(framenet.fe/Abandonment/Theme (framenet.Inheritance framenet.fe/Intentionally_affect/Patient))",
                "(framenet.Precedes (rdf.type framenet.FrameRelationType))",
                "(framenet.Precedes (framenet.subFrameName (xsd.string Later)))",
                "(framenet.Precedes (framenet.superFrameName (xsd.string Earlier)))",
                "framenet: namespace 'http://framenet.icsi.berkeley.edu/'",
                "rdf: namespace 'http://www.w3.org/1999/02/22-rdf-syntax-ns#'",
                "xsd: namespace 'http://www.w3.org/2001/XMLSchema#'",
            ]
        );
    }

    #[test]
    fn semantic_types_name_their_super_types() {
        let text = r#"<semTypes xmlns="http://framenet.icsi.berkeley.edu">
    <semType abbrev="Body-of-water" name="Body_of_water" ID="2">
        <definition>Labels LU's which designate bodies of water.</definition>
        <superType supID="17" superTypeName="Region"/>
    </semType>
</semTypes>
"#;
        assert_eq!(
            links(text),
            [
                "(framenet.semType/Body_of_water (rdf.type framenet.SemanticType))",
                "(framenet.semType/Body_of_water (framenet.definition (xsd.string \"Labels LU's which designate bodies of water.\")))",
                "(framenet.semType/Body_of_water (framenet.superType framenet.semType/Region))",
                "framenet: namespace 'http://framenet.icsi.berkeley.edu/'",
                "rdf: namespace 'http://www.w3.org/1999/02/22-rdf-syntax-ns#'",
                "xsd: namespace 'http://www.w3.org/2001/XMLSchema#'",
            ]
        );
    }

    #[test]
    fn what_is_not_a_frame_document_is_an_error() {
        let error = |text: &str| {
            import(Format::FrameNet, text, &Options::named("fn"))
                .unwrap_err()
                .to_string()
        };
        assert_eq!(
            error(r#"<lexUnit xmlns="http://framenet.icsi.berkeley.edu" name="abandon.v"/>"#),
            "line 1: FrameNet `<lexUnit>` documents (indexes and annotated sentences) are not read; frames (`frame/*.xml`), `frRelation.xml` and `semTypes.xml` are"
        );
        assert_eq!(
            error("<frame name=\"Abandonment\"/>"),
            "line 1: the document element `<frame>` is not in the FrameNet namespace `http://framenet.icsi.berkeley.edu`"
        );
        assert_eq!(
            error("<frame xmlns=\"http://framenet.icsi.berkeley.edu\">\n<FE/>\n</frame>"),
            "line 1: `<frame>` has no `name`"
        );
        assert_eq!(
            error(
                "<frame xmlns=\"http://framenet.icsi.berkeley.edu\" name=\"A\">\n<FE/>\n</frame>"
            ),
            "line 2: `<FE>` has no `name`"
        );
    }

    #[test]
    fn a_framenet_document_is_told_from_rdf_xml() {
        assert!(looks_like(FRAME));
        assert!(!looks_like(
            r#"<rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"/>"#
        ));
        assert!(!looks_like(
            r#"<rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#" xmlns:fn="http://framenet.icsi.berkeley.edu/"/>"#
        ));
        assert!(!looks_like("é".repeat(5000).as_str()));
    }
}

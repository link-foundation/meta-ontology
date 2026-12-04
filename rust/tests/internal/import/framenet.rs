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
        error("<frame xmlns=\"http://framenet.icsi.berkeley.edu\" name=\"A\">\n<FE/>\n</frame>"),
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

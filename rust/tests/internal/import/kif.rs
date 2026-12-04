use super::super::{import, Format, Imported};
use super::*;

fn read(text: &str, rules: bool) -> Imported {
    let mut options = Options::named("merge");
    options.namespace = Some("sumo".to_owned());
    options.rules = rules;
    import(Format::Kif, text, &options).unwrap()
}

fn links(text: &str) -> Vec<String> {
    read(text, false)
        .links
        .iter()
        .map(|(_, d)| d.to_string())
        .filter(|l| !l.contains(": namespace "))
        .collect()
}

fn error(text: &str) -> String {
    import(Format::Kif, text, &Options::named("x"))
        .unwrap_err()
        .to_string()
}

#[test]
fn atoms_are_told_apart() {
    for (atom, expected) in [
        ("Human", Kind::Constant),
        ("=>", Kind::Operator),
        ("exists", Kind::Operator),
        ("?X", Kind::Variable),
        ("@ROW", Kind::Row),
        ("42", Kind::Integer),
        ("-7", Kind::Integer),
        ("1.5", Kind::Decimal),
        ("-0.25", Kind::Decimal),
        ("6.02E23", Kind::Double),
        ("1e-9", Kind::Double),
        ("1.", Kind::Constant),
        ("-", Kind::Constant),
        ("1x", Kind::Constant),
        ("e5", Kind::Constant),
    ] {
        assert_eq!(kind(atom), expected, "{atom}");
    }
}

#[test]
fn relations_of_a_named_thing_describe_that_thing() {
    assert_eq!(
        links(
            "; SUMO, the upper ontology\n\
             (subclass Human Hominid) ; a comment after a sentence\n\
             (instance subclass TransitiveRelation)\n\
             (domain parent 1 Organism)\n\
             (documentation Human EnglishLanguage \"Modern man, the \\\"wise\\\" one;\n\
             not a comment (and no list).\")\n\
             (termFormat EnglishLanguage Human \"human\")\n\
             (successorAttribute Solid Liquid)\n\
             (subclass Human Hominid)\n"
        ),
        [
            "(sumo.Human (sumo.subclass sumo.Hominid))",
            "(sumo.subclass (sumo.instance sumo.TransitiveRelation))",
            "(sumo.parent (sumo.domain (xsd.integer 1) sumo.Organism))",
            format!(
                "(sumo.Human (sumo.documentation sumo.EnglishLanguage (xsd.string {})))",
                links_notation::quote_reference(
                    "Modern man, the \"wise\" one;\nnot a comment (and no list)."
                )
            )
            .as_str(),
            "(sumo.EnglishLanguage (sumo.termFormat sumo.Human (xsd.string human)))",
            "(sumo.Solid (sumo.successorAttribute sumo.Liquid))",
        ]
    );
}

#[test]
fn other_sentences_are_anonymous_links() {
    assert_eq!(
        links(
            "(instance (YearFn 2000) Year)\n\
             (=> (instance ?X Human) (instance ?X Animal))\n\
             (<=> (instance ?R SymmetricRelation) (forall (?A ?B) (=> (?R ?A ?B) (?R ?B ?A))))\n\
             (exists (?X) (and (instance ?X Entity) (not (equal ?X 1.5))))\n\
             (contraryAttribute @ROW)\n\
             (holds)\n\
             ()\n\
             (partition 3 () Odd)\n"
        ),
        [
            "(sumo.instance (sumo.YearFn (xsd.integer 2000)) sumo.Year)",
            "(kif.=> (sumo.instance ?X sumo.Human) (sumo.instance ?X sumo.Animal))",
            "(kif.<=> (sumo.instance ?R sumo.SymmetricRelation) (kif.forall (?A ?B) (kif.=> (?R ?A ?B) (?R ?B ?A))))",
            "(kif.exists ?X (kif.and (sumo.instance ?X sumo.Entity) (kif.not (sumo.equal ?X (xsd.decimal 1.5)))))",
            "(sumo.contraryAttribute @ROW)",
            "(sumo.partition (xsd.integer 3) kif.nil sumo.Odd)",
        ]
    );
}

#[test]
fn horn_implications_can_also_be_rules() {
    let text = "(subclass Human Animal)\n\
                (instance Socrates Human)\n\
                (=> (and (subclass ?C ?D) (instance ?X ?C)) (instance ?X ?D))\n\
                (<=> (parent ?X ?Y) (child ?Y ?X))\n\
                (=> (instance ?X Human) (exists (?M) (mother ?X ?M)))\n\
                (=> (instance ?X Human) (likes ?X ?Unbound))\n\
                (=> (age ?X ?N 1) (domain age 1 ?X))\n";
    let plain = read(text, false);
    let ruled = read(text, true);
    assert_eq!(plain.statements, 7);
    assert_eq!(ruled.statements, 7);
    // A rule is one link; the equivalence gives two of them.
    assert_eq!(ruled.links.len(), plain.links.len() + 4);
    assert_eq!(
        ruled.notes,
        [
            "implications that are not Horn clauses over plain relations and were not written as rules: 2",
            "implications that were also written as rules: 3",
        ]
    );
    let net = ruled.to_network();
    let derived = net.saturate(net.bounds());
    assert!(derived.network.to_lino().contains("sumo.Socrates"));
}

#[test]
fn what_cannot_be_read_is_an_error_with_its_line() {
    assert_eq!(
        error("(a b c)\nstray"),
        "line 2: a sentence is a list in parentheses; this is outside of one"
    );
    assert_eq!(error("(a b c))"), "line 1: `)` closes nothing");
    assert_eq!(
        error("\n(a (b\n c)"),
        "line 2: the list that starts here is never closed"
    );
    assert_eq!(
        error("(a \"b\n c)"),
        "line 1: the string that starts here is never closed"
    );
    let deep = format!("{}a b{}", "(".repeat(200), ")".repeat(200));
    assert_eq!(error(&deep), "line 1: lists are nested deeper than 128");
}

#[test]
fn long_and_deep_sentences_are_skipped_and_counted() {
    let long = format!("(partition {})", "A ".repeat(600));
    let mut nested = "(f x)".to_owned();
    for _ in 0..100 {
        nested = format!("({nested} a b c d e f)");
    }
    let imported = read(&format!("{long}\n{nested}\n(subclass A B)\n"), false);
    assert_eq!(imported.statements, 1);
    assert_eq!(
        imported.notes,
        ["sentences that nest deeper than 512 links and were skipped: 2"]
    );
}

#[test]
fn the_link_of_a_sentence_is_never_deeper_than_the_bound() {
    // `(rel a b ... z)` is the link `(rel ((a b ...) z))`: two links
    // deeper than its list of arguments, which is what the bound counts.
    let sentence = |arguments: usize| format!("(rel a {}z)", "b ".repeat(arguments));
    let fits = read(&sentence(MAX_LINK_DEPTH - 2), false);
    assert_eq!((fits.statements, fits.notes.len()), (1, 0));
    let deeper = read(&sentence(MAX_LINK_DEPTH - 1), false);
    assert_eq!(deeper.statements, 0);
    assert_eq!(deeper.notes, [format!("{TOO_DEEP}: 1")]);
}

use super::*;

const LEX: &str = "ru: lexicon ru\nru.type: тип type\nru.concept: понятие concept\nes: lexicon es\nes.type: tipo type\nes.concept: concepto concept\n";

/// A lexicon that also spells words of the foundation.
const LEX_RULES: &str = "ru: lexicon ru\nru.rule: правило rule\nru.not: не not\nru.and: и and\nru.type: тип type\nru.human: человек human\nru.mortal: смертный mortal\n";

#[test]
fn renders_and_inverts() {
    let lexicons = Network::from_lino("lex", LEX).unwrap();
    assert_eq!(lexicons.lexicon_bases(), ["es", "ru"]);
    let ru = lexicons.lexicon("ru");
    assert_eq!(ru.len(), 2);
    let net = Network::from_lino("k", "type: type type\nconcept: type concept\n").unwrap();
    let rendered = ru.render(&net);
    assert_eq!(rendered.to_lino(), "тип: тип тип\nпонятие: тип понятие\n");
    assert_eq!(rendered.foundation(), net.foundation());
    let report = ru.check(&net);
    assert!(report.lossless);
    assert_eq!(report.missing, Vec::<String>::new());
    assert_eq!(
        report.structural_hash,
        rendered.canonical_hash(Mode::Structural)
    );
    assert_ne!(report.source_hash, report.rendered_hash);
    assert_eq!(ru.unrender(&rendered).duplets(), net.duplets());
}

#[test]
fn composition_translates_between_bases() {
    let lexicons = Network::from_lino("lex", LEX).unwrap();
    let ru_to_es = lexicons.lexicon("ru").compose(&lexicons.lexicon("es"));
    assert_eq!(ru_to_es.word("тип"), Some("tipo"));
    let ru_net = Network::from_lino("k", "тип: тип тип\n").unwrap();
    assert_eq!(ru_to_es.render(&ru_net).to_lino(), "tipo: tipo tipo\n");
}

#[test]
fn rendering_carries_the_foundation_so_proofs_survive() {
    use crate::kernel::bisimulation::Verdict;
    use crate::kernel::network::parse_duplet_in;
    let lexicons = Network::from_lino("lex", LEX_RULES).unwrap();
    let ru = lexicons.lexicon("ru");
    let net = Network::from_lino(
        "k",
        "mortality: rule ($x: human $x) ($x: mortal $x)\nsocrates: human socrates\n  label a man\n",
    )
    .unwrap();
    let goal = parse_duplet_in("socrates: mortal socrates", net.foundation()).unwrap();
    assert_eq!(net.prove(&goal, net.bounds()).verdict, Verdict::Proven);
    let rendered = ru.render(&net);
    // The foundation was rendered with the links ...
    assert_eq!(rendered.foundation().name(), "core.ru");
    assert_eq!(rendered.foundation().word(role::RULE), "правило");
    assert_eq!(rendered.foundation().word(role::CONJUNCTION), "и");
    // ... so the same proof goes through in the other language ...
    let goal_ru = parse_duplet_in("socrates: смертный socrates", rendered.foundation()).unwrap();
    let proof = rendered.prove(&goal_ru, rendered.bounds());
    assert_eq!(proof.verdict, Verdict::Proven);
    assert!(proof.trace[0].contains("by mortality"));
    // ... the rendered text is written with the rendered keyword and
    // reads back to the rendered links under the rendered foundation ...
    let text = rendered.to_lino();
    assert!(
        text.contains("mortality: правило ($x: человек $x) ($x: смертный $x)\n"),
        "{text}"
    );
    let reread = Network::from_lino_in("k", &text, rendered.foundation_handle()).unwrap();
    assert_eq!(reread.duplets(), rendered.duplets());
    // ... and rendering back restores the links and the foundation.
    let back = ru.unrender(&rendered);
    assert_eq!(back.duplets(), net.duplets());
    assert_eq!(back.foundation(), net.foundation());
    assert!(ru.check(&net).lossless);
}

#[test]
fn a_lexicon_that_merges_foundation_words_is_not_lossless() {
    let lexicons =
        Network::from_lino("lex", "xx: lexicon xx\nxx.and: w and\nxx.or: w or\n").unwrap();
    let xx = lexicons.lexicon("xx");
    let net = Network::from_lino("k", "a: b c\n").unwrap();
    let report = xx.check(&net);
    assert_eq!(report.ambiguous, ["w"]);
    assert!(!report.lossless);
}

#[test]
fn detects_missing_and_ambiguous() {
    let lexicons = Network::from_lino("lex", "xx: lexicon xx\nxx.a: w a\nxx.b: w b\n").unwrap();
    let xx = lexicons.lexicon("xx");
    let net = Network::from_lino("k", "a: b c\n").unwrap();
    let report = xx.check(&net);
    assert_eq!(report.missing, ["c"]);
    assert_eq!(report.ambiguous, ["w"]);
    assert!(!report.lossless);
    assert!(xx.render_lossless(&net).is_err());
}

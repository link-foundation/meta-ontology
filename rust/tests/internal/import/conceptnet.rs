use super::super::{import, Format, Options};

#[test]
fn an_edge_is_a_link_that_describes_its_start() {
    let text = "/a/[/r/IsA/,/c/en/cat/,/c/en/animal/]\t/r/IsA\t/c/en/cat\t/c/en/animal\t{\"weight\": 2.0}\n\
                \n\
                /r/RelatedTo\t/c/en/cat\t/c/fr/chat\r\n\
                /a/[/r/ExternalURL/,/c/en/cat/,http://dbpedia.org/resource/Cat/]\t/r/ExternalURL\t/c/en/cat\thttp://dbpedia.org/resource/Cat\t{}\n\
                /r/IsA\t/c/en/cat\t/c/en/animal\n";
    let imported = import(Format::ConceptNet, text, &Options::named("cn")).unwrap();
    let links: Vec<String> = imported.links.iter().map(|(_, d)| d.to_string()).collect();
    assert_eq!(
        links,
        [
            "(cn.c/en/cat (cn.r/IsA cn.c/en/animal))",
            "(cn.c/en/cat (cn.r/RelatedTo cn.c/fr/chat))",
            "(cn.c/en/cat (cn.r/ExternalURL dbr.Cat))",
            "cn: namespace 'http://conceptnet.io/'",
            "dbr: namespace 'http://dbpedia.org/resource/'",
        ]
    );
    assert_eq!(imported.statements, 4);
    assert_eq!(
        imported.notes,
        ["edges whose weight, sources and surface text were not read: 2"]
    );
}

#[test]
fn a_line_that_is_not_an_edge_is_an_error_with_its_line() {
    let error = |text: &str| {
        import(Format::ConceptNet, text, &Options::named("cn"))
            .unwrap_err()
            .to_string()
    };
    assert_eq!(
        error("/r/IsA\t/c/en/cat\t/c/en/animal\n/r/IsA\t/c/en/cat\n"),
        "line 2: an edge is `relation`, `start` and `end` separated by tabs, with the assertion's URI before them or not"
    );
    assert_eq!(
        error("/r/IsA\tcat\t/c/en/animal\n"),
        "line 1: `cat` is neither a ConceptNet path (`/c/en/cat`) nor an absolute URL"
    );
}

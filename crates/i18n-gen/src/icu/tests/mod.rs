use super::*;

#[test]
fn parses_literal_text_and_arguments() {
    assert_eq!(
        parse("Hi {name}!").unwrap(),
        vec![
            Node::Text("Hi ".into()),
            Node::Arg("name".into()),
            Node::Text("!".into())
        ]
    );
}

#[test]
fn apostrophes_double_lone_and_quoted() {
    assert_eq!(
        parse("it''s l'unité '{x}' ok").unwrap(),
        vec![Node::Text("it's l'unité {x} ok".into())]
    );
    assert_eq!(parse("a'#b").unwrap(), vec![Node::Text("a'#b".into())]);
}

#[test]
fn plural_with_exact_match_and_pound() {
    let nodes = parse("{count, plural, =0 {none} one {# item} other {# items}}").unwrap();
    let Node::Plural { cases, .. } = &nodes[0] else {
        panic!("not a plural")
    };
    let sels: Vec<&str> = cases.iter().map(|c| c.sel.as_str()).collect();
    assert_eq!(sels, ["=0", "one", "other"]);
    assert_eq!(cases[1].body[0], Node::Pound);
}

#[test]
fn pound_is_literal_outside_plural_and_quotable_inside() {
    assert_eq!(
        parse("No. #{n}").unwrap(),
        vec![Node::Text("No. #".into()), Node::Arg("n".into())]
    );
    let nodes = parse("{c, plural, other {'#' #}}").unwrap();
    let Node::Plural { cases, .. } = &nodes[0] else {
        panic!()
    };
    assert_eq!(cases[0].body, vec![Node::Text("# ".into()), Node::Pound]);
}

#[test]
fn select_needs_other() {
    assert!(parse("{kind, select, baby {Baby} other {Parent}}").is_ok());
    assert!(
        parse("{kind, select, baby {Baby}}")
            .unwrap_err()
            .contains("other")
    );
}

#[test]
fn rejects_everything_outside_the_subset() {
    for bad in [
        "{n, number}",
        "{d, date, short}",
        "{n, selectordinal, other {x}}",
        "{n, plural, offset:1 other {x}}",
        "{n, plural, one {x}}",
        "{n, plural, other {x} other {y}}",
        "{n, plural, many2 {x} other {y}}",
        "{ unclosed",
        "stray }",
        "{}",
        "{1bad}",
        "'{unterminated",
    ] {
        assert!(parse(bad).is_err(), "{bad} should not parse");
    }
}

#[test]
fn collects_arg_kinds_in_order_of_first_appearance() {
    let nodes =
        parse("{b} {n, plural, one {# x {c}} other {y}} {k, select, a {1} other {2}}").unwrap();
    let got: Vec<(String, &str)> = collect_args(&nodes)
        .into_iter()
        .map(|(n, k)| (n, k.as_str()))
        .collect();
    assert_eq!(
        got,
        [
            ("b".into(), "simple"),
            ("n".into(), "plural"),
            ("c".into(), "simple"),
            ("k".into(), "select")
        ]
    );
}

#[test]
fn serialize_round_trips() {
    for src in [
        "l''unité {x}",
        "{n, plural, =0 {none} one {# one} other {# many '#'}}",
        "{k, select, a {A '{'} other {B}}",
    ] {
        let nodes = parse(src).unwrap();
        assert_eq!(parse(&serialize(&nodes, false)).unwrap(), nodes, "{src}");
    }
}

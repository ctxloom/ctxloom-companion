//! The loadout document: `loadout --format yaml`.

use super::*;

fn parse(text: &str) -> Loadout {
    parse_loadout(text).unwrap_or_else(|e| panic!("{e}"))
}

fn refused(text: &str) -> ContractError {
    parse_loadout(text).expect_err("should be refused")
}

fn shape(path: &str, detail_starts: &str) -> impl Fn(&ContractError) -> bool {
    let (path, detail_starts) = (path.to_string(), detail_starts.to_string());
    move |e| {
        matches!(e, ContractError::LoadoutShape { path: p, detail }
            if *p == path && detail.starts_with(&detail_starts))
    }
}

#[test]
fn test_a_run_section_is_kept_as_the_hosts_to_read() {
    let lo = parse("run:\n  version: 1.0.0\n  fragments:\n    guide:\n      content: x\n");

    let run = lo.run.expect("a run section");
    assert_eq!(run.get("version").and_then(Value::as_str), Some("1.0.0"));
    assert!(lo.init.is_zero());
}

#[test]
fn test_an_init_section_alone_is_a_loadout_with_no_run() {
    let lo = parse("init:\n  tooling: |\n    RUN apk add jq\n");

    assert_eq!(lo.init.tooling, "RUN apk add jq\n");
    assert_eq!(lo.run, None);
}

#[test]
fn test_every_init_field_is_read_by_name() {
    let lo = parse(
        "init:\n  setup_guidance: ask first\n  tooling: jq\n  legacy_context:\n    - docs/a.md\n    - docs/b.md\n  questions:\n    - id: q1\n      prompt: Which one?\n",
    );

    assert_eq!(lo.init.setup_guidance, "ask first");
    assert_eq!(lo.init.tooling, "jq");
    assert_eq!(lo.init.legacy_context, ["docs/a.md", "docs/b.md"]);
    assert_eq!(
        lo.init.questions,
        [Question {
            id: "q1".to_string(),
            prompt: "Which one?".to_string()
        }]
    );
    assert!(!lo.init.is_zero());
}

#[test]
fn test_each_init_field_alone_makes_the_section_non_zero() {
    for text in [
        "init:\n  setup_guidance: a\n",
        "init:\n  tooling: a\n",
        "init:\n  legacy_context:\n    - a\n",
        "init:\n  questions:\n    - id: a\n      prompt: b\n",
    ] {
        assert!(!parse(text).init.is_zero(), "{text}");
    }
}

#[test]
fn test_both_sections_are_one_document() {
    let lo = parse("run:\n  version: 1.0.0\ninit:\n  tooling: jq\n");

    assert!(lo.run.is_some());
    assert_eq!(lo.init.tooling, "jq");
}

#[test]
fn test_a_null_run_beside_an_init_is_no_run() {
    let lo = parse("run:\ninit:\n  tooling: jq\n");

    assert_eq!(lo.run, None);
}

#[test]
fn test_scalars_are_their_text_with_no_coercion() {
    let lo =
        parse("init:\n  setup_guidance: 5\n  tooling: yes\n  legacy_context:\n    - 1.0\n    -\n");

    assert_eq!(lo.init.setup_guidance, "5");
    assert_eq!(lo.init.tooling, "yes");
    assert_eq!(lo.init.legacy_context, ["1.0", ""]);
}

#[test]
fn test_a_null_field_is_empty() {
    let lo = parse("run:\n  version: 1\ninit:\n  tooling:\n  setup_guidance:\n  legacy_context:\n  questions:\n  extra: 1\n");

    assert!(lo.init.is_zero());
}

#[test]
fn test_a_document_start_marker_is_read_in_stride() {
    let lo = parse("# c\n---\ninit:\n  tooling: jq\n");

    assert_eq!(lo.init.tooling, "jq");
}

#[test]
fn test_a_document_with_neither_section_is_refused_with_its_size() {
    for text in ["", "# only a comment\n", "version: 1\nfragments:\n  a: x\n"] {
        assert_eq!(
            refused(text),
            ContractError::LoadoutEmpty {
                bytes: text.len() as u64
            },
            "{text:?}"
        );
    }
}

#[test]
fn test_an_init_section_with_nothing_in_it_and_no_run_is_refused() {
    assert!(matches!(
        refused("init:\n  tooling:\n"),
        ContractError::LoadoutEmpty { .. }
    ));
}

#[test]
fn test_unknown_keys_are_skipped_and_said_with_where_they_stand() {
    let lo = parse(
        "extra: 1\nrun:\n  version: 1\ninit:\n  tooling: jq\n  hint: x\n  questions:\n    - id: a\n      prompt: b\n      why: c\n",
    );

    assert_eq!(
        lo.unknown,
        [
            UnknownKey {
                site: "the top level".to_string(),
                key: "extra".to_string()
            },
            UnknownKey {
                site: "init".to_string(),
                key: "hint".to_string()
            },
            UnknownKey {
                site: "init.questions[]".to_string(),
                key: "why".to_string()
            },
        ]
    );
    assert_eq!(lo.init.tooling, "jq");
}

#[test]
fn test_a_loadout_with_nothing_unknown_says_nothing() {
    assert_eq!(
        parse("run:\n  version: 1\ninit:\n  tooling: jq\n").unknown,
        []
    );
}

#[test]
fn test_the_run_sections_own_keys_are_the_hosts_to_judge() {
    let lo = parse("run:\n  anything_at_all: 1\n");

    assert_eq!(lo.unknown, []);
}

#[test]
fn test_the_known_keys_are_exactly_the_ones_read() {
    assert_eq!(TOP_KEYS, ["init", "run"]);
    assert_eq!(
        INIT_KEYS,
        ["legacy_context", "questions", "setup_guidance", "tooling"]
    );
    assert_eq!(QUESTION_KEYS, ["id", "prompt"]);
}

#[test]
fn test_a_top_level_that_is_no_mapping_is_refused() {
    for (text, found) in [("- a\n", "a list"), ("just text\n", "a string")] {
        assert!(
            shape(
                "(document)",
                &format!("expected a mapping at the top level, found {found}")
            )(&refused(text)),
            "{text}"
        );
    }
}

#[test]
fn test_a_run_that_is_no_mapping_is_refused() {
    assert!(shape("run", "expected a mapping")(&refused("run: text\n")));
    assert!(shape("run", "expected a mapping")(&refused(
        "run:\n  - a\n"
    )));
}

#[test]
fn test_an_init_that_is_no_mapping_is_refused() {
    assert!(shape("init", "expected a mapping")(&refused(
        "init: text\n"
    )));
    assert!(shape("init", "expected a mapping")(&refused(
        "init:\n  - a\n"
    )));
}

#[test]
fn test_values_of_the_wrong_shape_are_refused_naming_the_path() {
    let cases = [
        ("init:\n  tooling:\n    - a\n", "init.tooling"),
        (
            "init:\n  setup_guidance:\n    k: v\n",
            "init.setup_guidance",
        ),
        ("init:\n  legacy_context: text\n", "init.legacy_context"),
        (
            "init:\n  legacy_context:\n    - k: v\n",
            "init.legacy_context",
        ),
        ("init:\n  questions: text\n", "init.questions"),
        ("init:\n  questions:\n    - text\n", "init.questions[]"),
        (
            "init:\n  questions:\n    - id:\n        - a\n",
            "init.questions[].id",
        ),
        (
            "init:\n  questions:\n    - prompt:\n        k: v\n",
            "init.questions[].prompt",
        ),
    ];
    for (text, path) in cases {
        assert!(shape(path, "expected")(&refused(text)), "{text}");
    }
}

#[test]
fn test_text_the_yaml_reader_refuses_is_a_syntax_error_with_its_line() {
    let err = refused("init:\n  tooling: jq\nrun: [\n");

    let ContractError::LoadoutSyntax { line, .. } = err else {
        panic!("{err:?}")
    };
    assert!(line >= 1);
}

#[test]
fn test_a_byte_order_mark_is_not_part_of_the_first_key() {
    let lo = parse("\u{feff}init:\n  tooling: jq\n");

    assert_eq!(lo.init.tooling, "jq");
}

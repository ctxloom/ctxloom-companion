//! The companion standard's conformance check: a conforming loadout passes,
//! and each rule has a fixture that breaks it and nothing else.

use coded_diagnostic::Diagnostic;

use super::*;
use crate::standard::{
    ALWAYS_LOADED_MAX_CHARS, FRAGMENT_MAX_CHARS, PREMISE_MAX_CHARS, RETIRED_KEYS,
};

const CONFORMING: &str = include_str!("../tests/fixtures/conforming.loadout.yaml");

/// Each rule and the fixture that breaks it: the rule's code (less the
/// crate's prefix) names the file.
const VIOLATING: [(&str, &str); 11] = [
    (
        "violation-key-not-allowed",
        include_str!("../tests/fixtures/violating/key-not-allowed.loadout.yaml"),
    ),
    (
        "violation-premise-prefix",
        include_str!("../tests/fixtures/violating/premise-prefix.loadout.yaml"),
    ),
    (
        "violation-premise-too-long",
        include_str!("../tests/fixtures/violating/premise-too-long.loadout.yaml"),
    ),
    (
        "violation-premise-not-one-sentence",
        include_str!("../tests/fixtures/violating/premise-not-one-sentence.loadout.yaml"),
    ),
    (
        "violation-fragment-too-long",
        include_str!("../tests/fixtures/violating/fragment-too-long.loadout.yaml"),
    ),
    (
        "violation-always-loaded-too-long",
        include_str!("../tests/fixtures/violating/always-loaded-too-long.loadout.yaml"),
    ),
    (
        "violation-skeleton-missing",
        include_str!("../tests/fixtures/violating/skeleton-missing.loadout.yaml"),
    ),
    (
        "violation-hook-command-is-one-string",
        include_str!("../tests/fixtures/violating/hook-command-is-one-string.loadout.yaml"),
    ),
    (
        "violation-hook-args-missing",
        include_str!("../tests/fixtures/violating/hook-args-missing.loadout.yaml"),
    ),
    (
        "violation-hook-not-hook-subcommand",
        include_str!("../tests/fixtures/violating/hook-not-hook-subcommand.loadout.yaml"),
    ),
    (
        "violation-hook-wrong-program",
        include_str!("../tests/fixtures/violating/hook-wrong-program.loadout.yaml"),
    ),
];

const DEMO: Tool<'static> = Tool {
    name: "demo",
    program: "demo",
};

fn found(text: &str) -> Vec<Violation> {
    check_conformance(&DEMO, text).unwrap_or_else(|e| panic!("{e}"))
}

fn codes(violations: &[Violation]) -> Vec<String> {
    violations.iter().map(|v| v.code().to_string()).collect()
}

/// The conforming fixture with `from` replaced by `to`.
fn changed(from: &str, to: &str) -> String {
    assert!(CONFORMING.contains(from), "{from}");
    CONFORMING.replacen(from, to, 1)
}

fn code(rule: &str) -> String {
    format!("companion-contract-{rule}")
}

#[test]
fn test_a_conforming_loadout_has_no_violations() {
    assert_eq!(found(CONFORMING), []);
}

#[test]
fn test_each_rules_fixture_breaks_that_rule_and_nothing_else() {
    for (rule, text) in VIOLATING {
        assert_eq!(codes(&found(text)), [code(rule)], "{rule}");
    }
}

#[test]
fn test_every_rule_the_catalog_names_has_a_fixture() {
    let mut from_samples: Vec<String> = crate::diagnostic_samples()
        .iter()
        .map(|d| d.code().to_string())
        .filter(|c| c.starts_with("companion-contract-violation-"))
        .collect();
    from_samples.sort_unstable();
    let mut with_fixture: Vec<String> = VIOLATING.iter().map(|(rule, _)| code(rule)).collect();
    with_fixture.sort_unstable();

    assert_eq!(from_samples, with_fixture);
}

#[test]
fn test_a_violation_says_where_it_is() {
    let paths: Vec<String> = [
        "violation-key-not-allowed",
        "violation-premise-prefix",
        "violation-hook-wrong-program",
    ]
    .iter()
    .flat_map(|rule| {
        let text = VIOLATING
            .iter()
            .find(|(r, _)| r == rule)
            .expect("fixture")
            .1;
        found(text)
            .iter()
            .map(|v| v.path().to_string())
            .collect::<Vec<_>>()
    })
    .collect();

    assert_eq!(
        paths,
        ["run", "run.fragments.demo", "run.hooks.pre_tool[0]"]
    );
}

#[test]
fn test_each_retired_key_is_refused_in_run_and_in_a_fragment() {
    assert_eq!(
        RETIRED_KEYS,
        [
            "author",
            "description",
            "distilled",
            "installation",
            "notes",
            "tags"
        ]
    );
    for key in RETIRED_KEYS {
        let in_run = changed(
            "  version: 1.0.0\n",
            &format!("  version: 1.0.0\n  {key}: x\n"),
        );
        let in_fragment = changed(
            "      content: |\n        # demo",
            &format!("      {key}: x\n      content: |\n        # demo"),
        );
        assert_eq!(
            codes(&found(&in_run)),
            [code("violation-key-not-allowed")],
            "{key}"
        );
        assert_eq!(
            codes(&found(&in_fragment)),
            [code("violation-key-not-allowed")],
            "{key}"
        );
    }
}

#[test]
fn test_the_keys_the_host_would_take_but_the_standard_does_not_are_refused() {
    let cases = [
        changed(
            "  version: 1.0.0\n",
            "  version: 1.0.0\n  requires:\n    commands:\n      - x\n",
        ),
        changed(
            "  version: 1.0.0\n",
            "  version: 1.0.0\n  skills:\n    s:\n      path: p\n",
        ),
        changed("init:\n", "init:\n  legacy_context:\n    - docs/a.md\n"),
        changed("    - id: area\n", "    - id: area\n      why: x\n"),
        changed(
            "  commands:\n    demo-setup:\n",
            "  commands:\n    demo-setup:\n      description: x\n",
        ),
        changed(
            "        tool: shell\n",
            "        tool: shell\n        tags: x\n",
        ),
    ];
    for text in cases {
        assert_eq!(
            codes(&found(&text)),
            [code("violation-key-not-allowed")],
            "{text}"
        );
    }
}

#[test]
fn test_a_top_level_key_other_than_run_and_init_is_refused() {
    let text = format!("{CONFORMING}extra: 1\n");

    assert_eq!(codes(&found(&text)), [code("violation-key-not-allowed")]);
}

#[test]
fn test_the_limits_are_inclusive() {
    assert_eq!(
        (
            PREMISE_MAX_CHARS,
            FRAGMENT_MAX_CHARS,
            ALWAYS_LOADED_MAX_CHARS
        ),
        (200, 3000, 400)
    );
    let premise = |chars: usize| {
        let prefix = "You are about to ";
        changed(
            "You are about to build a demo project with the demo tool.",
            &format!("{prefix}{}", "x".repeat(chars - prefix.len())),
        )
    };
    assert_eq!(found(&premise(PREMISE_MAX_CHARS)), []);
    assert_eq!(
        codes(&found(&premise(PREMISE_MAX_CHARS + 1))),
        [code("violation-premise-too-long")]
    );
}

const SKELETON: &str = "# demo: build demo projects\n\n## Do\n- Run `demo build`.\n\n## Don't\n- Edit generated files.\n\n## Commands\n- `demo build`\n\n## More\n`demo --help`\n";

/// The conforming fixture with the demo fragment's content replaced.
fn with_content(content: &str) -> String {
    let start = CONFORMING
        .find("      content: |\n        # demo")
        .expect("the fragment");
    let end = CONFORMING.find("  hooks:").expect("hooks");
    let block: String = content
        .lines()
        .map(|l| {
            if l.is_empty() {
                "\n".to_string()
            } else {
                format!("        {l}\n")
            }
        })
        .collect();
    format!(
        "{}      content: |\n{block}{}",
        &CONFORMING[..start],
        &CONFORMING[end..]
    )
}

#[test]
fn test_a_fragments_size_is_its_content_in_characters_not_bytes() {
    let sized = |chars: usize| {
        let filler = chars - SKELETON.chars().count() - 1;
        with_content(&format!("{SKELETON}{}\n", "\u{e9}".repeat(filler)))
    };

    assert_eq!(found(&sized(FRAGMENT_MAX_CHARS)), []);
    assert_eq!(
        codes(&found(&sized(FRAGMENT_MAX_CHARS + 1))),
        [code("violation-fragment-too-long")]
    );
}

#[test]
fn test_an_always_loaded_fragment_is_one_with_no_premise_and_may_be_short() {
    let always = |chars: usize| {
        CONFORMING.replacen(
            "  hooks:",
            &format!(
                "    note:\n      content: |\n        {}\n  hooks:",
                "x".repeat(chars - 1)
            ),
            1,
        )
    };

    assert_eq!(found(&always(ALWAYS_LOADED_MAX_CHARS)), []);
    assert_eq!(
        codes(&found(&always(ALWAYS_LOADED_MAX_CHARS + 1))),
        [code("violation-always-loaded-too-long")]
    );
}

#[test]
fn test_a_prompt_hook_has_no_command_to_check() {
    let text = CONFORMING.replacen(
        "      - command: demo\n        args:\n          - hook\n          - pre-tool\n        tool: shell\n        type: command\n",
        "      - prompt: Check the plan first.\n        type: prompt\n",
        1,
    );

    assert_eq!(found(&text), []);
}

#[test]
fn test_the_skeleton_title_names_the_tool() {
    let text = changed(
        "# demo: build demo projects",
        "# other: build demo projects",
    );

    assert_eq!(codes(&found(&text)), [code("violation-skeleton-missing")]);
}

#[test]
fn test_the_skeleton_sections_are_in_order() {
    let text = changed("## Do\n", "## Don't\n").replacen(
        "## Don't\n        - Edit",
        "## Do\n        - Edit",
        1,
    );

    assert_eq!(codes(&found(&text)), [code("violation-skeleton-missing")]);
}

#[test]
fn test_a_document_the_reader_refuses_is_an_error_not_a_pass() {
    assert!(matches!(
        check_conformance(&DEMO, "run: [\n"),
        Err(ContractError::LoadoutSyntax { .. })
    ));
    assert!(matches!(
        check_conformance(&DEMO, "# nothing\n"),
        Err(ContractError::LoadoutEmpty { .. })
    ));
}

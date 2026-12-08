//! The errors' English, their codes, and the catalog.

presentation::english_for!(&[crate::EN_US.1]);

use super::diagnostic_samples;

#[test]
fn test_each_error_says_what_failed_in_its_catalog_english() {
    let english: Vec<String> = diagnostic_samples().iter().map(|d| d.english()).collect();

    assert_eq!(
        english,
        [
            "the version answer is not a JSON object of the expected shape: expected value at line 1",
            "the version answer has no version",
            "the version answer is an envelope of a version this reader does not read",
            "the version answer is an envelope that carries an error, not an answer",
            "the version answer's lock_protocol is not a number from 0 to 4294967295",
            "the loadout is not YAML the reader accepts (line 3): bad indent",
            "the loadout's init.tooling is the wrong shape: expected a string, found a list",
            "the loadout declares neither a run section nor an init section (12 bytes)",
            "run has a key the companion standard does not allow: description",
            "the premise of run.fragments.demo does not start with \"You are about to\"",
            "the premise of run.fragments.demo is 201 characters, over the limit of 200",
            "the premise of run.fragments.demo is more than one sentence",
            "the fragment run.fragments.demo is 3001 characters, over the limit of 3000",
            "the always-loaded fragment run.fragments.note is 401 characters, over the limit of 400",
            "the fragment run.fragments.demo lacks its skeleton part: ## Commands",
            "the hook run.hooks.pre_tool[0] gives its command as one string to be split; use command and args",
            "the hook run.hooks.pre_tool[0] has no args",
            "the hook run.hooks.pre_tool[0] does not run `<tool> hook <purpose>`",
            "the hook run.hooks.pre_tool[0] runs other-tool, not demo",
        ]
    );
}

#[test]
fn test_codes_are_prefixed_with_the_crate_name() {
    let codes: Vec<String> = diagnostic_samples()
        .iter()
        .map(|d| d.code().to_string())
        .collect();

    assert_eq!(
        codes,
        [
            "companion-contract-version-syntax",
            "companion-contract-version-missing",
            "companion-contract-version-envelope",
            "companion-contract-version-failed",
            "companion-contract-version-bad",
            "companion-contract-loadout-syntax",
            "companion-contract-loadout-shape",
            "companion-contract-loadout-empty",
            "companion-contract-violation-key-not-allowed",
            "companion-contract-violation-premise-prefix",
            "companion-contract-violation-premise-too-long",
            "companion-contract-violation-premise-not-one-sentence",
            "companion-contract-violation-fragment-too-long",
            "companion-contract-violation-always-loaded-too-long",
            "companion-contract-violation-skeleton-missing",
            "companion-contract-violation-hook-command-is-one-string",
            "companion-contract-violation-hook-args-missing",
            "companion-contract-violation-hook-not-hook-subcommand",
            "companion-contract-violation-hook-wrong-program",
        ]
    );
}

#[test]
fn test_every_error_has_a_catalog_message_with_exactly_its_args() {
    use fluent_syntax::ast::{Entry, Expression, InlineExpression, PatternElement};

    let resource = fluent_syntax::parser::parse(super::EN_US.1).expect("the catalog parses");
    let mut catalog: Vec<String> = Vec::new();
    for entry in &resource.body {
        if let Entry::Message(m) = entry {
            let mut vars: Vec<&str> = m
                .value
                .iter()
                .flat_map(|p| p.elements.iter())
                .filter_map(|e| match e {
                    PatternElement::Placeable {
                        expression: Expression::Inline(InlineExpression::VariableReference { id }),
                    } => Some(id.name),
                    _ => None,
                })
                .collect();
            vars.sort_unstable();
            catalog.push(format!("{}({})", m.id.name, vars.join(",")));
        }
    }
    catalog.sort_unstable();
    let mut sampled: Vec<String> = diagnostic_samples()
        .iter()
        .map(|s| {
            let mut args: Vec<&str> = s.args().into_iter().map(|(n, _)| n).collect();
            args.sort_unstable();
            format!("{}({})", s.code(), args.join(","))
        })
        .collect();
    sampled.sort_unstable();

    assert_eq!(
        catalog, sampled,
        "catalog messages and samples, with their args"
    );
}

#[test]
fn test_display_is_the_code_and_args_never_english() {
    for sample in diagnostic_samples() {
        assert_eq!(
            sample.to_string(),
            coded_diagnostic::Report::of(&*sample).to_string(),
            "{}",
            sample.code()
        );
        assert!(sample.to_string().starts_with(sample.code()), "{sample}");
    }
}

/// The generated page is what the catalog makes: after a change to the
/// catalog, `just regen-diagnostic-pages`.
#[test]
fn test_the_diagnostics_page_is_current() {
    let (name, text) = super::EN_US;
    let on_disk = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../../docs/diagnostics/",
        env!("CARGO_PKG_NAME"),
        ".md"
    ));
    assert_eq!(
        coded_diagnostic::catalog::check_page(name, text, on_disk),
        []
    );
}

#[test]
fn test_the_docs_anchor_each_code_on_the_crates_page() {
    let (name, docs) = super::DOCS;
    assert_eq!(name, env!("CARGO_PKG_NAME"));
    assert_eq!(
        docs.url("demo-gap"),
        format!(
            "https://github.com/ctxloom/ctxloom-companion/blob/main/docs/diagnostics/{name}.md#demo-gap"
        )
    );
}

use super::*;

const CONFORMING: &str = include_str!(
    "../../../../core/domain/companion-contract/tests/fixtures/conforming.loadout.yaml"
);
const VIOLATING: &str = include_str!(
    "../../../../core/domain/companion-contract/tests/fixtures/violating/premise-prefix.loadout.yaml"
);

fn args(of: &[&str]) -> Vec<String> {
    of.iter().map(ToString::to_string).collect()
}

fn ran(of: &[&str], stdin: &str) -> (u8, String, String) {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run(&args(of), stdin, &mut out, &mut err);
    (
        code,
        String::from_utf8(out).expect("utf-8"),
        String::from_utf8(err).expect("utf-8"),
    )
}

#[test]
fn test_a_conforming_loadout_prints_ok_and_exits_zero() {
    assert_eq!(
        ran(&["demo", "demo"], CONFORMING),
        (0, "ok   conforms (demo)\n".to_string(), String::new())
    );
}

#[test]
fn test_a_violation_is_printed_in_english_with_its_code_and_exits_one() {
    let (code, out, _) = ran(&["demo", "demo"], VIOLATING);

    assert_eq!(code, 1);
    assert_eq!(
        out,
        "FAIL conforms (demo): 1 violation\n  companion-contract-violation-premise-prefix: the premise of run.fragments.demo does not start with \"You are about to\"\n"
    );
}

#[test]
fn test_a_loadout_the_contract_cannot_read_exits_two_saying_why() {
    let (code, out, err) = ran(&["demo", "demo"], "run: [\n");

    assert_eq!((code, out.as_str()), (2, ""));
    assert!(err.contains("companion-contract-loadout-syntax"), "{err}");
}

#[test]
fn test_the_wrong_arguments_exit_two_with_usage() {
    for of in [&[][..], &["demo"], &["a", "b", "c"]] {
        let (code, out, err) = ran(of, CONFORMING);

        assert_eq!((code, out.as_str()), (2, ""), "{of:?}");
        assert!(
            err.starts_with("usage: companion-conform <tool> <program>"),
            "{err}"
        );
    }
}

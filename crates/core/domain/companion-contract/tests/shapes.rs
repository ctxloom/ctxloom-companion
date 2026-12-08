//! What the emitters print today must keep reading: the shapes local-pins,
//! taskloom and ctxloom's test companion write, kept verbatim in
//! `tests/fixtures/`.

use companion_contract::{parse_loadout, Version};

const LOCAL_PINS_LOADOUT: &str = include_str!("fixtures/local-pins.loadout.yaml");
const TASKLOOM_LOADOUT: &str = include_str!("fixtures/taskloom.loadout.yaml");
const TASKLOOM_VERSION: &str = include_str!("fixtures/taskloom.version.json");
const TASKLOOM_VERSION_BARE: &str = include_str!("fixtures/taskloom.version.bare.json");
const LOCAL_PINS_VERSION: &str = include_str!("fixtures/local-pins.version.json");
const LTK_VERSION_BARE: &str = include_str!("fixtures/ltk.version.bare.json");
const STUB_VERSION: &str = include_str!("fixtures/stub.version.json");
const STUB_LOADOUT: &str = include_str!("fixtures/stub.loadout.yaml");

#[test]
fn test_local_pins_loadout_reads_with_a_run_bundle_and_install_text() {
    let lo = parse_loadout(LOCAL_PINS_LOADOUT).expect("reads");

    let run = lo.run.expect("a run section");
    assert_eq!(
        run.get("author").and_then(angzarr_yaml::Value::as_str),
        Some("local-pins")
    );
    assert!(lo
        .init
        .tooling
        .starts_with("local-pins: install `cargo-local-pins`"));
    assert_eq!(lo.unknown, []);
}

#[test]
fn test_taskloom_loadout_reads_with_its_setup_guidance_and_question() {
    let lo = parse_loadout(TASKLOOM_LOADOUT).expect("reads");

    assert!(lo.run.is_some());
    assert!(!lo.init.setup_guidance.is_empty());
    assert_eq!(lo.init.questions.len(), 1);
    assert_eq!(lo.unknown, []);
}

#[test]
fn test_the_stub_companions_loadout_reads_as_a_run_section() {
    let lo = parse_loadout(STUB_LOADOUT).expect("reads");

    assert!(lo.run.is_some());
}

#[test]
fn test_local_pins_envelope_reads_with_no_lock_protocol() {
    let answer = Version::from_json(LOCAL_PINS_VERSION.as_bytes()).expect("reads");

    assert_eq!(answer.name, "local-pins");
    assert_eq!(answer.lock_protocol, 0);
}

#[test]
fn test_ltks_bare_answer_is_the_old_shape_and_still_reads() {
    let answer = Version::from_json(LTK_VERSION_BARE.as_bytes()).expect("reads");

    assert_eq!(answer.name, "ltk");
    assert_eq!(answer.lock_protocol, 2);
}

#[test]
fn test_taskloom_bare_answer_is_the_old_shape_and_still_reads() {
    let bare = Version::from_json(TASKLOOM_VERSION_BARE.as_bytes()).expect("reads");
    let enveloped = Version::from_json(TASKLOOM_VERSION.as_bytes()).expect("reads");

    assert_eq!(bare.version, enveloped.version);
}

#[test]
fn test_taskloom_version_reads_with_its_lock_protocol() {
    let answer = Version::from_json(TASKLOOM_VERSION.as_bytes()).expect("reads");

    assert_eq!(answer.name, "taskloom");
    assert!(answer.version.starts_with("v0."));
    assert_eq!(answer.lock_protocol, 2);
}

#[test]
fn test_the_stub_companions_version_has_no_lock_protocol() {
    let answer = Version::from_json(STUB_VERSION.as_bytes()).expect("reads");

    assert_eq!(answer.name, "ctxloom-companion-stub");
    assert_eq!(answer.version, "0.0.0-stub");
    assert_eq!(answer.lock_protocol, 0);
}

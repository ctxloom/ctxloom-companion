//! The two sides of the contract meet: what this crate prints, the contract
//! reads.

use companion::{loadout, Asked, Version};
use companion_contract::{parse_loadout, Version as Answer};
use presentation::{render, Format};

const LOCAL_PINS_LOADOUT: &str = include_str!(
    "../../../../core/domain/companion-contract/tests/fixtures/local-pins.loadout.yaml"
);

fn printed_version(format: Format, version: &Version) -> Vec<u8> {
    let mut out = Vec::new();
    render(&mut out, format, version).expect("written");
    out
}

#[test]
fn test_the_json_a_tool_prints_is_the_answer_a_host_reads() {
    let printed = printed_version(Format::Json, &Version::new("demo", "1.2.3", 2));

    let read = Answer::from_json(&printed).expect("the contract reads what the tool prints");

    assert_eq!(read, Answer::new("demo", "1.2.3", 2));
}

#[test]
fn test_a_tool_without_a_lock_protocol_prints_an_answer_that_reads_as_zero() {
    let printed = printed_version(Format::Json, &Version::new("demo", "1.2.3", 0));

    let read = Answer::from_json(&printed).expect("reads");

    assert_eq!(read.lock_protocol, 0);
}

#[test]
fn test_the_text_a_tool_prints_is_the_bare_version() {
    let printed = printed_version(Format::Text, &Version::new("demo", "1.2.3", 2));

    assert_eq!(printed, b"1.2.3\n");
}

#[test]
fn test_the_loadout_a_tool_prints_is_the_document_a_host_reads() {
    let mut out = Vec::new();
    loadout(Some(Asked::Yaml), LOCAL_PINS_LOADOUT, &mut out).expect("printed");

    let read = parse_loadout(std::str::from_utf8(&out).expect("utf-8")).expect("reads");

    assert!(read.run.is_some());
    assert!(!read.init.tooling.is_empty());
}

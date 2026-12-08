//! The version answer: `version --format json`.

use super::*;
use crate::VERSION_TYPE;

fn read(text: &str) -> Version<'static> {
    Version::from_json(text.as_bytes()).unwrap_or_else(|e| panic!("{e}"))
}

fn refused(text: &str) -> ContractError {
    Version::from_json(text.as_bytes()).expect_err("should be refused")
}

#[test]
fn test_a_version_reads_what_it_writes() {
    let answer = Version::new("demo", "1.2.3", 2);

    let written = serde_json::to_string(&answer).expect("serializes");

    assert_eq!(read(&written), answer);
}

#[test]
fn test_fields_are_written_in_the_order_name_version_lock_protocol() {
    let written = serde_json::to_string(&Version::new("demo", "1.2.3", 2)).expect("serializes");

    assert_eq!(
        written,
        r#"{"name":"demo","version":"1.2.3","lock_protocol":2}"#
    );
}

#[test]
fn test_a_zero_lock_protocol_is_left_out_and_reads_back_as_zero() {
    let answer = Version::new("demo", "1.2.3", 0);

    let written = serde_json::to_string(&answer).expect("serializes");

    assert_eq!(written, r#"{"name":"demo","version":"1.2.3"}"#);
    assert_eq!(read(&written).lock_protocol, 0);
}

#[test]
fn test_a_borrowed_answer_and_an_owned_one_are_equal() {
    let owned = read(r#"{"name":"demo","version":"1.2.3"}"#);

    assert_eq!(owned, Version::new("demo", "1.2.3", 0));
}

#[test]
fn test_a_field_the_reader_does_not_know_is_ignored() {
    let answer = read(r#"{"name":"demo","version":"1","extra":{"x":1}}"#);

    assert_eq!(answer, Version::new("demo", "1", 0));
}

#[test]
fn test_a_missing_name_reads_as_empty() {
    assert_eq!(read(r#"{"version":"1"}"#).name, "");
}

#[test]
fn test_a_trailing_newline_after_the_document_is_read() {
    assert_eq!(read("{\"name\":\"d\",\"version\":\"1\"}\n").version, "1");
}

#[test]
fn test_text_that_is_no_json_is_refused() {
    assert!(matches!(
        refused("not json"),
        ContractError::VersionSyntax { .. }
    ));
}

#[test]
fn test_a_document_that_is_no_object_is_refused() {
    for text in ["[]", "\"1.2.3\"", "3", "null"] {
        assert!(
            matches!(refused(text), ContractError::VersionSyntax { .. }),
            "{text}"
        );
    }
}

#[test]
fn test_a_missing_version_is_refused_never_read_as_empty() {
    assert_eq!(refused(r#"{"name":"demo"}"#), ContractError::VersionMissing);
}

#[test]
fn test_an_empty_or_null_version_is_refused() {
    for text in [
        r#"{"name":"demo","version":""}"#,
        r#"{"name":"demo","version":null}"#,
    ] {
        assert_eq!(refused(text), ContractError::VersionMissing, "{text}");
    }
}

#[test]
fn test_a_field_of_the_wrong_type_is_refused() {
    for text in [
        r#"{"name":"demo","version":3}"#,
        r#"{"name":7,"version":"1"}"#,
        r#"{"name":"demo","version":"1","lock_protocol":"2"}"#,
    ] {
        assert!(
            matches!(refused(text), ContractError::VersionSyntax { .. }),
            "{text}"
        );
    }
}

#[test]
fn test_a_lock_protocol_outside_zero_to_u32_max_is_refused_naming_the_field() {
    for text in [
        r#"{"name":"d","version":"1","lock_protocol":-1}"#,
        r#"{"name":"d","version":"1","lock_protocol":4294967296}"#,
    ] {
        assert_eq!(
            refused(text),
            ContractError::VersionBad {
                field: "lock_protocol".to_string()
            },
            "{text}"
        );
    }
}

#[test]
fn test_the_largest_lock_protocol_is_read() {
    let answer = read(r#"{"name":"d","version":"1","lock_protocol":4294967295}"#);

    assert_eq!(answer.lock_protocol, u32::MAX);
}

#[test]
fn test_the_bare_text_form_is_the_version_on_its_own_line() {
    let mut out = Vec::new();

    Version::new("demo", "1.2.3", 2)
        .write_text(&mut out)
        .expect("writes");

    assert_eq!(out, b"1.2.3\n");
}

const ENVELOPE: &str = r#"{"tidemark":1,"source":"demo","type":"companion.v1.Version","value":{"name":"demo","version":"1.2.3","lock_protocol":2},"notes":[],"error":null}"#;

#[test]
fn test_the_family_envelope_is_read_for_its_answer() {
    assert_eq!(read(ENVELOPE), Version::new("demo", "1.2.3", 2));
}

#[test]
fn test_the_envelope_is_read_pretty_printed_with_a_trailing_newline() {
    let pretty = serde_json::to_string_pretty(
        &serde_json::from_str::<serde_json::Value>(ENVELOPE).expect("json"),
    )
    .expect("pretty");

    assert_eq!(read(&format!("{pretty}\n")).version, "1.2.3");
}

#[test]
fn test_any_tools_type_name_is_read_the_type_names_the_answers_schema_not_a_gate() {
    let text = ENVELOPE.replace("companion.v1.Version", "taskloom.cli.v1.Version");

    assert_eq!(read(&text).name, "demo");
}

#[test]
fn test_the_bare_answer_is_the_old_shape_and_is_still_read() {
    let old = r#"{"name":"demo","version":"1.2.3","lock_protocol":2}"#;

    assert_eq!(read(old), read(ENVELOPE));
}

#[test]
fn test_an_envelope_of_a_version_this_reader_does_not_read_is_refused() {
    let newer = ENVELOPE.replace(r#""tidemark":1"#, r#""tidemark":2"#);

    assert_eq!(refused(&newer), ContractError::VersionEnvelope);
}

#[test]
fn test_an_envelope_that_carries_an_error_is_no_answer() {
    let failed = ENVELOPE.replace(
        r#""error":null"#,
        r#""error":{"tidemark":1,"source":"demo","message":"boom","code":"demo-boom","severity_text":"ERROR","severity_number":17,"tags":[],"children":[],"rendered":"x"}"#,
    );

    assert_eq!(refused(&failed), ContractError::VersionFailed);
}

#[test]
fn test_an_envelope_with_no_value_or_a_value_without_a_version_is_refused_as_missing() {
    for text in [
        r#"{"tidemark":1,"source":"demo","type":null,"value":null,"notes":[],"error":null}"#,
        r#"{"tidemark":1,"source":"demo","type":"t","value":{"name":"demo"},"notes":[],"error":null}"#,
        r#"{"tidemark":1,"source":"demo","type":"t","value":{"name":"demo","version":""},"notes":[],"error":null}"#,
    ] {
        assert_eq!(refused(text), ContractError::VersionMissing, "{text}");
    }
}

#[test]
fn test_an_envelope_value_of_the_wrong_shape_is_refused() {
    let text = ENVELOPE.replace(r#""lock_protocol":2"#, r#""lock_protocol":-3"#);

    assert_eq!(
        refused(&text),
        ContractError::VersionBad {
            field: "lock_protocol".to_string()
        }
    );
}

#[test]
fn test_the_answers_schema_name_is_one_constant() {
    assert_eq!(VERSION_TYPE, "companion.v1.Version");
}

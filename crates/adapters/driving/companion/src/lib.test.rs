//! The companion contract: `version` and `loadout`.

use presentation::Format;

use super::{loadout, write_version, Asked, LoadoutError, Version};

const DOCUMENT: &str = "# demo's loadout\nrun:\n  version: 1.0.0\n";

fn printed(asked: Option<Asked>) -> (Result<(), LoadoutError>, String) {
    let mut out = Vec::new();
    let result = loadout(asked, DOCUMENT, &mut out);
    (result, String::from_utf8(out).expect("utf-8"))
}

#[test]
fn test_asked_reads_yaml_and_presentations_formats() {
    assert_eq!("yaml".parse::<Asked>(), Ok(Asked::Yaml));
    assert_eq!("json".parse::<Asked>(), Ok(Asked::Format(Format::Json)));
    assert_eq!("text".parse::<Asked>(), Ok(Asked::Format(Format::Text)));
}

#[test]
fn test_asked_refuses_any_other_value_naming_it() {
    let refused = "toml".parse::<Asked>().expect_err("toml is no format");

    assert_eq!(refused.value, "toml");
}

#[test]
fn test_loadout_prints_the_document_verbatim_as_yaml() {
    assert_eq!(printed(Some(Asked::Yaml)), (Ok(()), DOCUMENT.to_string()));
}

#[test]
fn test_loadout_with_no_format_asked_is_yaml() {
    assert_eq!(printed(None), (Ok(()), DOCUMENT.to_string()));
}

#[test]
fn test_loadout_refuses_text_and_json_printing_nothing() {
    for (format, name) in [(Format::Json, "json"), (Format::Text, "text")] {
        assert_eq!(
            printed(Some(Asked::Format(format))),
            (
                Err(LoadoutError::Format {
                    format: name.to_string()
                }),
                String::new()
            ),
            "{name}"
        );
    }
}

#[test]
fn test_loadout_a_write_that_breaks_is_an_output_failure() {
    struct Broken;
    impl std::io::Write for Broken {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            Err(std::io::Error::new(std::io::ErrorKind::BrokenPipe, "gone"))
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    let result = loadout(None, DOCUMENT, &mut Broken);

    assert!(
        matches!(&result, Err(LoadoutError::Output { detail }) if detail.contains("gone")),
        "{result:?}"
    );
}

fn rendered(format: Format, version: &Version) -> String {
    let mut out = Vec::new();
    write_version(&mut out, format, "demo", version).expect("written");
    String::from_utf8(out).expect("utf-8")
}

fn envelope(version: &Version) -> (String, serde_json::Value) {
    let raw = rendered(Format::Json, version);
    let json = serde_json::from_str(&raw).expect("json");
    (raw, json)
}

#[test]
fn test_version_json_is_the_family_envelope_around_the_answer() {
    let (raw, json) = envelope(&Version::new("demo", "1.2.3", 2));

    assert_eq!(
        json,
        serde_json::json!({
            "tidemark": 1,
            "source": "demo",
            "type": companion_contract::VERSION_TYPE,
            "value": {"name": "demo", "version": "1.2.3", "lock_protocol": 2},
            "notes": [],
            "error": null,
        })
    );
    // serde_json's Value sorts keys, so the order is read from the raw text.
    let at = |key: &str| raw.find(&format!("\"{key}\"")).expect(key);
    let mut keys = ["tidemark", "source", "type", "value", "notes", "error"];
    keys.sort_by_key(|k| at(k));
    assert_eq!(
        keys,
        ["tidemark", "source", "type", "value", "notes", "error"]
    );
}

#[test]
fn test_the_answer_is_name_version_lock_protocol_in_order() {
    let (raw, _) = envelope(&Version::new("demo", "1.2.3", 2));

    let at = |key: &str| raw.find(&format!("\"{key}\"")).expect(key);

    assert!(at("name") < at("version") && at("version") < at("lock_protocol"));
}

#[test]
fn test_version_json_leaves_out_a_zero_lock_protocol() {
    let (_, json) = envelope(&Version::new("demo", "1.2.3", 0));

    assert_eq!(
        json["value"],
        serde_json::json!({"name": "demo", "version": "1.2.3"})
    );
}

#[test]
fn test_version_text_is_the_bare_version_line() {
    let v = Version::new("demo", "1.2.3", 2);

    assert_eq!(rendered(Format::Text, &v), "1.2.3\n");
}

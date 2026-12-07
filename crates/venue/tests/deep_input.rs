//! A venue file from outside cannot crash a load through deep nesting (RUSTSEC-2026-0650, DMX-23).
#![cfg(test)]

mod common;

/// The input of RUSTSEC-2026-0650: nested `RawValue` markers whose text holds 120 brackets each,
/// `layers` deep, which skipped the nesting limit of serde_json before 1.0.157.
fn raw_value_payload(layers: usize) -> String {
    let mut nested = "1".to_string();
    for _ in 0..layers {
        let text = format!("{}{nested}{}", "[".repeat(120), "]".repeat(120))
            .replace('\\', "\\u005c")
            .replace('"', "\\u0022");
        nested = format!(r#"{{"$serde_json::private::RawValue":"{text}"}}"#);
    }
    nested
}

#[test]
fn safety_a_deeply_nested_venue_json_is_refused_without_a_crash() {
    let folder = common::scratch("deep").join("venue");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("venue.json"), raw_value_payload(400)).unwrap();
    // A stack overflow aborts the test process; a refusal or a load with problems is fine.
    let result = venue::load(&folder);
    assert!(result.is_err(), "{result:?}");
}

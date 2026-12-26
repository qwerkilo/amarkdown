//! Supplementary source-consistency test: Rust wire literals and the Android Kotlin bridge
//! sources must agree. Listed in `docs/amarkdown-audit.md`; feature behavior stays covered by the
//! headless app seam.

use std::collections::HashMap;

use amarkdown::wire::{self, image, saf, settings, share};

fn kotlin_string_constants(source: &str) -> HashMap<&str, &str> {
    let mut constants = HashMap::new();
    for line in source.lines() {
        let line = line.trim();
        let Some(rest) = line.strip_prefix("const val ") else {
            continue;
        };
        let Some((name, value)) = rest.split_once('=') else {
            continue;
        };
        let value = value.trim();
        let Some(value) = value
            .strip_prefix('"')
            .and_then(|value| value.strip_suffix('"'))
        else {
            continue;
        };
        constants.insert(name.trim(), value);
    }
    constants
}

fn kotlin_cap_constant(source: &str, name: &str) -> usize {
    let needle = format!("const val {name}");
    let line = source
        .lines()
        .map(str::trim)
        .map(|line| line.strip_prefix("private ").unwrap_or(line))
        .find(|line| line.starts_with(&needle))
        .unwrap_or_else(|| panic!("Kotlin cap constant {name} not found"));
    let (_, expression) = line
        .split_once('=')
        .unwrap_or_else(|| panic!("constant {name} has no value: {line:?}"));
    expression
        .split('*')
        .map(|part| {
            part.trim()
                .parse::<usize>()
                .unwrap_or_else(|_| panic!("non-integer factor in {name}: {line:?}"))
        })
        .product()
}

#[test]
fn wire_constants_match_kotlin_sources_and_input_cap() {
    let wire_kt = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/android/src/dev/amarkdown/Wire.kt"
    ))
    .expect("read Wire.kt");
    let constants = kotlin_string_constants(&wire_kt);

    let expected: [(&str, &str); 33] = [
        ("SAF_STATUS_NONE", saf::STATUS_NONE),
        ("SAF_STATUS_READY", saf::STATUS_READY),
        ("SAF_STATUS_REVOKED", saf::STATUS_REVOKED),
        ("PICK_OK", saf::PICK_OK),
        ("PICK_UNAVAILABLE", saf::PICK_UNAVAILABLE),
        ("PICK_FAILED", saf::PICK_FAILED),
        ("PICK_ERROR_NONE", saf::PICK_ERROR_NONE),
        (
            "PICK_ERROR_PERMISSION_DENIED",
            saf::PICK_ERROR_PERMISSION_DENIED,
        ),
        ("PICK_ERROR_FAILED", saf::PICK_ERROR_FAILED),
        ("RESULT_OK", saf::RESULT_OK),
        ("ERROR_NOT_FOUND", saf::ERROR_NOT_FOUND),
        ("ERROR_ALREADY_EXISTS", saf::ERROR_ALREADY_EXISTS),
        ("ERROR_REVOKED", saf::ERROR_REVOKED),
        ("ERROR_INVALID_NAME", saf::ERROR_INVALID_NAME),
        ("ERROR_UNWRITABLE", saf::ERROR_UNWRITABLE),
        ("ERROR_UNREADABLE", saf::ERROR_UNREADABLE),
        ("ERROR_TOO_LARGE", saf::ERROR_TOO_LARGE),
        ("IMAGE_PICK_OK", image::PICK_OK),
        ("IMAGE_PICK_UNAVAILABLE", image::PICK_UNAVAILABLE),
        ("IMAGE_PICK_FAILED", image::PICK_FAILED),
        ("IMAGE_STATUS_NONE", image::STATUS_NONE),
        ("IMAGE_STATUS_PENDING", image::STATUS_PENDING),
        ("IMAGE_STATUS_PICKED", image::STATUS_PICKED),
        ("IMAGE_STATUS_CANCELLED", image::STATUS_CANCELLED),
        ("IMAGE_STATUS_ERROR", image::STATUS_ERROR),
        ("IMAGE_STATUS_READ_ERROR", image::STATUS_READ_ERROR),
        ("IMAGE_STATUS_TOO_LARGE", image::STATUS_TOO_LARGE),
        ("SETTINGS_RESULT_OK", settings::RESULT_OK),
        ("SETTINGS_RESULT_UNAVAILABLE", settings::RESULT_UNAVAILABLE),
        ("SETTINGS_RESULT_FAILED", settings::RESULT_FAILED),
        ("SHARE_RESULT_OK", share::RESULT_OK),
        ("SHARE_RESULT_UNAVAILABLE", share::RESULT_UNAVAILABLE),
        ("SHARE_RESULT_FAILED", share::RESULT_FAILED),
    ];
    assert_eq!(
        constants.len(),
        expected.len(),
        "Wire.kt constants: {constants:?}"
    );
    for (name, value) in expected {
        assert_eq!(
            constants.get(name).copied(),
            Some(value),
            "Wire.kt {name} drifted from Rust wire literal"
        );
    }

    let saf_kt = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/android/src/dev/amarkdown/SafBridge.kt"
    ))
    .expect("read SafBridge.kt");
    let image_kt = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/android/src/dev/amarkdown/ImageBridge.kt"
    ))
    .expect("read ImageBridge.kt");
    assert_eq!(
        kotlin_cap_constant(&saf_kt, "MAX_READ_BYTES"),
        wire::MAX_ANDROID_INPUT_BYTES,
        "SafBridge read cap must match the Rust input cap"
    );
    assert_eq!(
        kotlin_cap_constant(&image_kt, "MAX_PICK_BYTES"),
        wire::MAX_ANDROID_INPUT_BYTES,
        "ImageBridge picker cap must match the Rust input cap"
    );
    assert_eq!(wire::MAX_ANDROID_INPUT_BYTES, 32 * 1024 * 1024);
}

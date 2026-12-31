//! Supplementary source-consistency test: Rust wire literals and the Android Kotlin bridge
//! sources must agree. Listed in `docs/amarkdown-audit.md`; feature behavior stays covered by the
//! headless app seam.

use std::collections::HashMap;

use amarkdown::external::{ExternalOpenState, parse_open_status, parse_write_result};
use amarkdown::wire::{self, external, image, saf, settings, share, theme_file};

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

    let expected: [(&str, &str); 50] = [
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
        ("THEME_FILE_PICK_OK", theme_file::PICK_OK),
        ("THEME_FILE_PICK_UNAVAILABLE", theme_file::PICK_UNAVAILABLE),
        ("THEME_FILE_PICK_FAILED", theme_file::PICK_FAILED),
        ("THEME_FILE_STATUS_NONE", theme_file::STATUS_NONE),
        ("THEME_FILE_STATUS_PENDING", theme_file::STATUS_PENDING),
        ("THEME_FILE_STATUS_PICKED", theme_file::STATUS_PICKED),
        ("THEME_FILE_STATUS_CANCELLED", theme_file::STATUS_CANCELLED),
        (
            "THEME_FILE_STATUS_READ_ERROR",
            theme_file::STATUS_READ_ERROR,
        ),
        ("THEME_FILE_STATUS_TOO_LARGE", theme_file::STATUS_TOO_LARGE),
        ("THEME_FILE_STATUS_SAVED", theme_file::STATUS_SAVED),
        (
            "THEME_FILE_STATUS_WRITE_ERROR",
            theme_file::STATUS_WRITE_ERROR,
        ),
        ("EXTERNAL_OPEN_STATUS_NONE", external::STATUS_NONE),
        ("EXTERNAL_OPEN_STATUS_PENDING", external::STATUS_PENDING),
        ("EXTERNAL_OPEN_STATUS_PICKED", external::STATUS_PICKED),
        (
            "EXTERNAL_OPEN_STATUS_READ_ERROR",
            external::STATUS_READ_ERROR,
        ),
        ("EXTERNAL_OPEN_STATUS_TOO_LARGE", external::STATUS_TOO_LARGE),
        (
            "EXTERNAL_OPEN_STATUS_UNSUPPORTED",
            external::STATUS_UNSUPPORTED,
        ),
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
    let request_pick_tree = kotlin_int_constant(&saf_kt, "REQUEST_PICK_TREE");
    let request_pick_image = kotlin_int_constant(&image_kt, "REQUEST_PICK_IMAGE");
    let request_theme_open = kotlin_int_constant(&saf_kt, "REQUEST_THEME_OPEN");
    let request_theme_save = kotlin_int_constant(&saf_kt, "REQUEST_THEME_SAVE");
    assert_eq!(request_pick_tree, 0x5240);
    assert_eq!(request_pick_image, 0x5241);
    assert_eq!(request_theme_open, wire::theme_file::REQUEST_THEME_OPEN);
    assert_eq!(request_theme_save, wire::theme_file::REQUEST_THEME_SAVE);
    for (name, code) in [
        ("tree", request_pick_tree),
        ("image", request_pick_image),
        ("theme open", request_theme_open),
        ("theme save", request_theme_save),
    ] {
        assert!(
            !(0x5255..=0x5267).contains(&code),
            "{name} request code {code:#06x} must stay outside Rune's 0x5255..=0x5267 range"
        );
    }
    let mut codes = vec![
        request_pick_tree,
        request_pick_image,
        request_theme_open,
        request_theme_save,
    ];
    codes.sort_unstable();
    codes.dedup();
    assert_eq!(codes.len(), 4, "all SAF request codes are distinct");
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
    assert_eq!(
        kotlin_cap_constant(&saf_kt, "MAX_THEME_FILE_BYTES"),
        amarkdown::theme_file::MAX_THEME_FILE_BYTES,
        "SafBridge theme file cap must match the Rust theme file cap"
    );
    assert_eq!(wire::MAX_ANDROID_INPUT_BYTES, 32 * 1024 * 1024);
}

#[test]
fn external_open_statuses_and_write_results_parse_conservatively() {
    for (code, expected) in [
        (external::STATUS_NONE, ExternalOpenState::None),
        (external::STATUS_PENDING, ExternalOpenState::Pending),
        (external::STATUS_PICKED, ExternalOpenState::Picked),
        (external::STATUS_READ_ERROR, ExternalOpenState::ReadError),
        (external::STATUS_TOO_LARGE, ExternalOpenState::TooLarge),
        (external::STATUS_UNSUPPORTED, ExternalOpenState::Unsupported),
        (" unknown ", ExternalOpenState::ReadError),
        ("", ExternalOpenState::ReadError),
    ] {
        assert_eq!(parse_open_status(code), expected, "open status {code:?}");
    }
    assert_eq!(parse_write_result("ok"), Ok(()));
    assert_eq!(parse_write_result(" ok "), Ok(()));
    for (code, expected) in [
        (saf::ERROR_NOT_FOUND, amarkdown::files::FileError::NotFound),
        (
            saf::ERROR_ALREADY_EXISTS,
            amarkdown::files::FileError::AlreadyExists,
        ),
        (
            saf::ERROR_REVOKED,
            amarkdown::files::FileError::PermissionLost,
        ),
        (
            saf::ERROR_INVALID_NAME,
            amarkdown::files::FileError::InvalidName,
        ),
        (
            saf::ERROR_UNWRITABLE,
            amarkdown::files::FileError::Unwritable,
        ),
        (
            saf::ERROR_UNREADABLE,
            amarkdown::files::FileError::Unreadable,
        ),
        (saf::ERROR_TOO_LARGE, amarkdown::files::FileError::TooLarge),
        ("unknown", amarkdown::files::FileError::Unreadable),
        ("", amarkdown::files::FileError::Unreadable),
    ] {
        assert_eq!(
            parse_write_result(code),
            Err(expected),
            "write result {code:?}"
        );
    }
}

#[test]
fn external_bridge_manifest_and_jni_contract_match_rust_expectations() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let manifest = std::fs::read_to_string(root.join("AndroidManifest.xml"))
        .expect("read AndroidManifest.xml");
    assert!(
        manifest.contains("android:launchMode=\"singleTop\""),
        "MainActivity must be singleTop so onNewIntent receives external opens"
    );
    for required in [
        "android:name=\"android.intent.action.VIEW\"",
        "android:name=\"android.intent.action.EDIT\"",
        "android:name=\"android.intent.category.DEFAULT\"",
        "android:name=\"android.intent.category.BROWSABLE\"",
        "android:scheme=\"content\"",
        "android:scheme=\"file\"",
        "android:mimeType=\"text/markdown\"",
        "android:mimeType=\"text/x-markdown\"",
        "android:mimeType=\"text/plain\"",
        "android:pathPattern=\".*\\\\.md\"",
        "android:pathPattern=\".*\\\\.markdown\"",
    ] {
        assert!(
            manifest.contains(required),
            "AndroidManifest.xml must declare {required:?}"
        );
    }

    let external_kt =
        std::fs::read_to_string(root.join("android/src/dev/amarkdown/ExternalFileBridge.kt"))
            .expect("read ExternalFileBridge.kt");
    let android_rs =
        std::fs::read_to_string(root.join("src/android.rs")).expect("read src/android.rs");
    assert!(
        android_rs.contains("c\"dev/amarkdown/ExternalFileBridge\""),
        "Rust JNI must target dev.amarkdown.ExternalFileBridge"
    );
    for method in [
        "takePendingOpenStatus",
        "takePendingOpenName",
        "takePendingOpenBytes",
        "acceptPendingOpen",
        "discardPendingOpen",
        "writeActive",
        "clearActive",
    ] {
        assert!(
            external_kt.contains(&format!("@JvmStatic\n    fun {method}(")),
            "ExternalFileBridge.kt must expose @JvmStatic {method}"
        );
        assert!(
            android_rs.contains(&format!("c\"{method}\"")),
            "src/android.rs JNI must call ExternalFileBridge.{method}"
        );
    }
    for method in ["bind", "unbind", "handleIntent"] {
        assert!(
            external_kt.contains(&format!("fun {method}(")),
            "ExternalFileBridge.kt must define {method}"
        );
    }
    let main_kt = std::fs::read_to_string(root.join("android/src/dev/amarkdown/MainActivity.kt"))
        .expect("read MainActivity.kt");
    for required in [
        "ExternalFileBridge.bind(this)",
        "ExternalFileBridge.unbind(this)",
        "ExternalFileBridge.handleIntent(this, intent)",
        "override fun onNewIntent(intent: Intent)",
        "runeView.postWake()",
    ] {
        assert!(
            main_kt.contains(required),
            "MainActivity.kt must wire external opens: {required}"
        );
    }
    assert_eq!(
        kotlin_cap_constant(&external_kt, "MAX_OPEN_BYTES"),
        wire::MAX_ANDROID_INPUT_BYTES,
        "ExternalFileBridge read cap must match the Rust input cap"
    );
}

#[test]
fn kotlin_saf_bridge_multi_root_methods_and_migration_match_rust_transport() {
    let saf_kt = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/android/src/dev/amarkdown/SafBridge.kt"
    ))
    .expect("read SafBridge.kt");
    let android_rs =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/android.rs"))
            .expect("read android.rs");

    for method in ["rootsJson", "rootsRevision", "selectRoot", "removeRoot"] {
        assert!(
            saf_kt.contains(&format!("fun {method}(")),
            "SafBridge.kt exposes {method}"
        );
        assert!(
            android_rs.contains(&format!("c\"{method}\"")),
            "JNI transport calls SafBridge.{method}"
        );
    }
    for method in ["rootsJson", "rootsRevision", "selectRoot", "removeRoot"] {
        let index = saf_kt
            .find(&format!("fun {method}("))
            .unwrap_or_else(|| panic!("missing {method}"));
        let prefix = &saf_kt[..index];
        let last_jvm = prefix.rfind("@JvmStatic").unwrap_or(0);
        assert!(
            prefix[last_jvm..].trim_start().starts_with("@JvmStatic"),
            "SafBridge.{method} is a @JvmStatic JNI method"
        );
    }
    for key in [
        "tree_uri",
        "roots_json",
        "active_root_uri",
        "roots_revision",
    ] {
        assert!(
            saf_kt.contains(&format!("\"{key}\"")),
            "SafBridge.kt persists/migrates SharedPreferences key {key}"
        );
    }
    assert!(
        saf_kt.contains("releasePersistableUriPermission"),
        "removeRoot releases persisted URI permission best-effort"
    );
    let remove_start = saf_kt
        .find("fun removeRoot(uri: String): String {")
        .expect("removeRoot method");
    let remove_rest = &saf_kt[remove_start..];
    let remove_end = remove_rest
        .find("\n    @JvmStatic")
        .unwrap_or(remove_rest.len());
    let remove_body = &remove_rest[..remove_end];
    assert!(
        !remove_body.contains("deleteDocument") && !remove_body.contains("delete("),
        "removeRoot must not delete files"
    );
    for field in ["\"ok\"", "\"active\"", "\"roots\"", "\"uri\"", "\"name\""] {
        assert!(
            saf_kt.contains(field),
            "SafBridge.kt roots JSON uses field {field}"
        );
    }
    assert!(
        saf_kt.contains("\"ok\", false") || saf_kt.contains("\"ok\", true"),
        "SafBridge.kt builds JSON envelopes with ok status"
    );
}

fn kotlin_int_constant(source: &str, name: &str) -> u32 {
    let needle = format!("const val {name}");
    let line = source
        .lines()
        .map(str::trim)
        .find(|line| line.starts_with(&needle))
        .unwrap_or_else(|| panic!("Kotlin int constant {name} not found"));
    let (_, expression) = line
        .split_once('=')
        .unwrap_or_else(|| panic!("constant {name} has no value: {line:?}"));
    let raw = expression.trim();
    let hex = raw
        .strip_prefix("0x")
        .or_else(|| raw.strip_prefix("0X"))
        .unwrap_or_else(|| panic!("{name} is expected as a hex literal: {raw:?}"));
    u32::from_str_radix(hex, 16)
        .unwrap_or_else(|_| panic!("invalid hex literal for {name}: {raw:?}"))
}

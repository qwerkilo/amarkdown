//! Ticket 11 offline / no-telemetry audit: the app has no network permission, no HTTP client
//! dependency (direct or locked), no network or analytics calls in Rust/Kotlin sources, and the
//! image renderer only ever decodes embedded `data:` URLs. Markdown links stay inert inside the
//! app (Rune's built-in link menu may hand a URL to the OS browser only on an explicit user
//! action; the app itself never fetches it).

mod common;

use common::files_with_ext;

use std::path::PathBuf;

fn manifest_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

const NETWORK_OR_TELEMETRY_DENY: &[&str] = &[
    "reqwest",
    "hyper",
    "ureq",
    "curl",
    "surf",
    "isahc",
    "attohttpc",
    "h2",
    "tonic",
    "tungstenite",
    "tokio-tungstenite",
    "tokio",
    "async-std",
    "smol",
    "mio",
    "socket2",
    "openssl",
    "openssl-sys",
    "native-tls",
    "rustls",
    "rune-http",
    "sentry",
    "firebase",
    "opentelemetry",
    "prometheus",
    "analytics",
    "segment",
];

#[test]
fn android_manifest_declares_no_network_permission_or_telemetry_services() {
    let manifest = std::fs::read_to_string(manifest_dir().join("AndroidManifest.xml"))
        .expect("read AndroidManifest.xml");
    let lower = manifest.to_ascii_lowercase();
    for forbidden in [
        "android.permission.internet",
        "android.permission.access_network_state",
        "<uses-permission",
        "<service",
        "firebase",
        "analytics",
        "telemetry",
        "sentry",
        "crashlytics",
        "amplitude",
        "mixpanel",
        "appsflyer",
        "com.adjust.sdk",
    ] {
        assert!(
            !lower.contains(forbidden),
            "AndroidManifest.xml must not declare {forbidden:?}"
        );
    }
    assert!(
        lower.contains("android:name=\"dev.amarkdown.mainactivity\""),
        "manifest still declares the single launcher activity"
    );
}

#[test]
fn cargo_dependencies_are_the_offline_rune_stack_with_no_network_client() {
    let cargo =
        std::fs::read_to_string(manifest_dir().join("Cargo.toml")).expect("read Cargo.toml");
    let mut in_dependencies = false;
    let mut direct = Vec::new();
    for line in cargo.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            in_dependencies = trimmed == "[dependencies]";
            continue;
        }
        if !in_dependencies || trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let name = trimmed
            .split_once('=')
            .unwrap_or_else(|| panic!("malformed dependency line: {trimmed:?}"))
            .0
            .trim()
            .to_owned();
        direct.push(name);
    }
    direct.sort();
    assert_eq!(
        direct,
        [
            "libc",
            "rune",
            "rune-core",
            "rune-highlights",
            "rune-json",
            "rune-kit"
        ],
        "direct dependencies stay limited to the offline Rune stack"
    );
    for dep in &direct {
        assert!(
            !NETWORK_OR_TELEMETRY_DENY.contains(&dep.as_str()),
            "direct dependency {dep:?} is a network/telemetry crate"
        );
    }

    let lock = std::fs::read_to_string(manifest_dir().join("Cargo.lock")).expect("read Cargo.lock");
    let mut locked: Vec<&str> = lock
        .lines()
        .filter_map(|line| {
            line.strip_prefix("name = \"")
                .and_then(|rest| rest.strip_suffix('"'))
        })
        .collect();
    locked.sort_unstable();
    assert!(!locked.is_empty(), "Cargo.lock lists resolved packages");
    for name in &locked {
        assert!(
            !NETWORK_OR_TELEMETRY_DENY.contains(name),
            "locked dependency {name:?} is a network/telemetry crate"
        );
    }
}

#[test]
fn rust_and_kotlin_sources_contain_no_network_or_telemetry_calls() {
    let root = manifest_dir();
    let mut files = files_with_ext(&root.join("src"), "rs");
    files.extend(files_with_ext(&root.join("android"), "kt"));
    assert!(files.len() > 10, "scanned {} source files", files.len());
    let forbidden = [
        "std::net",
        "TcpStream",
        "TcpListener",
        "UdpSocket",
        "reqwest",
        "ureq",
        "hyper::",
        "HttpURLConnection",
        "java.net",
        "okhttp",
        "retrofit",
        "native_tls",
        "rustls",
        "http://",
        "https://",
        "analytics",
        "telemetry",
        "sentry",
        "firebase",
        "opentelemetry",
        "mixpanel",
        "amplitude",
    ];
    let mut violations = Vec::new();
    for path in files {
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|err| panic!("read {}: {err}", path.display()));
        let rel = path.strip_prefix(&root).unwrap_or(&path);
        for (index, line) in text.lines().enumerate() {
            for token in forbidden {
                if line.contains(token) {
                    violations.push(format!(
                        "{}:{}: forbidden {token:?}: {}",
                        rel.display(),
                        index + 1,
                        line.trim()
                    ));
                }
            }
        }
    }
    assert!(
        violations.is_empty(),
        "no network/telemetry APIs or URLs in app sources:\n{}",
        violations.join("\n")
    );
}

#[test]
fn quality_gates_stay_secret_scan_free_and_wired_to_quality_scripts() {
    let root = manifest_dir();
    let scripts = files_with_ext(&root.join("scripts"), "sh");
    let workflows = files_with_ext(&root.join(".github").join("workflows"), "yml");
    assert!(!scripts.is_empty());
    assert!(
        workflows.len() >= 2,
        "expected CI and mutation workflows, found {workflows:?}"
    );
    // Settled decision: no secret-scanning service or tool is added to scripts/workflows.
    let mut all = scripts;
    all.extend(workflows);
    for path in &all {
        let text = std::fs::read_to_string(path).expect("read quality script/workflow");
        let lower = text.to_ascii_lowercase();
        for forbidden in ["gitleaks", "trufflehog", "detect-secrets", "git-secrets"] {
            assert!(
                !lower.contains(forbidden),
                "{} must not add secret scanning ({forbidden})",
                path.display()
            );
        }
    }
    let ci = std::fs::read_to_string(root.join(".github/workflows/ci.yml")).expect("read ci.yml");
    assert!(ci.contains("scripts/coverage.sh"));
    assert!(ci.contains("scripts/crap-gate.sh"));
    let mutation = std::fs::read_to_string(root.join(".github/workflows/mutation.yml"))
        .expect("read mutation.yml");
    assert!(mutation.contains("scripts/mutants.sh"));
}

#[test]
fn markdown_links_have_no_app_fetch_handler_and_images_only_decode_data_urls() {
    // The preview passes only the local `ImageStore` hook into Rune's Markdown component; it
    // never installs an `on_link` / `on_image` handler that would fetch a URL itself.
    let view = std::fs::read_to_string(manifest_dir().join("src/view.rs")).expect("read view.rs");
    assert!(
        view.contains(".images(move |src: &str| images.get(src))"),
        "preview images resolve through the local embedded-image store"
    );
    for path in files_with_ext(&manifest_dir().join("src"), "rs") {
        let text = std::fs::read_to_string(&path).expect("read source");
        let rel = path.strip_prefix(manifest_dir()).unwrap_or(&path);
        for token in [".on_link(", ".on_image(", "on_link_tx("] {
            assert!(
                !text.contains(token),
                "{} must not install a network/link opener {token:?}",
                rel.display()
            );
        }
    }

    // The image store only accepts embedded base64 image data URLs; every external scheme or
    // non-image media type is rejected (and renders the missing-image fallback).
    use amarkdown::images::{decode_base64_data_url, encode_base64};
    for rejected in [
        "https://example.invalid/a.png",
        "http://example.invalid/a.png",
        "file:///etc/passwd",
        "content://media/external/images/1",
        "assets/photo.png",
        "data:text/plain;base64,aGVsbG8=",
        "data:image/png,not-base64",
        "data:image/png;base64,%%%",
    ] {
        assert!(
            decode_base64_data_url(rejected).is_none(),
            "reject non-embedded image source {rejected:?}"
        );
    }
    let embedded = format!(
        "data:image/png;base64,{}",
        encode_base64(b"embedded-image-bytes")
    );
    assert_eq!(
        decode_base64_data_url(&embedded).as_deref(),
        Some(b"embedded-image-bytes".as_slice())
    );
    // Whitespace in the payload (from pasted/wrapped base64) stays accepted.
    let wrapped = "data:image/jpeg;base64, YWJj\nZA==";
    assert_eq!(
        decode_base64_data_url(wrapped).as_deref(),
        Some(b"abcd".as_slice())
    );
}

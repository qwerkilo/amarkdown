//! Ticket 10 acceptance tests: AMarkdown follows the system light/dark appearance through the
//! real Rune app seam (element tree, runtime appearance switches and rendered PNG snapshots).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

use amarkdown::files::{Entry, FileError, FileProvider, LocalDir};
use amarkdown::root::{FolderState, NotesRoot, RootBackend};
use amarkdown::{State, app_with_state, theme};
use rune::{ElementInfo, Env, Runtime};
use rune_json::Value as Json;
use rune_kit::syntax::{Syntax, SyntaxTheme};

const WINDOW: (f32, f32) = (390.0, 844.0);

fn pump(rt: &mut Runtime<State>) {
    rt.frame(0.0);
    for _ in 0..40 {
        rt.frame(1.0 / 60.0);
    }
}

fn launch_theme(root: &Path, dark: bool) -> Runtime<State> {
    launch_state(State::new(root), dark)
}

fn launch_state(state: State, dark: bool) -> Runtime<State> {
    let mut rt = app_with_state(state).headless_runtime(WINDOW, Env::new(dark, 2.0));
    pump(&mut rt);
    rt
}

/// Minimal RootBackend wrapper that reports a scripted folder-authorization state while
/// delegating file reads to a local directory.
struct GateBackend {
    dir: LocalDir,
    state: FolderState,
}

impl FileProvider for GateBackend {
    fn list_dir(&self, dir: &str) -> Result<Vec<Entry>, FileError> {
        self.dir.list_dir(dir)
    }
    fn read(&self, name: &str) -> Result<Vec<u8>, FileError> {
        self.dir.read(name)
    }
    fn write(&self, name: &str, bytes: &[u8]) -> Result<(), FileError> {
        self.dir.write(name, bytes)
    }
}

impl RootBackend for GateBackend {
    fn root_state(&self) -> FolderState {
        self.state
    }
    fn local_path(&self) -> Option<&Path> {
        Some(self.dir.root())
    }
}

fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

struct TempRoot {
    path: PathBuf,
}

impl TempRoot {
    fn new(tag: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "amarkdown-theme-{tag}-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("create temp notes root");
        Self { path }
    }

    fn copy_fixture(&self, name: &str) {
        std::fs::copy(fixtures_dir().join(name), self.path.join(name))
            .expect("copy fixture into temp root");
    }

    fn write(&self, name: &str, content: &str) {
        std::fs::write(self.path.join(name), content).expect("write temp fixture");
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

fn color(hex_color: &str) -> rune::Color {
    rune::color::hex(hex_color).expect("valid test hex colour")
}

fn by_key<'a>(elements: &'a [ElementInfo], key: &str) -> &'a ElementInfo {
    elements
        .iter()
        .find(|element| element.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("no element with key {key:?}"))
}

fn text_exact<'a>(elements: &'a [ElementInfo], exact: &str) -> &'a ElementInfo {
    elements
        .iter()
        .find(|element| element.text.as_deref() == Some(exact))
        .unwrap_or_else(|| panic!("no text element equal to {exact:?}"))
}

fn text_containing<'a>(elements: &'a [ElementInfo], needle: &str) -> &'a ElementInfo {
    elements
        .iter()
        .find(|element| {
            element
                .text
                .as_deref()
                .is_some_and(|text| text.contains(needle))
        })
        .unwrap_or_else(|| panic!("no text element containing {needle:?}"))
}

#[test]
fn dark_library_uses_dark_study_palette() {
    let rt = launch_theme(&fixtures_dir(), true);
    let elements = rt.elements();

    // Canvas, title ink, path pill and folder cards all come from the dark Study palette.
    assert_eq!(
        by_key(&elements, "app").fill,
        color("#0c120f"),
        "dark canvas"
    );
    assert_eq!(
        text_exact(&elements, "我的笔记").text_color,
        Some(color("#e9f1eb")),
        "title ink"
    );
    assert_eq!(
        by_key(&elements, "library-path-pill").fill,
        color("#173329"),
        "accent surface"
    );
    assert_eq!(
        text_exact(&elements, "设备 · 我的笔记").text_color,
        Some(color("#45c092")),
        "accent text on pill"
    );

    let card = rt.find_by_role("button", "preview.md").expect("file card");
    assert_eq!(card.fill, color("#111914"), "dark paper card");
    assert_eq!(
        card.border_color,
        Some(color("#22312a")),
        "dark hairline border"
    );

    let more = by_key(&elements, "library-more");
    assert_eq!(more.fill, color("#111914"), "round button paper");
    assert_eq!(
        more.border_color,
        Some(color("#22312a")),
        "round button border"
    );
    let more_icon = elements
        .iter()
        .find(|element| {
            element.role == "icon" && element.path.starts_with(&format!("{}/", more.path))
        })
        .expect("more icon");
    assert_eq!(more_icon.text_color, Some(color("#e9f1eb")), "icon ink");

    let count = elements
        .iter()
        .find(|element| {
            element
                .text
                .as_deref()
                .is_some_and(|text| text.ends_with("个文件"))
        })
        .expect("folder file count");
    assert_eq!(count.text_color, Some(color("#93a49b")), "muted secondary");
}

#[test]
fn dark_preview_uses_dark_study_palette() {
    let mut rt = launch_theme(&fixtures_dir(), true);
    rt.click_by_role("button", "preview.md");
    pump(&mut rt);
    let elements = rt.elements();

    // Dark canvas, dark paper card and hairline border.
    assert_eq!(by_key(&elements, "app").fill, color("#0c120f"));
    let card = by_key(&elements, "preview-card");
    assert_eq!(card.fill, color("#111914"), "dark paper card");
    assert_eq!(
        card.border_color,
        Some(color("#22312a")),
        "dark hairline border"
    );
    for key in ["nav-back", "nav-more"] {
        let button = by_key(&elements, key);
        assert_eq!(button.fill, color("#111914"));
        assert_eq!(button.border_color, Some(color("#22312a")));
    }

    // Body ink, muted blockquote, accent quote rule.
    assert_eq!(
        text_exact(&elements, "山间小记").text_color,
        Some(color("#e9f1eb"))
    );
    let paragraph = text_containing(&elements, "清晨的雾还没散");
    assert_eq!(paragraph.text_color, Some(color("#e9f1eb")));
    assert_eq!(
        text_exact(&elements, "山路不赶人，慢慢走就好。").text_color,
        Some(color("#93a49b"))
    );
    assert!(
        elements
            .iter()
            .any(|element| element.fill == color("#45c092") && element.rect[2] >= 2.0),
        "dark accent quote rule / accent fills"
    );

    // Built-in code and diff panels follow the dark code tokens.
    let rust = elements
        .iter()
        .find(|element| {
            element
                .text
                .as_deref()
                .is_some_and(|text| text.starts_with("fn main() {"))
        })
        .expect("rust code text");
    assert_eq!(rust.text_color, Some(color("#dfece3")));
    let panels: Vec<&ElementInfo> = elements
        .iter()
        .filter(|element| element.role == "code" && element.fill == color("#0a100d"))
        .collect();
    assert_eq!(
        panels.len(),
        2,
        "rust and diff code panels use dark #0a100d"
    );
    for line in ["- tent: 1.2 kg", "+ tent: 0.9 kg", "+ stakes: 4"] {
        assert_eq!(
            text_exact(&elements, line).text_color,
            Some(color("#dfece3"))
        );
    }
    assert!(
        elements
            .iter()
            .any(|element| element.fill == color("#33201d")),
        "dark removed diff row tint"
    );
    assert!(
        elements
            .iter()
            .any(|element| element.fill == color("#17362b")),
        "dark added / highlight row tint"
    );

    // Missing / corrupt images keep readable dark ink on the dark paper.
    for alt in ["丢失的风景", "损坏的图片"] {
        assert_eq!(
            text_exact(&elements, alt).text_color,
            Some(color("#e9f1eb"))
        );
    }

    // Table cells use dark ink; table frame uses the dark hairline border.
    let table = elements
        .iter()
        .find(|element| element.role == "table")
        .expect("table");
    assert!(
        table.fill == color("#111914") || table.fill == color("#00000000"),
        "table sits on paper without a light-only fill: {:?}",
        table.fill
    );
    for cell in ["日期", "第一天", "120 元"] {
        assert_eq!(
            text_exact(&elements, cell).text_color,
            Some(color("#e9f1eb"))
        );
    }
    assert_eq!(
        by_key(&elements, "save-status-text").text_color,
        Some(color("#93a49b")),
        "dark autosave status text"
    );
}

#[test]
fn dark_folder_gate_and_library_extra_states_follow_dark_palette() {
    // First-run onboarding and revoked-folder prompt.
    for (folder_state, key, title) in [
        (
            FolderState::Unselected,
            "folder-onboarding",
            amarkdown::strings::ONBOARD_TITLE,
        ),
        (
            FolderState::Revoked,
            "folder-revoked",
            amarkdown::strings::REVOKED_TITLE,
        ),
    ] {
        let backend = GateBackend {
            dir: LocalDir::new(fixtures_dir()),
            state: folder_state,
        };
        let state = State::with_root(NotesRoot::new(backend));
        let rt = launch_state(state, true);
        let elements = rt.elements();
        assert_eq!(by_key(&elements, "app").fill, color("#0c120f"));
        assert!(
            elements
                .iter()
                .any(|element| element.key.as_deref() == Some(key))
        );
        assert_eq!(
            text_exact(&elements, title).text_color,
            Some(color("#e9f1eb"))
        );
        let pick = by_key(&elements, "pick-folder");
        assert_eq!(pick.fill, color("#45c092"), "accent action fill");
        let pick_text = elements
            .iter()
            .find(|element| {
                element.text.as_deref()
                    == Some(if folder_state == FolderState::Unselected {
                        amarkdown::strings::PICK_FOLDER
                    } else {
                        amarkdown::strings::RESELECT_FOLDER
                    })
            })
            .expect("action button text");
        assert_eq!(pick_text.text_color, Some(color("#06150f")));
        assert!(
            elements
                .iter()
                .any(|element| element.fill == color("#173329")),
            "dark accent surface icon square"
        );
    }

    // Empty library.
    let empty = TempRoot::new("empty");
    let rt = launch_theme(empty.path(), true);
    let elements = rt.elements();
    assert!(
        elements
            .iter()
            .any(|element| element.key.as_deref() == Some("library-empty"))
    );
    assert_eq!(by_key(&elements, "app").fill, color("#0c120f"));
    assert_eq!(
        text_exact(&elements, amarkdown::strings::LIB_EMPTY_TITLE).text_color,
        Some(color("#e9f1eb"))
    );
    assert_eq!(
        text_exact(&elements, amarkdown::strings::LIB_EMPTY_BODY).text_color,
        Some(color("#93a49b"))
    );

    // Root listing error state.
    let missing = std::env::temp_dir().join(format!(
        "amarkdown-theme-missing-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = std::fs::remove_dir_all(&missing);
    let rt = launch_theme(&missing, true);
    let elements = rt.elements();
    assert!(
        elements
            .iter()
            .any(|element| element.key.as_deref() == Some("library-error-state"))
    );
    assert_eq!(by_key(&elements, "app").fill, color("#0c120f"));
    assert_eq!(
        text_exact(&elements, amarkdown::strings::LIB_ERROR_TITLE).text_color,
        Some(color("#e9f1eb"))
    );
    let retry = by_key(&elements, "library-retry");
    assert_eq!(retry.fill, color("#45c092"));
    let retry_text = elements
        .iter()
        .find(|element| {
            element.text.as_deref() == Some(amarkdown::strings::RETRY)
                && element.path.starts_with(&format!("{}/", retry.path))
        })
        .expect("retry text");
    assert_eq!(retry_text.text_color, Some(color("#06150f")));

    // Current-file marker + open-error banner on the dark library.
    let mut rt = launch_theme(&fixtures_dir(), true);
    rt.click_by_role("button", "preview.md");
    pump(&mut rt);
    rt.click("nav-back");
    pump(&mut rt);
    let elements = rt.elements();
    let card = rt
        .find_by_role("button", "preview.md")
        .expect("current card");
    assert_eq!(
        card.border_color,
        Some(color("#45c092")),
        "current card accent border"
    );
    let check = elements
        .iter()
        .find(|element| {
            element.role == "image"
                && element.label.as_deref() == Some(amarkdown::strings::CURRENT_FILE)
        })
        .expect("current file check dot");
    assert_eq!(check.fill, color("#45c092"));
    let check_icon = elements
        .iter()
        .find(|element| {
            element.role == "icon" && element.path.starts_with(&format!("{}/", check.path))
        })
        .expect("check icon");
    assert_eq!(check_icon.text_color, Some(color("#06150f")));

    rt.update(|s, _| {
        s.open_error = Some(amarkdown::app::OpenError {
            name: "missing.md".into(),
            error: FileError::NotFound,
        });
    });
    pump(&mut rt);
    let elements = rt.elements();
    let banner = by_key(&elements, "library-error");
    assert_eq!(banner.fill, color("#111914"));
    assert_eq!(banner.border_color, Some(color("#45c092")));
    let dismiss = by_key(&elements, "library-error-dismiss");
    assert_eq!(dismiss.fill, color("#173329"));
    let dismiss_text = elements
        .iter()
        .find(|element| {
            element.text.as_deref() == Some(amarkdown::strings::DISMISS)
                && element.path.starts_with(&format!("{}/", dismiss.path))
        })
        .expect("dismiss text");
    assert_eq!(dismiss_text.text_color, Some(color("#45c092")));
}

#[test]
fn dark_tabs_fold_and_enhanced_code_blocks_follow_dark_palette() {
    // Content tabs: accent selected pill, accent-surface idle pills, dark paper panel.
    let mut rt = launch_theme(&fixtures_dir(), true);
    rt.click_by_role("button", "tabs.md");
    pump(&mut rt);
    let elements = rt.elements();
    assert_eq!(by_key(&elements, "tabs-tab-0-0").fill, color("#45c092"));
    assert_eq!(
        text_exact(&elements, "装备").text_color,
        Some(color("#06150f"))
    );
    assert_eq!(by_key(&elements, "tabs-tab-0-1").fill, color("#173329"));
    assert_eq!(
        text_exact(&elements, "食物").text_color,
        Some(color("#45c092"))
    );
    let panel = by_key(&elements, "tabs-panel-0");
    assert_eq!(panel.fill, color("#111914"));
    assert_eq!(panel.border_color, Some(color("#22312a")));
    assert_eq!(
        text_exact(&elements, "帐篷 ×1").text_color,
        Some(color("#e9f1eb"))
    );

    // Fold block: dark paper card, accent-surface icon square, ink summary and expanded body.
    rt.click("nav-back");
    pump(&mut rt);
    rt.click_by_role("button", "fold.md");
    pump(&mut rt);
    let elements = rt.elements();
    let fold = by_key(&elements, "fold-block-0");
    assert_eq!(fold.fill, color("#111914"));
    assert_eq!(fold.border_color, Some(color("#22312a")));
    let icon = by_key(&elements, "fold-icon-0");
    assert_eq!(icon.fill, color("#173329"));
    let summary = by_key(&elements, "fold-summary-0");
    assert_eq!(summary.text_color, Some(color("#e9f1eb")));
    rt.click("fold-toggle-0");
    pump(&mut rt);
    let elements = rt.elements();
    assert!(elements.iter().any(|element| {
        element
            .key
            .as_deref()
            .is_some_and(|key| key.starts_with("fold-body-"))
    }));
    let body_text = elements
        .iter()
        .find(|element| {
            element
                .text
                .as_deref()
                .is_some_and(|text| text.contains("营地规则"))
        })
        .expect("expanded fold body");
    assert_eq!(body_text.text_color, Some(color("#e9f1eb")));

    // Enhanced code block: dark code card, code ink header, muted tag, dark highlight row.
    rt.click("nav-back");
    pump(&mut rt);
    rt.click_by_role("button", "code-block-titled.md");
    pump(&mut rt);
    let elements = rt.elements();
    let card = by_key(&elements, "code-block-0");
    assert_eq!(card.fill, color("#0a100d"));
    assert_eq!(card.border_color, Some(color("#17362b")));
    assert_eq!(
        by_key(&elements, "code-title-0").text_color,
        Some(color("#dfece3"))
    );
    let tag = by_key(&elements, "code-lang-0");
    assert_eq!(tag.border_color, Some(color("#17362b")));
    assert_eq!(
        text_exact(&elements, "rust").text_color,
        Some(color("#7e9588"))
    );
    assert_eq!(
        by_key(&elements, "code-line-0-2").fill,
        color("#17362b"),
        "highlighted line row in dark theme"
    );
    assert_eq!(
        by_key(&elements, "code-text-0-2").text_color,
        Some(color("#dfece3"))
    );
}

#[test]
fn image_error_banner_uses_alert_accent_border_and_theme_surfaces() {
    for dark in [false, true] {
        let root = TempRoot::new(if dark {
            "img-error-dark"
        } else {
            "img-error-light"
        });
        root.copy_fixture("preview.md");
        let mut rt = launch_theme(root.path(), dark);
        rt.click_by_role("button", "preview.md");
        pump(&mut rt);
        rt.click("edit-fab");
        pump(&mut rt);
        rt.update(|s, _| s.image_error = Some(amarkdown::strings::IMAGE_ERROR_INVALID));
        pump(&mut rt);
        let elements = rt.elements();
        let p = theme::StudyPalette::for_theme(dark);
        let banner = by_key(&elements, "image-error");
        assert_eq!(banner.fill, p.accent_surface, "banner surface");
        assert_eq!(banner.border_color, Some(p.accent), "banner alert border");
        let message = by_key(&elements, "image-error-text");
        assert_eq!(message.text_color, Some(p.ink), "banner ink");
        assert_eq!(
            message.text.as_deref(),
            Some(amarkdown::strings::IMAGE_ERROR_INVALID)
        );
    }
}

// ---------------------------------------------------------------------------------------------
// Headless CLI snapshots, persisted light/dark regression baselines and rendered PNG audit.
//
// Baselines live in tests/snapshots/theme/. Regenerate them after an intentional visual change:
//   AMARKDOWN_REGEN_SNAPSHOTS=1 cargo test --offline --test headless_theme theme_snapshot_baselines
// (use the same toolchain and Linux font environment as CI; the rendered PNG is deterministic).
// ---------------------------------------------------------------------------------------------

const BLOCKS_DOC: &str = r#"# 书房区块

行内 `code`、[链接](https://example.com) 与**粗体**。

```tabs
## 装备
- 帐篷
- 头灯

## 食物
- 面包
```

```fold
营地夜里只有 8℃，多带一件抓绒；营地 17:30 后停止入场。
- 头灯备用电池
```

```rust title="safety.rs" {2}
fn check(seatbelt: bool) {
    let ready = seatbelt && true;
    println!("{}", ready);
}
```

> 夜里好读。
"#;

fn j_str<'a>(element: &'a Json, field: &str) -> Option<&'a str> {
    element.get(field).and_then(Json::as_str)
}

fn j_f64(element: &Json, field: &str) -> Option<f64> {
    element.get(field).and_then(Json::as_f64)
}

fn j_rect(element: &Json) -> [f64; 4] {
    let rect = element
        .get("rect")
        .and_then(Json::as_array)
        .expect("tree element rect");
    let mut out = [0.0; 4];
    for (slot, value) in out.iter_mut().zip(rect) {
        *slot = match value {
            Json::Int(n) => *n as f64,
            Json::Uint(n) => *n as f64,
            Json::Float(n) => *n,
            _ => panic!("rect component is numeric"),
        };
    }
    out
}

fn tree_elements(tree: &Json) -> &[Json] {
    tree.get("elements")
        .and_then(Json::as_array)
        .expect("tree elements array")
}

fn j_by_key<'a>(elements: &'a [Json], key: &str) -> &'a Json {
    elements
        .iter()
        .find(|element| j_str(element, "key") == Some(key))
        .unwrap_or_else(|| panic!("no tree element with key {key:?}"))
}

fn j_by_key_prefix<'a>(elements: &'a [Json], prefix: &str) -> &'a Json {
    elements
        .iter()
        .find(|element| j_str(element, "key").is_some_and(|key| key.starts_with(prefix)))
        .unwrap_or_else(|| panic!("no tree element with key prefix {prefix:?}"))
}

fn j_text<'a>(elements: &'a [Json], exact: &str) -> &'a Json {
    elements
        .iter()
        .find(|element| j_str(element, "text") == Some(exact))
        .unwrap_or_else(|| panic!("no tree text element equal to {exact:?}"))
}

fn j_rect_contains(outer: [f64; 4], inner: [f64; 4]) -> bool {
    let eps = 1.0;
    inner[0] >= outer[0] - eps
        && inner[1] >= outer[1] - eps
        && inner[0] + inner[2] <= outer[0] + outer[2] + eps
        && inner[1] + inner[3] <= outer[1] + outer[3] + eps
}

struct CliRun {
    dir: PathBuf,
    png: PathBuf,
    tree: Json,
}

impl Drop for CliRun {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn run_cli(tag: &str, args: &[&str], envs: &[(&str, &str)], script: Option<&str>) -> CliRun {
    let dir = std::env::temp_dir().join(format!(
        "amarkdown-theme-cli-{tag}-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp dir for theme snapshot");
    let png = dir.join("snap.png");
    let tree_path = dir.join("tree.json");

    let mut command = Command::new(env!("CARGO_BIN_EXE_amarkdown"));
    command
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("AMARKDOWN_ROOT")
        .env_remove("AMARKDOWN_OPEN");
    command
        .arg("--snap")
        .arg(&png)
        .arg("--tree")
        .arg(&tree_path);
    if let Some(script) = script {
        let script_path = dir.join("script.json");
        std::fs::write(&script_path, script).expect("write snapshot script");
        command.arg("--script").arg(&script_path);
    }
    command.args(args);
    for (key, value) in envs {
        command.env(key, value);
    }
    let output = command.output().expect("spawn amarkdown headless binary");
    assert!(
        output.status.success(),
        "amarkdown {args:?} failed with {:?}\nstdout:\n{}\nstderr:\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let tree_text = std::fs::read_to_string(&tree_path).expect("--tree writes tree.json");
    let tree = rune_json::parse_owned(&tree_text).expect("tree.json is valid JSON");
    CliRun { dir, png, tree }
}

fn png_rgba(path: &Path) -> (u32, u32, Vec<u8>) {
    let bytes = std::fs::read(path).expect("PNG file readable");
    assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n", "PNG signature");
    let cache = rune::ImageCache::new(Arc::new(|| {}));
    let image = cache.load(bytes);
    let [width, height] = match image.wait() {
        Ok(size) => size,
        Err(_) => panic!("Rune's image decoder rejected snapshot PNG"),
    };
    let (decoded_w, decoded_h, rgba) = image
        .pixels()
        .to_rgba()
        .expect("decoded PNG pixels readable as RGBA");
    assert_eq!((decoded_w, decoded_h), (width, height));
    assert_eq!(rgba.len(), (width as usize) * (height as usize) * 4);
    (width, height, rgba)
}

fn parse_hex_rgb(hex_color: &str) -> Option<[u8; 3]> {
    let h = hex_color.strip_prefix('#')?;
    if h.len() < 6 {
        return None;
    }
    Some([
        u8::from_str_radix(&h[0..2], 16).ok()?,
        u8::from_str_radix(&h[2..4], 16).ok()?,
        u8::from_str_radix(&h[4..6], 16).ok()?,
    ])
}

fn srgb_luminance([r, g, b]: [u8; 3]) -> f64 {
    let lin = |c: u8| {
        let c = c as f64 / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b)
}

fn contrast_rgb(a: [u8; 3], b: [u8; 3]) -> f64 {
    let (la, lb) = (srgb_luminance(a), srgb_luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

fn palette_hexes(p: &theme::StudyPalette) -> Vec<String> {
    [
        p.canvas,
        p.paper,
        p.ink,
        p.muted,
        p.border,
        p.accent,
        p.accent_surface,
        p.on_accent,
        p.code_bg,
        p.code_ink,
        p.code_muted,
        p.code_highlight,
        p.diff_removed,
    ]
    .into_iter()
    .map(|c| c.hex())
    .collect()
}

fn assert_palette_only(elements: &[Json], p: &theme::StudyPalette, label: &str) {
    let allowed = palette_hexes(p);
    for element in elements {
        for field in ["fill", "color", "borderColor"] {
            let Some(value) = j_str(element, field) else {
                continue;
            };
            if value == "#00000000" {
                continue;
            }
            assert!(
                allowed.iter().any(|token| token == value),
                "{label}: {field} {value} on {:?} (key {:?}) is not a Study theme token",
                j_str(element, "path"),
                j_str(element, "key")
            );
        }
    }
}

/// Audits a rendered snapshot PNG together with its element tree: every visible text element's
/// declared ink must contrast with the dominant background pixels inside its rendered rect, the
/// glyph pixels themselves must reach 3:1, and every border must contrast >= 1.2:1 with the
/// surface it outlines.
fn audit_rendered_png_and_tree(
    png_path: &Path,
    tree: &Json,
    p: &theme::StudyPalette,
    label: &str,
) -> (usize, usize) {
    let (width, height, rgba) = png_rgba(png_path);
    let elements = tree_elements(tree);
    let mut fill_by_path: HashMap<String, String> = HashMap::new();
    for element in elements {
        if let (Some(path), Some(fill)) = (j_str(element, "path"), j_str(element, "fill")) {
            if fill != "#00000000" && fill.ends_with("ff") {
                fill_by_path.insert(path.to_owned(), fill.to_owned());
            }
        }
    }
    let canvas_hex = p.canvas.hex();
    let muted_hex = p.muted.hex();
    let code_muted_hex = p.code_muted.hex();
    let mut text_count = 0usize;
    let mut border_count = 0usize;

    for element in elements {
        let Some(rect) = element.get("rect").map(|_| j_rect(element)) else {
            continue;
        };
        if rect[2] <= 0.0 || rect[3] <= 0.0 {
            continue;
        }
        let x0 = rect[0].floor().max(0.0) as usize;
        let y0 = rect[1].floor().max(0.0) as usize;
        let x1 = ((rect[0] + rect[2]).ceil().max(0.0) as usize).min(width as usize);
        let y1 = ((rect[1] + rect[3]).ceil().max(0.0) as usize).min(height as usize);
        if x1 <= x0 || y1 <= y0 {
            continue;
        }
        let visible = ((x1 - x0) * (y1 - y0)) as f64;
        if visible / (rect[2] * rect[3]).max(1.0) < 0.5 {
            continue;
        }

        if let Some(color_hex) = j_str(element, "color") {
            let text = j_str(element, "text").unwrap_or("");
            let opacity = j_f64(element, "opacity").unwrap_or(1.0);
            if text.trim().is_empty() || opacity < 0.99 {
                continue;
            }
            let fg = parse_hex_rgb(color_hex).expect("text colour hex");
            let mut counts: HashMap<[u8; 3], usize> = HashMap::new();
            for y in y0..y1 {
                for x in x0..x1 {
                    let i = (y * width as usize + x) * 4;
                    let px = [rgba[i], rgba[i + 1], rgba[i + 2]];
                    *counts.entry(px).or_default() += 1;
                }
            }
            let mode = counts
                .iter()
                .max_by_key(|(pixel, count)| (**count, std::cmp::Reverse(**pixel)))
                .map(|(pixel, _)| *pixel)
                .expect("non-empty text rect");
            let style = element.get("textStyle");
            let size = style
                .and_then(|s| s.get("size"))
                .and_then(Json::as_f64)
                .unwrap_or(14.0);
            let weight = style
                .and_then(|s| s.get("weight"))
                .and_then(Json::as_f64)
                .unwrap_or(400.0);
            let secondary = color_hex == muted_hex || color_hex == code_muted_hex;
            let large = size >= 18.0 || (size >= 14.0 && weight >= 700.0);
            let min_declared = if secondary || large { 3.0 } else { 4.5 };
            let declared = contrast_rgb(fg, mode);
            assert!(
                declared + 0.02 >= min_declared,
                "{label}: text {text:?} on {:?} (key {:?}) declared contrast {declared:.2} < {min_declared:.1} (ink {color_hex}, bg #{:02x}{:02x}{:02x})",
                j_str(element, "path"),
                j_str(element, "key"),
                mode[0],
                mode[1],
                mode[2]
            );
            let rendered = counts
                .keys()
                .map(|px| contrast_rgb(*px, mode))
                .fold(0.0f64, f64::max);
            assert!(
                rendered >= 2.95,
                "{label}: rendered text {text:?} on {:?} reaches only {rendered:.2}:1 contrast against its dominant background",
                j_str(element, "path")
            );
            text_count += 1;
        }

        if let Some(border_hex) = j_str(element, "borderColor") {
            let border = parse_hex_rgb(border_hex).expect("border colour hex");
            let mut background_hex: Option<String> = None;
            let own_fill =
                j_str(element, "fill").filter(|f| *f != "#00000000" && f.ends_with("ff"));
            if let Some(fill) = own_fill {
                background_hex = Some(fill.to_owned());
            } else if let Some(path) = j_str(element, "path") {
                let mut cursor = path;
                while let Some(idx) = cursor.rfind('/') {
                    cursor = &cursor[..idx];
                    if let Some(fill) = fill_by_path.get(cursor) {
                        background_hex = Some(fill.clone());
                        break;
                    }
                }
            }
            let bg_hex = background_hex.unwrap_or_else(|| canvas_hex.clone());
            let bg = parse_hex_rgb(&bg_hex).expect("background hex");
            let ratio = contrast_rgb(border, bg);
            assert!(
                ratio >= 1.2,
                "{label}: border {border_hex} on {bg_hex} (key {:?}) contrast {ratio:.2} < 1.2",
                j_str(element, "key")
            );
            border_count += 1;
        }
    }
    (text_count, border_count)
}

fn assert_scene_colors(scene: &str, elements: &[Json], p: &theme::StudyPalette, label: &str) {
    let canvas = p.canvas.hex();
    let paper = p.paper.hex();
    let ink = p.ink.hex();
    let muted = p.muted.hex();
    let border = p.border.hex();
    let accent = p.accent.hex();
    let accent_surface = p.accent_surface.hex();
    let on_accent = p.on_accent.hex();
    let code_bg = p.code_bg.hex();
    let code_ink = p.code_ink.hex();
    let code_muted = p.code_muted.hex();
    let code_highlight = p.code_highlight.hex();
    let diff_removed = p.diff_removed.hex();

    assert_eq!(
        j_str(j_by_key(elements, "app"), "fill"),
        Some(canvas.as_str()),
        "{label}: canvas fill"
    );
    match scene {
        "library" => {
            assert_eq!(
                j_str(j_by_key(elements, "library-title"), "color"),
                Some(ink.as_str())
            );
            assert_eq!(
                j_str(j_by_key(elements, "library-path-pill"), "fill"),
                Some(accent_surface.as_str())
            );
            let card = elements
                .iter()
                .find(|element| {
                    j_str(element, "role") == Some("button")
                        && j_str(element, "label") == Some("preview.md")
                })
                .expect("preview.md card in library snapshot");
            assert_eq!(j_str(card, "fill"), Some(paper.as_str()));
            assert_eq!(j_str(card, "borderColor"), Some(border.as_str()));
        }
        "preview" => {
            let card = j_by_key(elements, "preview-card");
            assert_eq!(j_str(card, "fill"), Some(paper.as_str()));
            assert_eq!(j_str(card, "borderColor"), Some(border.as_str()));
            let h1 = j_text(elements, "山间小记");
            assert_eq!(j_str(h1, "color"), Some(ink.as_str()));
            let rust = elements
                .iter()
                .find(|element| {
                    j_str(element, "text").is_some_and(|text| text.starts_with("fn main() {"))
                })
                .expect("rust code text");
            assert_eq!(j_str(rust, "color"), Some(code_ink.as_str()));
            let code_panel = elements
                .iter()
                .find(|element| {
                    j_str(element, "role") == Some("code")
                        && j_str(element, "fill") == Some(code_bg.as_str())
                        && j_rect_contains(j_rect(element), j_rect(rust))
                })
                .expect("built-in code panel in snapshot");
            assert_eq!(j_str(code_panel, "role"), Some("code"));
            assert!(
                elements
                    .iter()
                    .any(|element| j_str(element, "fill") == Some(diff_removed.as_str())),
                "{label}: removed diff row tint"
            );
            assert!(
                elements
                    .iter()
                    .any(|element| j_str(element, "fill") == Some(code_highlight.as_str())),
                "{label}: added/highlight row tint"
            );
            assert_eq!(
                j_str(j_text(elements, "丢失的风景"), "color"),
                Some(ink.as_str())
            );
            assert_eq!(
                j_str(j_by_key(elements, "save-status-text"), "color"),
                Some(muted.as_str())
            );
        }
        "edit-palette" => {
            let card = j_by_key(elements, "editor-card");
            assert_eq!(j_str(card, "fill"), Some(paper.as_str()));
            assert_eq!(j_str(card, "borderColor"), Some(border.as_str()));
            let palette = j_by_key(elements, "slash-palette-content");
            assert_eq!(j_str(palette, "fill"), Some(paper.as_str()));
            assert_eq!(j_str(palette, "borderColor"), Some(border.as_str()));
            assert_eq!(
                j_str(j_by_key(elements, "preview-fab"), "fill"),
                Some(accent.as_str())
            );
            assert_eq!(
                j_str(j_by_key(elements, "palette-title"), "color"),
                Some(muted.as_str())
            );
            assert_eq!(
                j_str(j_by_key(elements, "palette-name-tabs"), "color"),
                Some(ink.as_str())
            );
        }
        "blocks" => {
            assert_eq!(
                j_str(j_by_key(elements, "tabs-tab-0-0"), "fill"),
                Some(accent.as_str())
            );
            assert_eq!(
                j_str(j_text(elements, "装备"), "color"),
                Some(on_accent.as_str())
            );
            assert_eq!(
                j_str(j_by_key(elements, "tabs-tab-0-1"), "fill"),
                Some(accent_surface.as_str())
            );
            assert_eq!(
                j_str(j_text(elements, "食物"), "color"),
                Some(accent.as_str())
            );
            let panel = j_by_key(elements, "tabs-panel-0");
            assert_eq!(j_str(panel, "fill"), Some(paper.as_str()));
            assert_eq!(j_str(panel, "borderColor"), Some(border.as_str()));
            let fold = j_by_key_prefix(elements, "fold-block-");
            assert_eq!(j_str(fold, "fill"), Some(paper.as_str()));
            assert_eq!(j_str(fold, "borderColor"), Some(border.as_str()));
            assert_eq!(
                j_str(j_by_key_prefix(elements, "fold-summary-"), "color"),
                Some(ink.as_str())
            );
            let code_card = j_by_key_prefix(elements, "code-block-");
            assert_eq!(j_str(code_card, "fill"), Some(code_bg.as_str()));
            assert_eq!(
                j_str(code_card, "borderColor"),
                Some(code_highlight.as_str())
            );
            assert_eq!(
                j_str(j_text(elements, "safety.rs"), "color"),
                Some(code_ink.as_str())
            );
            let tag = j_by_key_prefix(elements, "code-lang-");
            assert_eq!(j_str(tag, "borderColor"), Some(code_highlight.as_str()));
            let tag_text = elements
                .iter()
                .find(|element| {
                    j_str(element, "text") == Some("rust")
                        && j_str(element, "path").is_some_and(|path| {
                            j_str(tag, "path")
                                .is_some_and(|tag_path| path.starts_with(&format!("{tag_path}/")))
                        })
                })
                .expect("language tag text");
            assert_eq!(j_str(tag_text, "color"), Some(code_muted.as_str()));
            assert!(
                elements.iter().any(|element| {
                    j_str(element, "key").is_some_and(|key| key.starts_with("code-line-"))
                        && j_str(element, "fill") == Some(code_highlight.as_str())
                }),
                "{label}: enhanced code highlighted line"
            );
        }
        other => panic!("unknown snapshot scene {other:?}"),
    }
}

#[test]
fn theme_snapshot_baselines_match_png_and_tree() {
    let regen = std::env::var("AMARKDOWN_REGEN_SNAPSHOTS").is_ok_and(|v| v == "1");
    let baseline_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/snapshots/theme");
    if regen {
        std::fs::create_dir_all(&baseline_dir).expect("create snapshot baseline directory");
    }
    let fixtures = fixtures_dir();
    let fixtures_str = fixtures.to_str().expect("utf8 fixtures path");
    // The library rows show file modification dates, so the library snapshot uses a temp copy
    // with every mtime pinned to a fixed instant (2026-01-15 UTC) to keep the baseline stable
    // across checkouts and CI machines.
    let library_root = TempRoot::new("library-snapshot");
    let fixed_mtime = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_768_435_200);
    let mut fixture_names: Vec<String> = std::fs::read_dir(&fixtures)
        .expect("read fixtures dir")
        .map(|entry| entry.expect("fixture dir entry").path())
        .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("md"))
        .map(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .expect("utf8 fixture name")
                .to_owned()
        })
        .collect();
    fixture_names.sort();
    for name in &fixture_names {
        let dst = library_root.path().join(name);
        std::fs::copy(fixtures.join(name), &dst).expect("copy fixture into snapshot library root");
        std::fs::OpenOptions::new()
            .write(true)
            .open(&dst)
            .expect("open copied fixture")
            .set_modified(fixed_mtime)
            .expect("pin fixture modification time");
    }
    let library_str = library_root
        .path()
        .to_str()
        .expect("utf8 library snapshot path");
    let blocks_root = TempRoot::new("blocks-snapshot");
    blocks_root.write("blocks.md", BLOCKS_DOC);
    let blocks_str = blocks_root.path().to_str().expect("utf8 temp path");
    let edit_script = r#"[{"t": 0.15, "type": "tap", "key": "edit-fab", "hold": 0.03}, {"t": 0.5, "type": "tap", "key": "slash-button", "hold": 0.03}]"#;

    let cases: [(&str, bool, &str, &[&str], Option<&str>); 8] = [
        (
            "light-library.png",
            false,
            "library",
            &["--size", "390x844", "--scale", "1", "--theme", "light"],
            None,
        ),
        (
            "dark-library.png",
            true,
            "library",
            &["--size", "390x844", "--scale", "1", "--theme", "dark"],
            None,
        ),
        (
            "light-preview.png",
            false,
            "preview",
            &["--size", "390x1420", "--scale", "1", "--theme", "light"],
            None,
        ),
        (
            "dark-preview.png",
            true,
            "preview",
            &["--size", "390x1420", "--scale", "1", "--theme", "dark"],
            None,
        ),
        (
            "light-edit-palette.png",
            false,
            "edit-palette",
            &[
                "--size", "390x844", "--scale", "1", "--theme", "light", "--at", "1.3",
            ],
            Some(edit_script),
        ),
        (
            "dark-edit-palette.png",
            true,
            "edit-palette",
            &[
                "--size", "390x844", "--scale", "1", "--theme", "dark", "--at", "1.3",
            ],
            Some(edit_script),
        ),
        (
            "light-blocks.png",
            false,
            "blocks",
            &["--size", "390x700", "--scale", "1", "--theme", "light"],
            None,
        ),
        (
            "dark-blocks.png",
            true,
            "blocks",
            &["--size", "390x700", "--scale", "1", "--theme", "dark"],
            None,
        ),
    ];

    let mut report = Vec::new();
    for (file, dark, scene, args, script) in cases {
        let envs: Vec<(&str, &str)> = match scene {
            "library" => vec![("AMARKDOWN_ROOT", library_str)],
            "preview" | "edit-palette" => vec![
                ("AMARKDOWN_ROOT", fixtures_str),
                ("AMARKDOWN_OPEN", "preview.md"),
            ],
            "blocks" => vec![
                ("AMARKDOWN_ROOT", blocks_str),
                ("AMARKDOWN_OPEN", "blocks.md"),
            ],
            other => panic!("unknown scene {other}"),
        };
        let run = run_cli(file.trim_end_matches(".png"), args, &envs, script);
        assert_eq!(
            run.tree.get("dark_system").and_then(Json::as_bool),
            Some(dark),
            "{file}: tree dark_system"
        );
        let p = theme::StudyPalette::for_theme(dark);
        let elements = tree_elements(&run.tree);
        assert_palette_only(elements, &p, file);
        assert_scene_colors(scene, elements, &p, file);
        let (texts, borders) = audit_rendered_png_and_tree(&run.png, &run.tree, &p, file);
        report.push(format!(
            "{file}: {texts} text / {borders} border regions audited"
        ));

        let baseline_path = baseline_dir.join(file);
        let rendered = std::fs::read(&run.png).expect("rendered snapshot PNG readable");
        if regen {
            std::fs::write(&baseline_path, &rendered).expect("write snapshot baseline");
        } else {
            let baseline = std::fs::read(&baseline_path).unwrap_or_else(|_| {
                panic!(
                    "missing snapshot baseline {}; regenerate with AMARKDOWN_REGEN_SNAPSHOTS=1 cargo test --offline --test headless_theme theme_snapshot_baselines",
                    baseline_path.display()
                )
            });
            assert!(
                rendered == baseline,
                "snapshot {file} differs from committed baseline ({} vs {} bytes); regenerate with AMARKDOWN_REGEN_SNAPSHOTS=1 cargo test --offline --test headless_theme theme_snapshot_baselines",
                rendered.len(),
                baseline.len()
            );
        }
    }
    if std::env::var_os("AMARKDOWN_THEME_AUDIT_REPORT").is_some() {
        eprintln!("{}", report.join("\n"));
    }
}

#[test]
fn dark_edit_and_slash_palette_use_dark_study_palette() {
    let mut rt = launch_theme(&fixtures_dir(), true);
    rt.click_by_role("button", "preview.md");
    pump(&mut rt);
    rt.click("edit-fab");
    pump(&mut rt);
    assert_eq!(rt.state.screen, amarkdown::app::Screen::Edit);
    rt.click("slash-button");
    pump(&mut rt);
    assert!(rt.state.palette_open, "slash palette is open");
    let elements = rt.elements();

    // Dark canvas, dark paper source card, hairline rule and hint inks.
    assert_eq!(by_key(&elements, "app").fill, color("#0c120f"));
    let card = by_key(&elements, "editor-card");
    assert_eq!(card.fill, color("#111914"));
    assert_eq!(card.border_color, Some(color("#22312a")));
    assert_eq!(by_key(&elements, "editor-hint-rule").fill, color("#22312a"));
    assert_eq!(
        by_key(&elements, "editor-hint-slash").text_color,
        Some(color("#e9f1eb"))
    );
    assert_eq!(
        by_key(&elements, "editor-hint-text").text_color,
        Some(color("#93a49b"))
    );
    assert_eq!(
        by_key(&elements, "edit-doc-name").text_color,
        Some(color("#e9f1eb"))
    );
    let textbox = rt
        .find_by_role("textbox", amarkdown::strings::EDITOR_LABEL)
        .expect("source editor");
    assert_eq!(
        textbox.text_color,
        Some(color("#e9f1eb")),
        "editor ink on dark paper"
    );

    // Accent FABs keep legible on-accent ink; the round `/` button is dark paper + ink.
    let preview_fab = by_key(&elements, "preview-fab");
    assert_eq!(preview_fab.fill, color("#45c092"));
    let fab_text = elements
        .iter()
        .find(|element| {
            element.text.as_deref() == Some(amarkdown::strings::PREVIEW)
                && element.path.starts_with(&format!("{}/", preview_fab.path))
        })
        .expect("preview FAB label");
    assert_eq!(fab_text.text_color, Some(color("#06150f")));
    let slash = by_key(&elements, "slash-button");
    assert_eq!(slash.fill, color("#111914"));
    assert_eq!(slash.border_color, Some(color("#22312a")));
    assert_eq!(
        by_key(&elements, "slash-button-glyph").text_color,
        Some(color("#e9f1eb"))
    );

    // Slash palette bubble: dark paper surface, hairline border, accent icon squares, dark inks.
    let palette = by_key(&elements, "slash-palette-content");
    assert_eq!(palette.fill, color("#111914"));
    assert_eq!(palette.border_color, Some(color("#22312a")));
    assert_eq!(
        by_key(&elements, "palette-title").text_color,
        Some(color("#93a49b"))
    );
    assert_eq!(
        by_key(&elements, "palette-name-tabs").text_color,
        Some(color("#e9f1eb"))
    );
    assert_eq!(
        by_key(&elements, "palette-syntax-tabs").text_color,
        Some(color("#93a49b"))
    );
    let icon_square = by_key(&elements, "palette-icon-tabs");
    assert_eq!(icon_square.fill, color("#173329"));
}

fn type_text(rt: &mut Runtime<State>, text: &str) {
    for ch in text.chars() {
        rt.key(rune::KeyEvent::from(rune::Key::Text(ch.to_string())));
        rt.frame(0.0);
    }
}

#[test]
fn runtime_system_dark_switch_updates_ui_and_preserves_edit_state() {
    let root = TempRoot::new("runtime-switch");
    root.copy_fixture("preview.md");
    let mut rt = launch_theme(root.path(), false);
    assert_eq!(by_key(&rt.elements(), "app").fill, color("#edf0eb"));

    rt.click_by_role("button", "preview.md");
    pump(&mut rt);
    rt.click("edit-fab");
    pump(&mut rt);
    rt.focus_by_role("textbox", amarkdown::strings::EDITOR_LABEL);
    pump(&mut rt);
    type_text(&mut rt, "夜间追加");
    pump(&mut rt);
    let editor_text = rt
        .find_by_role("textbox", amarkdown::strings::EDITOR_LABEL)
        .expect("editor")
        .text
        .clone()
        .expect("editor text");
    assert!(editor_text.contains("夜间追加"));
    rt.click("slash-button");
    pump(&mut rt);
    assert_eq!(rt.state.screen, amarkdown::app::Screen::Edit);
    assert!(rt.state.palette_open);

    // Live switch to dark: every surface rebuilds in dark colours, state stays intact.
    rt.set_system_dark(true);
    pump(&mut rt);
    assert_eq!(
        rt.state.screen,
        amarkdown::app::Screen::Edit,
        "screen preserved"
    );
    assert!(rt.state.palette_open, "palette preserved");
    assert_eq!(
        rt.find_by_role("textbox", amarkdown::strings::EDITOR_LABEL)
            .expect("editor after switch")
            .text
            .as_deref(),
        Some(editor_text.as_str()),
        "editor text preserved"
    );
    let elements = rt.elements();
    assert_eq!(by_key(&elements, "app").fill, color("#0c120f"));
    assert_eq!(by_key(&elements, "editor-card").fill, color("#111914"));
    assert_eq!(
        by_key(&elements, "slash-palette-content").fill,
        color("#111914")
    );
    assert_eq!(by_key(&elements, "preview-fab").fill, color("#45c092"));

    // And back to light without losing the same state.
    rt.set_system_dark(false);
    pump(&mut rt);
    assert_eq!(rt.state.screen, amarkdown::app::Screen::Edit);
    assert!(rt.state.palette_open);
    assert_eq!(
        rt.find_by_role("textbox", amarkdown::strings::EDITOR_LABEL)
            .expect("editor after switching back")
            .text
            .as_deref(),
        Some(editor_text.as_str())
    );
    assert_eq!(by_key(&rt.elements(), "app").fill, color("#edf0eb"));
    assert_eq!(
        by_key(&rt.elements(), "slash-palette-content").fill,
        color("#fbfcf9")
    );
}

#[test]
fn runtime_system_dark_switch_keeps_active_tab_and_theme_follows_on_preview() {
    let mut rt = launch_theme(&fixtures_dir(), false);
    rt.click_by_role("button", "tabs.md");
    pump(&mut rt);
    rt.click("tabs-tab-0-1");
    pump(&mut rt);
    assert_eq!(rt.state.active_tab(0), 1);
    assert!(text_containing(&rt.elements(), "面包、鸡蛋").text.is_some());

    rt.set_system_dark(true);
    pump(&mut rt);
    assert_eq!(rt.state.active_tab(0), 1, "active tab preserved");
    let elements = rt.elements();
    assert_eq!(by_key(&elements, "preview-card").fill, color("#111914"));
    assert_eq!(by_key(&elements, "tabs-tab-0-1").fill, color("#45c092"));
    assert_eq!(by_key(&elements, "tabs-tab-0-0").fill, color("#173329"));
    let panel = by_key(&elements, "tabs-panel-0");
    assert_eq!(panel.fill, color("#111914"));
    assert_eq!(panel.border_color, Some(color("#22312a")));
    assert_eq!(
        text_containing(&elements, "面包、鸡蛋").text_color,
        Some(color("#e9f1eb"))
    );
}

fn theme_toggle_words(text: &str) -> bool {
    let lower = text.to_lowercase();
    [
        "theme",
        "dark",
        "light",
        "appearance",
        "主题",
        "明暗",
        "浅色",
        "深色",
        "暗色",
        "夜间",
        "日间",
        "跟随系统",
    ]
    .iter()
    .any(|word| lower.contains(word))
}

fn assert_no_theme_toggle(elements: &[ElementInfo]) {
    for element in elements {
        for value in [
            element.key.as_deref(),
            element.label.as_deref(),
            element.accessible_name.as_deref(),
            element.test_id.as_deref(),
        ]
        .into_iter()
        .flatten()
        {
            assert!(
                !theme_toggle_words(value),
                "found theme-toggle-like control text {value:?} on {:?}",
                element.path
            );
        }
        assert!(
            !matches!(element.role, "switch" | "checkbox" | "radio"),
            "unexpected toggle-like control {:?} {:?}",
            element.role,
            element.key
        );
    }
}

fn button_count_in(elements: &[ElementInfo], subtree_key: &str) -> usize {
    let root = by_key(elements, subtree_key);
    let prefix = format!("{}/", root.path);
    elements
        .iter()
        .filter(|element| element.role == "button" && element.path.starts_with(&prefix))
        .count()
}

#[test]
fn no_manual_theme_toggle_exists_on_any_surface() {
    // Library: only the 「更多」 round button in the header.
    let mut rt = launch_theme(&fixtures_dir(), false);
    let library = rt.elements();
    assert_no_theme_toggle(&library);
    assert_eq!(button_count_in(&library, "library-header"), 1);

    // Preview: back / more only in the top bar.
    rt.click_by_role("button", "preview.md");
    pump(&mut rt);
    let preview = rt.elements();
    assert_no_theme_toggle(&preview);
    let topbar = preview
        .iter()
        .filter(|element| element.role == "button" && element.rect[1] < 60.0)
        .count();
    assert_eq!(topbar, 2, "preview top bar has only back and more");

    // Edit + palette: back / more / `/` / 预览, and the four fixed commands; no theme control.
    rt.click("edit-fab");
    pump(&mut rt);
    let edit = rt.elements();
    assert_no_theme_toggle(&edit);
    let edit_top = edit
        .iter()
        .filter(|element| element.role == "button" && element.rect[1] < 60.0)
        .count();
    assert_eq!(edit_top, 2, "edit top bar has only back and more");
    rt.click("slash-button");
    pump(&mut rt);
    let palette = rt.elements();
    assert_no_theme_toggle(&palette);
    let palette_buttons = palette
        .iter()
        .filter(|element| {
            element.role == "button"
                && element
                    .key
                    .as_deref()
                    .is_some_and(|key| key.starts_with("palette-item-"))
        })
        .count();
    assert_eq!(
        palette_buttons, 4,
        "palette has only the four fixed commands"
    );
}

fn contrast(a: rune::Color, b: rune::Color) -> f32 {
    let (la, lb) = (a.luminance(), b.luminance());
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

fn assert_contrast(label: &str, fg: rune::Color, bg: rune::Color, min: f32) {
    let ratio = contrast(fg, bg);
    if std::env::var_os("AMARKDOWN_THEME_AUDIT_REPORT").is_some() {
        eprintln!("{label}: {ratio:.2} (min {min:.1})");
    }
    assert!(
        ratio >= min,
        "{label}: WCAG contrast {ratio:.2} < required {min:.1} ({fg:?} on {bg:?})"
    );
}

#[test]
fn study_palette_matches_the_design_hex_values() {
    let light = theme::StudyPalette::light();
    for (name, got, hex) in [
        ("canvas", light.canvas, "#edf0eb"),
        ("paper", light.paper, "#fbfcf9"),
        ("ink", light.ink, "#14201b"),
        ("muted", light.muted, "#69766f"),
        ("border", light.border, "#dde4dc"),
        ("accent", light.accent, "#0e6b4f"),
        ("accent_surface", light.accent_surface, "#e1eee7"),
        ("on_accent", light.on_accent, "#ffffff"),
        ("code_bg", light.code_bg, "#10231c"),
        ("code_ink", light.code_ink, "#e6f1ea"),
        ("code_muted", light.code_muted, "#8fae9f"),
        ("code_highlight", light.code_highlight, "#1c3d30"),
    ] {
        assert_eq!(got, color(hex), "light {name}");
    }
    let dark = theme::StudyPalette::dark();
    for (name, got, hex) in [
        ("canvas", dark.canvas, "#0c120f"),
        ("paper", dark.paper, "#111914"),
        ("ink", dark.ink, "#e9f1eb"),
        ("muted", dark.muted, "#93a49b"),
        ("border", dark.border, "#22312a"),
        ("accent", dark.accent, "#45c092"),
        ("accent_surface", dark.accent_surface, "#173329"),
        ("on_accent", dark.on_accent, "#06150f"),
        ("code_bg", dark.code_bg, "#0a100d"),
        ("code_ink", dark.code_ink, "#dfece3"),
        ("code_muted", dark.code_muted, "#7e9588"),
        ("code_highlight", dark.code_highlight, "#17362b"),
    ] {
        assert_eq!(got, color(hex), "dark {name}");
    }
}

#[test]
fn study_kit_tokens_follow_the_study_palette_in_both_themes() {
    for dark in [false, true] {
        let k = theme::study_kit(dark);
        let p = theme::StudyPalette::for_theme(dark);
        assert_eq!(k.dark, dark);
        for (name, got, want) in [
            ("page", k.c.page, p.canvas),
            ("bg_deep", k.c.bg_deep, p.canvas),
            ("bg_base", k.c.bg_base, p.paper),
            ("layer_01", k.c.layer_01, p.paper),
            ("layer_02", k.c.layer_02, p.accent_surface),
            ("layer_03", k.c.layer_03, p.code_highlight),
            ("surface_raised", k.c.surface_raised, p.paper),
            ("surface_weak", k.c.surface_weak, p.accent_surface),
            ("surface_float", k.c.surface_float, p.paper),
            ("surface_disabled", k.c.surface_disabled, p.accent_surface),
            ("text_base", k.c.text_base, p.ink),
            ("text_strong", k.c.text_strong, p.ink),
            ("text_muted", k.c.text_muted, p.muted),
            ("text_faint", k.c.text_faint, p.muted),
            ("text_weak", k.c.text_weak, p.muted),
            ("text_inverse", k.c.text_inverse, p.paper),
            ("text_accent", k.c.text_accent, p.accent),
            ("icon_base", k.c.icon_base, p.ink),
            ("icon_muted", k.c.icon_muted, p.muted),
            ("icon_faint", k.c.icon_faint, p.muted),
            ("icon_accent", k.c.icon_accent, p.accent),
            ("icon_inverse", k.c.icon_inverse, p.paper),
            ("std_icon", k.c.std_icon, p.muted),
            ("std_icon_strong", k.c.std_icon_strong, p.ink),
            ("border_base", k.c.border_base, p.border),
            ("border_muted", k.c.border_muted, p.border),
            ("border_strong", k.c.border_strong, p.border),
            ("border_weak", k.c.border_weak, p.border),
            ("border_focus", k.c.border_focus, p.accent),
            ("std_border", k.c.std_border, p.border),
            ("bg_accent", k.c.bg_accent, p.accent),
            ("submit_fg", k.c.submit_fg, p.on_accent),
            ("submit_icon", k.c.submit_icon, p.on_accent),
        ] {
            assert_eq!(
                got,
                want,
                "{name} in {} theme",
                if dark { "dark" } else { "light" }
            );
        }
    }
}

#[test]
fn contrast_audit_meets_documented_thresholds_in_both_themes() {
    // Documented thresholds (WCAG 2.x relative-luminance ratio):
    // - body/heading ink and accent text on their surfaces: >= 4.5 (AA normal text)
    // - secondary/muted text and code-muted text: >= 3.0 (ticket floor; muted clears 3.9+)
    // - ink/accent on accent fills: >= 4.5
    // - code ink on code surfaces: >= 4.5; code highlight band vs code bg >= 1.2,
    //   removed-diff tint band vs code bg >= 1.1 (subtle row tint; its ink clears 4.5)
    // - hairline palette border vs paper >= 1.2 (decorative separator; accent borders carry 4.5+)
    // - every syntax token colour on both code backgrounds: >= 4.5
    for dark in [false, true] {
        let p = theme::StudyPalette::for_theme(dark);
        let theme_name = if dark { "dark" } else { "light" };
        for (surface_name, surface) in [
            ("paper", p.paper),
            ("canvas", p.canvas),
            ("accent_surface", p.accent_surface),
        ] {
            assert_contrast(
                &format!("{theme_name} ink on {surface_name}"),
                p.ink,
                surface,
                4.5,
            );
            assert_contrast(
                &format!("{theme_name} muted on {surface_name}"),
                p.muted,
                surface,
                3.0,
            );
            assert_contrast(
                &format!("{theme_name} accent on {surface_name}"),
                p.accent,
                surface,
                4.5,
            );
        }
        assert_contrast(
            &format!("{theme_name} on_accent on accent"),
            p.on_accent,
            p.accent,
            4.5,
        );
        assert_contrast(
            &format!("{theme_name} border on paper"),
            p.border,
            p.paper,
            1.2,
        );
        assert_contrast(
            &format!("{theme_name} code ink on code bg"),
            p.code_ink,
            p.code_bg,
            4.5,
        );
        assert_contrast(
            &format!("{theme_name} code muted on code bg"),
            p.code_muted,
            p.code_bg,
            3.0,
        );
        assert_contrast(
            &format!("{theme_name} code ink on code highlight"),
            p.code_ink,
            p.code_highlight,
            4.5,
        );
        assert_contrast(
            &format!("{theme_name} code highlight band on code bg"),
            p.code_highlight,
            p.code_bg,
            1.2,
        );
        assert_contrast(
            &format!("{theme_name} code ink on removed diff tint"),
            p.code_ink,
            p.diff_removed,
            4.5,
        );
        assert_contrast(
            &format!("{theme_name} removed diff tint on code bg"),
            p.diff_removed,
            p.code_bg,
            1.1,
        );
    }

    // The code panel is dark in both themes, so its syntax theme is the dark Study one.
    let syntax = SyntaxTheme::from_kit(&theme::study_kit(true));
    let light_code_bg = theme::StudyPalette::light().code_bg;
    let dark_code_bg = theme::StudyPalette::dark().code_bg;
    for kind in [
        Syntax::Keyword,
        Syntax::String,
        Syntax::Number,
        Syntax::Comment,
        Syntax::Type,
        Syntax::Function,
        Syntax::Property,
        Syntax::Punctuation,
        Syntax::Inserted,
        Syntax::Deleted,
        Syntax::Parameter,
        Syntax::Heading,
        Syntax::Link,
        Syntax::Operator,
        Syntax::Regex,
        Syntax::Attribute,
        Syntax::Variable,
    ] {
        assert_contrast(
            &format!("light code panel syntax {kind:?}"),
            syntax.color(kind),
            light_code_bg,
            4.5,
        );
        assert_contrast(
            &format!("dark code panel syntax {kind:?}"),
            syntax.color(kind),
            dark_code_bg,
            4.5,
        );
    }
}

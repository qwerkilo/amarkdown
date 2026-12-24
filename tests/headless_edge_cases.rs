//! Ticket 11 acceptance tests: edge scenarios and the full fixture regression through the
//! headless Rune app seam — empty files, very long documents, multiple custom blocks in source
//! order, malformed fences / corrupt images / read failures, and every fixture in both themes.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use amarkdown::app::{Screen, State};
use amarkdown::theme::StudyPalette;
use amarkdown::{app_with_state, strings};
use rune::{ElementInfo, Env, Key, KeyEvent, Runtime};

const WINDOW: (f32, f32) = (390.0, 844.0);

// ---------------------------------------------------------------------------------------------
// Helpers.
// ---------------------------------------------------------------------------------------------

fn advance(rt: &mut Runtime<State>, seconds: f64) {
    let step: f64 = 1.0 / 60.0;
    let mut remaining = seconds;
    while remaining > 1e-9 {
        let dt = step.min(remaining);
        rt.frame(dt);
        remaining -= dt;
    }
}

fn pump(rt: &mut Runtime<State>) {
    rt.frame(0.0);
    advance(rt, 0.4);
}

fn launch_state(state: State, dark: bool) -> Runtime<State> {
    let mut rt = app_with_state(state).headless_runtime(WINDOW, Env::new(dark, 2.0));
    pump(&mut rt);
    rt
}

fn launch_local(root: &Path, dark: bool) -> Runtime<State> {
    launch_state(State::new(root), dark)
}

fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

struct TempRoot {
    path: PathBuf,
}

impl TempRoot {
    fn new(tag: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "amarkdown-edge-{tag}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("create temp notes root");
        Self { path }
    }

    fn file(&self, rel: &str, content: &str) {
        self.bytes(rel, content.as_bytes());
    }

    fn bytes(&self, rel: &str, content: &[u8]) {
        let path = self.path.join(rel);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("create parent dir");
        }
        std::fs::write(path, content).expect("write temp file");
    }

    fn copy_fixture(&self, name: &str) {
        let source = fixtures_dir().join(name);
        std::fs::copy(source, self.path.join(name)).expect("copy fixture into temp root");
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

fn open_card(rt: &mut Runtime<State>, name: &str) {
    rt.click_by_role("button", name);
    pump(rt);
}

fn tap_key(rt: &mut Runtime<State>, key: &str) {
    rt.click(key);
    advance(rt, 0.25);
}

fn press_key(rt: &mut Runtime<State>, key: Key) {
    rt.key(KeyEvent::from(key));
    rt.frame(0.0);
}

fn type_text(rt: &mut Runtime<State>, text: &str) {
    for ch in text.chars() {
        rt.key(KeyEvent::from(Key::Text(ch.to_string())));
        rt.frame(0.0);
    }
}

fn by_key<'a>(elements: &'a [ElementInfo], key: &str) -> &'a ElementInfo {
    elements
        .iter()
        .find(|element| !element.exiting && element.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("no live element with key {key:?}"))
}

fn has_text(elements: &[ElementInfo], exact: &str) -> bool {
    elements
        .iter()
        .any(|element| !element.exiting && element.text.as_deref() == Some(exact))
}

fn text_containing<'a>(elements: &'a [ElementInfo], needle: &str) -> &'a ElementInfo {
    elements
        .iter()
        .find(|element| {
            !element.exiting
                && element
                    .text
                    .as_deref()
                    .is_some_and(|text| text.contains(needle))
        })
        .unwrap_or_else(|| panic!("no live text element containing {needle:?}"))
}

fn text_exact<'a>(elements: &'a [ElementInfo], exact: &str) -> &'a ElementInfo {
    elements
        .iter()
        .find(|element| !element.exiting && element.text.as_deref() == Some(exact))
        .unwrap_or_else(|| panic!("no live text element equal to {exact:?}"))
}

fn text_count(elements: &[ElementInfo], exact: &str) -> usize {
    elements
        .iter()
        .filter(|element| !element.exiting && element.text.as_deref() == Some(exact))
        .count()
}

fn has_role_named(elements: &[ElementInfo], role: &str, name: &str) -> bool {
    elements.iter().any(|element| {
        !element.exiting && element.role == role && element.accessible_name.as_deref() == Some(name)
    })
}

fn a11y_has(rt: &Runtime<State>, expected: &str) -> bool {
    rt.accessibility_json().to_string().contains(expected)
}

// ---------------------------------------------------------------------------------------------
// Empty document: blank/empty preview, then enter edit, type and autosave real bytes.
// ---------------------------------------------------------------------------------------------

#[test]
fn empty_document_previews_safely_and_edits_autosave_in_both_themes() {
    for dark in [false, true] {
        let root = TempRoot::new("empty-doc");
        root.file("空白.md", "");
        let mut rt = launch_local(root.path(), dark);

        open_card(&mut rt, "空白.md");
        assert_eq!(rt.state.screen, Screen::Preview);
        assert_eq!(rt.state.doc_name(), Some("空白.md"));
        assert_eq!(rt.state.source(), "");
        assert!(rt.find("preview-card").is_some(), "preview surface renders");
        let edit_fab = rt
            .find_by_role("button", strings::EDIT)
            .expect("edit FAB remains available for an empty document");
        assert!(edit_fab.focusable);
        let elements = rt.elements();
        assert!(
            elements
                .iter()
                .all(|element| element.key.as_deref() != Some("image-error")),
            "empty preview shows no error banner"
        );

        // Enter edit: the source editor is empty and focused, ready for typing.
        tap_key(&mut rt, "edit-fab");
        assert_eq!(rt.state.screen, Screen::Edit);
        let editor = rt
            .find_by_role("textbox", strings::EDITOR_LABEL)
            .expect("source editor on an empty document");
        assert_eq!(editor.text.as_deref(), Some(""));
        rt.focus_by_role("textbox", strings::EDITOR_LABEL);
        advance(&mut rt, 0.1);

        type_text(&mut rt, "# 空文档");
        press_key(&mut rt, Key::Enter);
        press_key(&mut rt, Key::Enter);
        type_text(&mut rt, "第一行。");
        let expected = "# 空文档\n\n第一行。";
        assert_eq!(rt.state.source(), expected);
        assert!(has_role_named(&rt.elements(), "status", strings::SAVING));

        // Debounced autosave writes the real bytes to the temp file on disk.
        advance(&mut rt, 0.8);
        assert_eq!(
            std::fs::read(root.path().join("空白.md")).expect("read saved bytes"),
            expected.as_bytes()
        );
        assert!(has_role_named(&rt.elements(), "status", strings::SAVED));

        // Returning to preview renders what was typed.
        tap_key(&mut rt, "preview-fab");
        assert_eq!(rt.state.screen, Screen::Preview);
        let elements = rt.elements();
        let heading = text_exact(&elements, "空文档");
        assert_eq!(heading.role, "heading");
        assert!(has_text(&elements, "第一行。"));
        assert_eq!(rt.state.source(), expected);
    }
}

// ---------------------------------------------------------------------------------------------
// Long document: hundreds of KB and ≥1000 blocks render within budget, tree stays bounded, and
// the preview scrolls smoothly.
// ---------------------------------------------------------------------------------------------

fn long_document_source() -> String {
    let mut source = String::with_capacity(320_000);
    for index in 0..1000 {
        source.push_str(&format!(
            "## 第 {index} 节\n\n这是第 {index} 节的正文段落，用来验证很长的文档仍能完整渲染：包含 **加粗文字**、`行内代码`，以及足够多的中文内容来达到数百 KB 的单文件体积。这一段还会重复出现，以确认较长篇幅下渲染依然稳定。\n\n"
        ));
    }
    source
}

#[test]
fn long_document_renders_within_budget_with_bounded_tree_and_scrolls() {
    let root = TempRoot::new("long");
    let source = long_document_source();
    assert!(
        source.len() > 250_000,
        "long fixture is hundreds of KB: {} bytes",
        source.len()
    );
    root.file("long.md", &source);

    let start = Instant::now();
    let mut rt = launch_local(root.path(), false);
    rt.click_by_role("button", "long.md");
    pump(&mut rt);
    let render_elapsed = start.elapsed();

    assert_eq!(rt.state.screen, Screen::Preview);
    assert_eq!(rt.state.doc_name(), Some("long.md"));
    let elements = rt.elements();
    let first = elements
        .iter()
        .find(|element| {
            element.role == "heading" && element.accessible_name.as_deref() == Some("第 0 节")
        })
        .expect("first section heading rendered");
    let last = elements
        .iter()
        .find(|element| {
            element.role == "heading" && element.accessible_name.as_deref() == Some("第 999 节")
        })
        .expect("last section heading rendered");
    assert!(
        last.rect[1] > first.rect[1] + 20_000.0,
        "whole document laid out in order: first y={}, last y={}",
        first.rect[1],
        last.rect[1]
    );
    assert!(
        elements.len() < 40_000,
        "element tree stays bounded for 2000 blocks: {} elements",
        elements.len()
    );
    assert!(
        render_elapsed.as_secs_f64() < 15.0,
        "headless render completed in reasonable time: {:.2}s",
        render_elapsed.as_secs_f64()
    );

    // Scrolling works across the long document without falling over.
    rt.set_wheel_glide(false);
    let (_, max_y) = rt
        .scroll_max_f64("preview-scroll")
        .expect("long preview has a scroll range");
    assert!(
        max_y > 30_000.0,
        "scroll extent covers the long document: {max_y}"
    );
    let scroll_start = Instant::now();
    for _ in 0..30 {
        rt.wheel(195.0, 450.0, -1500.0);
        rt.frame(1.0 / 60.0);
    }
    let scroll_elapsed = scroll_start.elapsed();
    let offset = rt
        .scroll_offset_f64("preview-scroll")
        .map(|(_, y)| y)
        .expect("preview scroll offset");
    assert!(
        offset > 10_000.0,
        "wheel scrolling moved the long preview: offset={offset}"
    );
    assert!(
        scroll_elapsed.as_secs_f64() < 10.0,
        "scrolling stayed responsive: {:.2}s",
        scroll_elapsed.as_secs_f64()
    );
    assert!(rt.elements().len() < 40_000);

    eprintln!(
        "long document: {} bytes / 1000 sections; elements={}; render={:.2}s; scroll={:.2}s; scroll_offset={:.0}",
        source.len(),
        elements.len(),
        render_elapsed.as_secs_f64(),
        scroll_elapsed.as_secs_f64(),
        offset
    );
}

// ---------------------------------------------------------------------------------------------
// Multiple custom blocks interleaved with standard Markdown stay in exact source order.
// ---------------------------------------------------------------------------------------------

fn interleaved_source() -> &'static str {
    "# 开头标题\n\n开篇段落。\n\n\
```tabs\n## 甲标签\n- 甲内容\n\n## 乙标签\n- 乙内容\n```\n\n\
中间段落一。\n\n\
```fold\n折叠摘要甲\n折叠正文甲\n```\n\n\
中间段落二。\n\n\
```rust title=\"first.rs\" {1}\nfn first() {}\n```\n\n\
中间段落三。\n\n\
```tabs\n## 丙标签\n- 丙内容\n```\n\n\
```fold\n折叠摘要乙\n折叠正文乙\n```\n\n\
```python title=\"second.py\" {2}\nx = 1\ny = 2\n```\n\n\
## 结尾标题\n\n收尾段落。\n"
}

#[test]
fn multiple_custom_blocks_render_in_source_order_without_missing_or_duplicates() {
    let root = TempRoot::new("order");
    let source = interleaved_source();
    root.file("order.md", source);
    let mut rt = launch_local(root.path(), false);
    open_card(&mut rt, "order.md");
    assert_eq!(rt.state.source(), source, "rendering never rewrites source");
    let elements = rt.elements();

    // Exactly two of each custom block kind, with ids assigned in document order (0..6).
    for prefix in ["tabs-tablist-", "fold-toggle-", "code-block-"] {
        let keys: Vec<&str> = elements
            .iter()
            .filter(|element| !element.exiting)
            .filter_map(|element| element.key.as_deref())
            .filter(|key| key.starts_with(prefix))
            .collect();
        assert!(!keys.is_empty(), "custom block kind {prefix:?} rendered");
    }
    let tabs_keys: Vec<&str> = elements
        .iter()
        .filter_map(|element| element.key.as_deref())
        .filter(|key| key.starts_with("tabs-tablist-"))
        .collect();
    let fold_keys: Vec<&str> = elements
        .iter()
        .filter_map(|element| element.key.as_deref())
        .filter(|key| key.starts_with("fold-toggle-"))
        .collect();
    let code_keys: Vec<&str> = elements
        .iter()
        .filter_map(|element| element.key.as_deref())
        .filter(|key| key.starts_with("code-block-"))
        .collect();
    assert_eq!(tabs_keys, ["tabs-tablist-0", "tabs-tablist-3"]);
    assert_eq!(fold_keys, ["fold-toggle-1", "fold-toggle-4"]);
    assert_eq!(code_keys, ["code-block-2", "code-block-5"]);

    // Every anchor appears exactly once and strictly lower in the layout than the previous one.
    let y_of_text = |text: &str| -> f32 {
        let matches: Vec<&ElementInfo> = elements
            .iter()
            .filter(|element| !element.exiting && element.text.as_deref() == Some(text))
            .collect();
        assert_eq!(matches.len(), 1, "text {text:?} appears exactly once");
        matches[0].rect[1]
    };
    let y_of_key = |key: &str| -> f32 { by_key(&elements, key).rect[1] };
    let mut previous = -1.0f32;
    for (label, y) in [
        ("heading 开头标题", y_of_text("开头标题")),
        ("开篇段落。", y_of_text("开篇段落。")),
        ("tabs-tablist-0", y_of_key("tabs-tablist-0")),
        ("甲标签", y_of_text("甲标签")),
        ("tabs-panel-0", y_of_key("tabs-panel-0")),
        ("甲内容", y_of_text("甲内容")),
        ("中间段落一。", y_of_text("中间段落一。")),
        ("fold-toggle-1", y_of_key("fold-toggle-1")),
        ("折叠摘要甲", y_of_text("折叠摘要甲")),
        ("中间段落二。", y_of_text("中间段落二。")),
        ("code-block-2", y_of_key("code-block-2")),
        ("first.rs", y_of_text("first.rs")),
        ("中间段落三。", y_of_text("中间段落三。")),
        ("tabs-tablist-3", y_of_key("tabs-tablist-3")),
        ("丙标签", y_of_text("丙标签")),
        ("丙内容", y_of_text("丙内容")),
        ("fold-toggle-4", y_of_key("fold-toggle-4")),
        ("折叠摘要乙", y_of_text("折叠摘要乙")),
        ("code-block-5", y_of_key("code-block-5")),
        ("second.py", y_of_text("second.py")),
        ("结尾标题", y_of_text("结尾标题")),
        ("收尾段落。", y_of_text("收尾段落。")),
    ] {
        assert!(
            y > previous,
            "{label} out of source order: y={y}, previous={previous}"
        );
        previous = y;
    }
    assert_eq!(text_count(&elements, "开篇段落。"), 1);
    assert_eq!(text_count(&elements, "收尾段落。"), 1);
    assert!(has_role_named(&elements, "heading", "结尾标题"));
    // No duplicated custom-block ids anywhere in the tree.
    let mut seen = std::collections::HashSet::new();
    for element in &elements {
        if let Some(key) = element.key.as_deref() {
            if ["tabs-tablist-", "fold-toggle-", "code-block-"]
                .iter()
                .any(|prefix| key.starts_with(prefix))
            {
                assert!(
                    seen.insert(key.to_owned()),
                    "duplicate custom block key {key}"
                );
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Malformed fences, corrupt images and read failures: consolidated fallback coverage.
// ---------------------------------------------------------------------------------------------

fn expect_open_error_banner(rt: &Runtime<State>, file: &str, reason: &str) {
    assert_eq!(rt.state.screen, Screen::Library, "{file}: stays in library");
    let elements = rt.elements();
    let banner = by_key(&elements, "library-error");
    assert_eq!(banner.role, "alert");
    assert!(
        banner
            .label
            .as_deref()
            .is_some_and(|label| label.contains(file) && label.contains(reason)),
        "{file}: banner explains the read failure: {:?}",
        banner.label
    );
    assert!(has_text(&elements, strings::OPEN_ERROR_TITLE));
    assert!(
        rt.find_by_role("button", strings::DISMISS).is_ok(),
        "{file}: error banner can be dismissed"
    );
}

#[test]
fn malformed_fences_corrupt_images_and_read_failures_degrade_without_crashing() {
    // Malformed / unknown fences fall back to ordinary rendered code blocks or text, never blank
    // or panicking, using the repository's existing malformed fixtures in a temp root.
    let root = TempRoot::new("malformed");
    for fixture in [
        "malformed.md",
        "fold-malformed.md",
        "code-block-malformed.md",
    ] {
        root.copy_fixture(fixture);
    }
    let mut rt = launch_local(root.path(), false);
    for (fixture, fallback_text) in [
        ("malformed.md", "未知语言的代码"),
        ("fold-malformed.md", "没有闭合的折叠块"),
        ("code-block-malformed.md", "fn broken() {}"),
    ] {
        open_card(&mut rt, fixture);
        assert_eq!(rt.state.screen, Screen::Preview, "{fixture}: preview opens");
        assert_eq!(rt.state.doc_name(), Some(fixture));
        let elements = rt.elements();
        assert!(rt.find("preview-card").is_some(), "{fixture}: preview card");
        let code_cards = elements
            .iter()
            .filter(|element| !element.exiting && element.role == "code")
            .count();
        assert!(code_cards >= 1, "{fixture}: fallback code block rendered");
        let fallback = text_containing(&elements, fallback_text);
        assert!(
            fallback.role == "text" || fallback.role == "code",
            "{fixture}: fallback visible text"
        );
        assert!(
            a11y_has(&rt, fallback_text),
            "{fixture}: fallback announced in a11y tree"
        );
        assert!(!rt.state.source().is_empty());
        tap_key(&mut rt, "nav-back");
    }

    // Corrupt data URLs, non-image data URLs and unreachable external images all take the
    // missing-image placeholder with alt text instead of crashing.
    let images = TempRoot::new("bad-images");
    images.file(
        "坏图.md",
        "# 坏图\n\n![外链图片](https://example.invalid/x.png)\n\n![损坏数据](data:image/png;base64,AAAA)\n\n![非图片](data:text/plain;base64,aGVsbG8=)\n",
    );
    let mut rt = launch_local(images.path(), false);
    open_card(&mut rt, "坏图.md");
    let elements = rt.elements();
    assert_eq!(rt.state.doc_name(), Some("坏图.md"));
    for alt in ["外链图片", "损坏数据", "非图片"] {
        assert!(
            elements.iter().any(|element| {
                !element.exiting && element.role == "image" && element.label.as_deref() == Some(alt)
            }),
            "missing/corrupt image {alt:?} shows an alt placeholder"
        );
        assert!(a11y_has(&rt, alt), "alt {alt:?} reaches a11y tree");
    }

    // Read failures: invalid UTF-8 and a file removed after listing show non-blocking banners
    // and leave the library usable.
    let failures = TempRoot::new("read-fail");
    failures.file("消失.md", "# 会消失\n");
    failures.file("正常.md", "# 正常\n");
    failures.bytes("坏编码.md", &[0xff, 0xfe, 0x80, 0x00]);
    let mut rt = launch_local(failures.path(), false);
    open_card(&mut rt, "坏编码.md");
    expect_open_error_banner(&rt, "坏编码.md", "没有读取权限或文件已损坏");
    tap_key(&mut rt, "library-error-dismiss");
    assert!(rt.find("library-error").is_none());

    std::fs::remove_file(failures.path().join("消失.md")).expect("remove listed file");
    open_card(&mut rt, "消失.md");
    expect_open_error_banner(&rt, "消失.md", "文件不存在或已被移动");

    // Still usable: opening a healthy note works.
    open_card(&mut rt, "正常.md");
    assert_eq!(rt.state.screen, Screen::Preview);
    assert_eq!(rt.state.doc_name(), Some("正常.md"));
    let elements = rt.elements();
    assert_eq!(text_exact(&elements, "正常").role, "heading");
}

// ---------------------------------------------------------------------------------------------
// Full fixture regression in light and dark: every repository fixture plus generated edge docs.
// ---------------------------------------------------------------------------------------------

fn copy_all_fixtures(root: &TempRoot) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(fixtures_dir())
        .expect("read fixtures dir")
        .map(|entry| entry.expect("fixture entry").path())
        .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("md"))
        .map(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .expect("utf8 fixture name")
                .to_owned()
        })
        .collect();
    names.sort();
    for name in &names {
        root.copy_fixture(name);
    }
    names
}

#[test]
fn full_fixture_regression_passes_in_light_and_dark() {
    let root = TempRoot::new("regression");
    let mut names = copy_all_fixtures(&root);
    // Generated edge documents join the regression corpus without touching repo fixtures.
    root.file("edge-empty.md", "");
    root.file("edge-order.md", interleaved_source());
    root.file(
        "edge-bad-images.md",
        "# 坏图\n\n![外链图片](https://example.invalid/x.png)\n\n![损坏数据](data:image/png;base64,AAAA)\n",
    );
    names.extend([
        "edge-empty.md".to_owned(),
        "edge-order.md".to_owned(),
        "edge-bad-images.md".to_owned(),
    ]);
    names.sort();

    for dark in [false, true] {
        let palette = StudyPalette::for_theme(dark);
        let theme = if dark { "dark" } else { "light" };
        let mut rt = launch_local(root.path(), dark);
        for name in &names {
            open_card(&mut rt, name);
            let scene = format!("{theme}/{name}");
            assert_eq!(rt.state.screen, Screen::Preview, "{scene}: preview screen");
            assert_eq!(
                rt.state.doc_name(),
                Some(name.as_str()),
                "{scene}: doc name"
            );
            assert!(rt.find("preview-card").is_some(), "{scene}: preview card");
            let main = rt
                .find_by_role("main", strings::PREVIEW_MAIN)
                .unwrap_or_else(|err| panic!("{scene}: preview main landmark: {err}"));
            assert_eq!(main.key.as_deref(), Some("preview-scroll"));
            assert!(
                rt.find_by_role("button", strings::EDIT).is_ok(),
                "{scene}: edit FAB"
            );
            let elements = rt.elements();
            assert!(!elements.is_empty(), "{scene}: element tree");
            let app = by_key(&elements, "app");
            assert_eq!(
                app.fill, palette.canvas,
                "{scene}: theme canvas follows system_dark"
            );

            let source = std::fs::read_to_string(root.path().join(name)).expect("read doc");
            if let Some(title) = source
                .lines()
                .next()
                .and_then(|line| line.strip_prefix("# "))
            {
                let title = title.trim();
                assert!(
                    has_role_named(&elements, "heading", title),
                    "{scene}: first heading {title:?} rendered"
                );
                assert!(a11y_has(&rt, title), "{scene}: heading in a11y tree");
            } else {
                assert!(
                    source.is_empty(),
                    "{scene}: only empty documents lack a heading"
                );
            }
            tap_key(&mut rt, "nav-back");
            assert_eq!(rt.state.screen, Screen::Library, "{scene}: back to library");
        }
    }
}

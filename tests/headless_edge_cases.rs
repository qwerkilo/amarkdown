//! Ticket 11 acceptance tests: edge scenarios and the full fixture regression through the
//! headless Rune app seam — empty files, very long documents, multiple custom blocks in source
//! order, malformed fences / corrupt images / read failures, and every fixture in both themes.

mod common;

use common::*;

use std::time::Instant;

use amarkdown::app::{Screen, State};
use amarkdown::strings;
use amarkdown::theme::StudyPalette;
use rune::{ElementInfo, Key, Runtime};

fn tap_key(rt: &mut Runtime<State>, key: &str) {
    rt.click(key);
    advance(rt, 0.25);
}

fn open_card_scrolling(rt: &mut Runtime<State>, name: &str) {
    rt.set_wheel_glide(false);
    for _ in 0..200 {
        match rt.find_by_role("button", name) {
            Ok(el) if el.rect[1] >= 100.0 && el.rect[1] + el.rect[3] <= 840.0 => {
                open_card(rt, name);
                return;
            }
            Ok(el) if el.rect[1] < 100.0 => {
                rt.wheel(195.0, 420.0, 300.0);
            }
            _ => {
                rt.wheel(195.0, 420.0, -300.0);
            }
        }
        rt.frame(1.0 / 60.0);
        advance(rt, 0.05);
    }
    panic!("card {name:?} never became visible in the virtualized library list");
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
        assert_eq!(rt.state.surface.screen(), Screen::Preview);
        assert_eq!(
            rt.state.session.doc().map(|doc| doc.name.as_str()),
            Some("空白.md")
        );
        assert_eq!(rt.state.session.source(), "");
        assert!(rt.find("preview-card").is_some(), "preview surface renders");
        let edit_fab = rt
            .find_by_role("button", strings::SOURCE)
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
        tap_button(&mut rt, strings::SOURCE);
        assert_eq!(rt.state.surface.screen(), Screen::Edit);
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
        assert_eq!(rt.state.session.source(), expected);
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
        assert_eq!(rt.state.surface.screen(), Screen::Preview);
        let elements = rt.elements();
        let heading = text_exact(&elements, "空文档");
        assert_eq!(heading.role, "heading");
        assert!(has_text(&elements, "第一行。"));
        assert_eq!(rt.state.session.source(), expected);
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

    assert_eq!(rt.state.surface.screen(), Screen::Preview);
    assert_eq!(
        rt.state.session.doc().map(|doc| doc.name.as_str()),
        Some("long.md")
    );
    let elements = rt.elements();
    let first = elements
        .iter()
        .find(|element| {
            element.role == "heading" && element.accessible_name.as_deref() == Some("第 0 节")
        })
        .expect("first section heading rendered");
    let mounted_articles = elements
        .iter()
        .filter(|element| element.role == "article")
        .count();
    assert!(
        mounted_articles < 200,
        "virtualized preview mounts only a bounded window of blocks: {mounted_articles} articles"
    );
    assert!(
        first.rect[1] > 0.0,
        "first heading laid out near the top: y={}",
        first.rect[1]
    );
    assert!(
        !elements.iter().any(|element| {
            element.role == "heading" && element.accessible_name.as_deref() == Some("第 999 节")
        }),
        "far-off blocks stay unmounted until scrolled into view"
    );
    assert!(
        elements.len() < 4_000,
        "element tree stays bounded for 2000 blocks: {} elements",
        elements.len()
    );
    assert!(
        render_elapsed.as_secs_f64() < 30.0,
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
    let after_scroll = rt.elements();
    assert!(after_scroll.len() < 4_000);
    assert!(
        after_scroll
            .iter()
            .filter(|element| element.role == "article")
            .count()
            < 200,
        "scrolling keeps the mounted preview window bounded"
    );
    assert!(
        after_scroll.iter().any(|element| {
            element.role == "heading"
                && element
                    .accessible_name
                    .as_deref()
                    .is_some_and(|name| name.starts_with("第 ") && name != "第 0 节")
        }),
        "scrolling mounts later sections from the long document"
    );

    // Outline jump reaches a far virtualized block that was never mounted before.
    rt.click_by_role("button", "大纲");
    pump(&mut rt);
    rt.wheel(195.0, 480.0, -100_000.0);
    pump(&mut rt);
    rt.click_by_role("button", "第 999 节");
    pump(&mut rt);
    assert!(
        rt.elements().iter().any(|element| {
            element.role == "heading" && element.accessible_name.as_deref() == Some("第 999 节")
        }),
        "outline jump mounts and reveals the far heading in the virtualized preview"
    );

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
<!-- tabs -->\n# | 甲标签\n- 甲内容\n\n# | 乙标签\n- 乙内容\n<!-- /tabs -->\n\n\
中间段落一。\n\n\
<!-- fold -->\n## 折叠摘要甲\n\n折叠正文甲\n<!-- /fold -->\n\n\
中间段落二。\n\n\
```rust title=\"first.rs\" {1}\nfn first() {}\n```\n\n\
中间段落三。\n\n\
<!-- tabs -->\n# | 丙标签\n- 丙内容\n<!-- /tabs -->\n\n\
<!-- fold -->\n**折叠摘要乙**\n\n折叠正文乙\n<!-- /fold -->\n\n\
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
    assert_eq!(
        rt.state.session.source(),
        source,
        "rendering never rewrites source"
    );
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
        if let Some(key) = element.key.as_deref()
            && ["tabs-tablist-", "fold-toggle-", "code-block-"]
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

// ---------------------------------------------------------------------------------------------
// Malformed fences, corrupt images and read failures: consolidated fallback coverage.
// ---------------------------------------------------------------------------------------------

fn expect_open_error_banner(rt: &Runtime<State>, file: &str, reason: &str) {
    assert_eq!(
        rt.state.surface.screen(),
        Screen::Library,
        "{file}: stays in library"
    );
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
    for (fixture, fallback_text, needs_code) in [
        ("malformed.md", "未知语言的代码", true),
        ("fold-malformed.md", "没有闭合的折叠块", false),
        ("code-block-malformed.md", "fn broken() {}", true),
    ] {
        open_card(&mut rt, fixture);
        assert_eq!(
            rt.state.surface.screen(),
            Screen::Preview,
            "{fixture}: preview opens"
        );
        assert_eq!(
            rt.state.session.doc().map(|doc| doc.name.as_str()),
            Some(fixture)
        );
        let elements = rt.elements();
        assert!(rt.find("preview-card").is_some(), "{fixture}: preview card");
        let code_cards = elements
            .iter()
            .filter(|element| !element.exiting && element.role == "code")
            .count();
        if needs_code {
            assert!(code_cards >= 1, "{fixture}: fallback code block rendered");
        } else {
            assert_eq!(
                code_cards, 0,
                "{fixture}: malformed comment group stays ordinary Markdown"
            );
        }
        let fallback = text_containing(&elements, fallback_text);
        assert!(
            fallback.role == "text" || fallback.role == "code",
            "{fixture}: fallback visible text"
        );
        assert!(
            a11y_has(&rt, fallback_text),
            "{fixture}: fallback announced in a11y tree"
        );
        assert!(!rt.state.session.source().is_empty());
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
    assert_eq!(
        rt.state.session.doc().map(|doc| doc.name.as_str()),
        Some("坏图.md")
    );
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
    failures.write_bytes("坏编码.md", &[0xff, 0xfe, 0x80, 0x00]);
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
    assert_eq!(rt.state.surface.screen(), Screen::Preview);
    assert_eq!(
        rt.state.session.doc().map(|doc| doc.name.as_str()),
        Some("正常.md")
    );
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
            open_card_scrolling(&mut rt, name);
            let scene = format!("{theme}/{name}");
            assert_eq!(
                rt.state.surface.screen(),
                Screen::Preview,
                "{scene}: preview screen"
            );
            assert_eq!(
                rt.state.session.doc().map(|doc| doc.name.as_str()),
                Some(name.as_str()),
                "{scene}: doc name"
            );
            assert!(rt.find("preview-card").is_some(), "{scene}: preview card");
            let main = rt
                .find_by_role("main", strings::PREVIEW_MAIN)
                .unwrap_or_else(|err| panic!("{scene}: preview main landmark: {err}"));
            assert_eq!(main.key.as_deref(), Some("preview-scroll"));
            assert!(
                rt.find_by_role("button", strings::SOURCE).is_ok(),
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
            assert_eq!(
                rt.state.surface.screen(),
                Screen::Library,
                "{scene}: back to library"
            );
        }
    }
}

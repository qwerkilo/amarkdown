//! Ticket 01 acceptance tests, driven through the project's single test seam: the real Rune app
//! running headlessly (element tree + state in-process, rendered PNG + tree JSON via the binary).

mod common;

use common::*;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use amarkdown::{State, strings};
use rune::{ElementInfo, Runtime};
use rune_json::Value as Json;

const FULL_PAGE_ARGS: [&str; 4] = ["--size", "390x1420", "--scale", "1"];

fn launch() -> Runtime<State> {
    let mut rt = launch_default();
    rt.click_by_role("button", "preview.md");
    pump(&mut rt);
    rt
}

fn rect_contains(outer: [f32; 4], inner: [f32; 4]) -> bool {
    let eps = 0.75;
    inner[0] >= outer[0] - eps
        && inner[1] >= outer[1] - eps
        && inner[0] + inner[2] <= outer[0] + outer[2] + eps
        && inner[1] + inner[3] <= outer[1] + outer[3] + eps
}

// ---------------------------------------------------------------------------------------------
// In-process headless runtime: element tree, state and accessibility.
// ---------------------------------------------------------------------------------------------

#[test]
fn app_opens_fixture_from_local_directory_and_renders_heading_and_topbar() {
    let rt = launch();

    // The document was read from the local fixtures directory on disk.
    let on_disk =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/preview.md"))
            .unwrap();
    assert_eq!(
        rt.state.session.doc().map(|doc| doc.name.as_str()),
        Some("preview.md")
    );
    assert_eq!(rt.state.session.source(), on_disk);
    assert!(rt.state.library.local_root().ends_with("fixtures"));

    // Top bar: back and 大纲 buttons with zh-CN accessible names.
    let back = rt
        .find_by_role("button", strings::BACK)
        .expect("back button by role + name");
    assert!(back.focusable);
    let outline = rt
        .find_by_role("button", strings::OUTLINE)
        .expect("outline button by role + name");
    assert!(outline.focusable);

    // The heading from the fixture is rendered as a real level-1 heading.
    let elements = rt.elements();
    let heading = text_exact(&elements, "山间小记");
    assert_eq!(heading.role, "heading");
    assert_eq!(heading.level, Some(1));
    assert!(rt.find_by_role("heading", "山间小记").is_ok());
}

#[test]
fn preview_renders_commonmark_gfm_and_highlighted_code() {
    let rt = launch();
    let elements = rt.elements();

    // Big bold H1 (30pt / 800) in ink.
    let h1 = text_exact(&elements, "山间小记");
    let h1_style = h1.text_style.as_ref().expect("h1 style");
    assert!(near(h1_style.size, 30.0), "h1 size {}", h1_style.size);
    assert!(
        near(h1_style.weight, 800.0),
        "h1 weight {}",
        h1_style.weight
    );
    assert_eq!(h1.text_color, Some(color("#14201b")));
    assert!(
        h1.rect[2] > 100.0 && h1.rect[3] >= 30.0,
        "h1 has real extent: {:?}",
        h1.rect
    );

    // Paragraph with inline bold: the ** markers are consumed and the word is shown.
    let paragraph = text_containing(&elements, "清晨的雾还没散");
    assert!(paragraph.text.as_deref().unwrap().contains("相机"));
    assert!(!paragraph.text.as_deref().unwrap().contains("**"));
    assert!(paragraph.text.as_deref().unwrap().ends_with("谷底。"));
    let body_style = paragraph.text_style.as_ref().expect("body style");
    assert!(near(body_style.size, 15.0), "body size {}", body_style.size);
    assert!(
        near(body_style.line_height, 26.7),
        "body line height {}",
        body_style.line_height
    );
    assert_eq!(paragraph.text_color, Some(color("#14201b")));

    // Bullet list with three items.
    let list = elements
        .iter()
        .find(|element| element.role == "list")
        .expect("role=list");
    assert!(list.rect[2] > 200.0);
    let item_rows: Vec<&ElementInfo> = elements
        .iter()
        .filter(|element| element.role == "listitem")
        .collect();
    assert_eq!(item_rows.len(), 3, "three list items");
    for item in [
        "三张车票和一张手绘地图",
        "备用电池与充电线",
        "一小袋盐焗花生",
    ] {
        let text = text_exact(&elements, item);
        let row = item_rows
            .iter()
            .find(|row| rect_contains(row.rect, text.rect))
            .unwrap_or_else(|| panic!("list item {item:?} sits inside a listitem row"));
        assert!(
            rect_contains(list.rect, row.rect),
            "list item {item:?} sits inside the list"
        );
    }
    let bullets = elements
        .iter()
        .filter(|element| element.text.as_deref() == Some("•"))
        .count();
    assert_eq!(bullets, 3, "three list bullets");

    // Blockquote: muted text and a deep-green rule bar.
    let quote = elements
        .iter()
        .find(|element| element.role == "blockquote")
        .expect("role=blockquote");
    let quote_text = text_exact(&elements, "山路不赶人，慢慢走就好。");
    assert!(rect_contains(quote.rect, quote_text.rect));
    assert_eq!(quote_text.text_color, Some(color("#69766f")));
    let quote_rule = elements
        .iter()
        .find(|element| {
            element.fill == color("#0e6b4f")
                && rect_contains(quote.rect, element.rect)
                && element.role == "group"
        })
        .expect("accent quote rule");
    assert!(quote_rule.rect[2] >= 2.0 && quote_rule.rect[3] > 20.0);

    // Link paragraph: Markdown link syntax parsed, label text kept.
    let link_para = text_containing(&elements, "参考链接");
    let link_text = link_para.text.as_deref().unwrap();
    assert!(link_text.contains("Rune 框架"), "link text: {link_text}");
    assert!(!link_text.contains("]("), "raw link markup must not leak");

    // GFM table: header columns and three data rows rendered as table roles.
    let table = elements
        .iter()
        .find(|element| element.role == "table")
        .expect("role=table");
    assert!(
        table.rect[2] > 200.0 && table.rect[3] > 100.0,
        "table rect {:?}",
        table.rect
    );
    assert_eq!(
        elements
            .iter()
            .filter(|element| element.role == "columnheader")
            .count(),
        3
    );
    assert_eq!(
        elements
            .iter()
            .filter(|element| element.role == "cell")
            .count(),
        9
    );
    assert_eq!(
        elements
            .iter()
            .filter(|element| element.role == "row")
            .count(),
        4
    );
    for cell in [
        "日期",
        "行程",
        "花费",
        "第一天",
        "进山扎营",
        "120 元",
        "第二天",
        "翻过垭口",
        "80 元",
        "第三天",
        "下山返程",
        "45 元",
    ] {
        let element = text_exact(&elements, cell);
        assert!(
            rect_contains(table.rect, element.rect),
            "{cell} inside table"
        );
    }

    // Fenced Rust code: dark ink-green panel, code ink, language badge, real code text.
    let code_text = elements
        .iter()
        .find(|element| {
            element
                .text
                .as_deref()
                .is_some_and(|text| text.starts_with("fn main() {"))
        })
        .expect("rust code text");
    assert_eq!(code_text.text_color, Some(color("#e6f1ea")));
    let code_panel = elements
        .iter()
        .find(|element| {
            element.role == "code"
                && element.fill == color("#10231c")
                && rect_contains(element.rect, code_text.rect)
        })
        .expect("dark code panel");
    assert!(code_panel.rect[2] > 250.0 && code_panel.rect[3] > 100.0);
    let lang_badge = elements
        .iter()
        .find(|element| {
            element.label.as_deref() == Some("rust") && rect_contains(code_panel.rect, element.rect)
        })
        .expect("language badge");
    assert!(lang_badge.rect[2] > 0.0);

    // H2 headings.
    let h2 = text_exact(&elements, "行程与花费");
    assert_eq!(h2.role, "heading");
    assert_eq!(h2.level, Some(2));
    assert!(near(h2.text_style.as_ref().unwrap().size, 20.0));

    // No raw Markdown syntax leaks into visible text other than code content.
    for element in elements.iter().filter(|element| element.role == "text") {
        if let Some(text) = element.text.as_deref() {
            assert!(!text.contains("```"), "leaked fence in {text:?}");
            assert!(!text.contains("**"), "leaked bold markup in {text:?}");
            assert!(!text.contains("]("), "leaked link/image markup in {text:?}");
        }
    }
}

#[test]
fn preview_renders_builtin_diff_and_mermaid_fences() {
    let rt = launch();
    let elements = rt.elements();

    // Built-in diff fence: dark code panel with removed/added line tints and diff ink.
    let removed = text_exact(&elements, "- tent: 1.2 kg");
    let added = text_exact(&elements, "+ tent: 0.9 kg");
    let added_more = text_exact(&elements, "+ stakes: 4");
    for line in [removed, added, added_more] {
        assert_eq!(
            line.text_color,
            Some(color("#e6f1ea")),
            "diff ink for {:?}",
            line.text
        );
    }
    let removed_row = elements
        .iter()
        .find(|element| {
            element.fill == color("#3a2320") && rect_contains(element.rect, removed.rect)
        })
        .expect("removed line row tint #3a2320");
    assert!(removed_row.rect[2] > 250.0);
    for line in [added, added_more] {
        let row = elements
            .iter()
            .find(|element| {
                element.fill == color("#1c3d30") && rect_contains(element.rect, line.rect)
            })
            .unwrap_or_else(|| panic!("added line row tint #1c3d30 for {:?}", line.text));
        assert!(row.rect[2] > 250.0);
    }
    let diff_panel = elements
        .iter()
        .find(|element| {
            element.role == "code"
                && element.fill == color("#10231c")
                && rect_contains(element.rect, removed.rect)
        })
        .expect("diff sits in a dark code panel");
    assert!(diff_panel.rect[3] > 60.0);

    // Built-in Mermaid diagram fence: rendered as a flowchart card, not fallback source code.
    let figure = elements
        .iter()
        .find(|element| element.role == "figure" && element.label.as_deref() == Some("Flowchart"))
        .expect("mermaid flowchart figure");
    assert!(
        figure.rect[2] > 250.0 && figure.rect[3] > 40.0,
        "diagram rect {:?}",
        figure.rect
    );
    for node in ["山路", "垭口", "营地"] {
        let label = text_exact(&elements, node);
        assert!(
            rect_contains(figure.rect, label.rect),
            "diagram node {node} inside figure"
        );
        assert!(label.rect[2] > 0.0 && label.rect[3] > 0.0);
    }
    assert!(
        elements
            .iter()
            .filter(|element| element
                .key
                .as_deref()
                .is_some_and(|key| key.starts_with("n:")))
            .count()
            >= 6
    );
    for element in &elements {
        if let Some(text) = element.text.as_deref() {
            assert!(
                !text.contains("graph LR"),
                "mermaid source leaked as text: {text:?}"
            );
            assert!(
                !text.contains("-->"),
                "mermaid edges leaked as text: {text:?}"
            );
        }
    }
}

#[test]
fn preview_renders_embedded_image_and_placeholders_for_missing_or_corrupt_images() {
    let rt = launch();
    let elements = rt.elements();

    // Embedded data-URL PNG decodes and fills the content width of the paper card, framed
    // with a 20pt radius and 1pt Study hairline border (photos are never natural-size tiny).
    let card = by_key(&elements, "preview-card");
    let picture = elements
        .iter()
        .find(|element| element.role == "image" && element.label.as_deref() == Some("营地示意"))
        .expect("embedded picture element");
    assert!(
        picture.rect[2] > 300.0 && picture.rect[2] <= card.rect[2] - 30.0,
        "picture spans the card content width: {:?} in card {:?}",
        picture.rect,
        card.rect
    );
    assert!(
        near(picture.rect[2] / picture.rect[3], 280.0 / 160.0),
        "picture keeps its 280x160 aspect ratio: {:?}",
        picture.rect
    );
    assert_eq!(picture.radius, 20.0, "image full-width 20pt radius");
    assert_eq!(
        picture.border_color,
        Some(color("#dde4dc")),
        "light image hairline border uses the palette border token"
    );
    // A decoded picture has no placeholder alt-text child; a broken one does.
    assert!(
        !has_text(&elements, "营地示意"),
        "decoded image must not show its alt-text placeholder"
    );

    // Missing external image and corrupt data URL both fall back to alt-text placeholders.
    for alt in ["丢失的风景", "损坏的图片"] {
        let placeholder = elements
            .iter()
            .find(|element| element.role == "image" && element.label.as_deref() == Some(alt))
            .unwrap_or_else(|| panic!("placeholder element for {alt}"));
        assert!(
            placeholder.rect[2] > 20.0 && placeholder.rect[3] < 40.0,
            "{alt} placeholder rect {:?}",
            placeholder.rect
        );
        let alt_text = elements
            .iter()
            .find(|element| element.text.as_deref() == Some(alt))
            .unwrap_or_else(|| panic!("placeholder alt text for {alt}"));
        assert!(
            rect_contains(placeholder.rect, alt_text.rect),
            "{alt} alt text inside placeholder row"
        );
    }
}

#[test]
fn preview_meta_row_shows_category_subinfo_and_autosave_status() {
    let rt = launch();
    let elements = rt.elements();
    let source_len = fixture_text("preview.md").len();
    let meta = by_key(&elements, "preview-meta");
    let pill = by_key(&elements, "preview-category-pill");
    assert_eq!(
        pill.fill,
        color("#e1eee7"),
        "category pill uses the accent surface token"
    );
    let category = by_key(&elements, "preview-category-text");
    assert_eq!(
        category.text.as_deref(),
        Some(strings::ROOT_GROUP),
        "fixture at the notes root is classified as 根目录"
    );
    assert_eq!(category.text_color, Some(color("#0e6b4f")));
    let sub = text_containing(&elements, "preview.md · ");
    let expected_meta = format!(
        "preview.md · {} · {}",
        strings::size_label(source_len as u64),
        strings::word_count(244)
    );
    assert_eq!(
        sub.text.as_deref(),
        Some(expected_meta.as_str()),
        "sub-info shows the real path/name, document size and exact word count"
    );
    assert_eq!(sub.text_color, Some(color("#69766f")));

    let status = by_key(&elements, "save-status");
    assert_eq!(status.label.as_deref(), Some(strings::SAVED));
    assert!(
        pill.rect[0] >= meta.rect[0] - 1.0 && sub.rect[0] > pill.rect[0] + pill.rect[2] - 1.0,
        "pill then sub-info laid out left to right"
    );
    let status_right = status.rect[0] + status.rect[2];
    let meta_right = meta.rect[0] + meta.rect[2];
    assert!(
        (meta_right - status_right).abs() < 2.0,
        "autosave status is right-aligned in the meta row: status={:?} meta={:?}",
        status.rect,
        meta.rect
    );
}

#[test]
fn preview_uses_study_light_palette_and_shape_tokens() {
    let rt = launch();
    let elements = rt.elements();

    // Sage-grey canvas, white paper card with hairline border.
    let app = by_key(&elements, "app");
    assert_eq!(app.fill, color("#edf0eb"), "canvas fill");
    let card = by_key(&elements, "preview-card");
    assert_eq!(card.fill, color("#fbfcf9"), "paper fill");
    assert_eq!(
        card.border_color,
        Some(color("#dde4dc")),
        "hairline card border"
    );
    assert!(card.radius >= 14.0, "rounded card radius {}", card.radius);
    assert!(
        card.rect[2] >= 340.0 && card.rect[3] > 1000.0,
        "card spans the read column"
    );

    // Round top-bar controls: paper circles with hairline border.
    for name in [strings::BACK, strings::READING, strings::OUTLINE] {
        let button = rt
            .find_by_role("button", name)
            .unwrap_or_else(|err| panic!("round top-bar button {name}: {err}"));
        assert_eq!(button.fill, color("#fbfcf9"));
        assert_eq!(button.border_color, Some(color("#dde4dc")));
        assert!(
            near(button.rect[2], 38.0) && near(button.rect[3], 38.0),
            "{name} size {:?}",
            button.rect
        );
        assert!(
            button.radius >= 19.0,
            "{name} pill radius {}",
            button.radius
        );
    }

    // Body ink, muted secondary text, single deep-green accent.
    let paragraph = text_containing(&elements, "清晨的雾还没散");
    assert_eq!(paragraph.text_color, Some(color("#14201b")));
    let quote = text_exact(&elements, "山路不赶人，慢慢走就好。");
    assert_eq!(quote.text_color, Some(color("#69766f")));

    // Dark ink-green code panel and diff tints.
    let code_text = elements
        .iter()
        .find(|element| {
            element
                .text
                .as_deref()
                .is_some_and(|text| text.starts_with("fn main() {"))
        })
        .expect("rust code");
    assert_eq!(code_text.text_color, Some(color("#e6f1ea")));
    let panels: Vec<&ElementInfo> = elements
        .iter()
        .filter(|element| element.role == "code" && element.fill == color("#10231c"))
        .collect();
    assert_eq!(
        panels.len(),
        2,
        "rust code panel and diff panel use #10231c"
    );
    assert!(
        elements
            .iter()
            .any(|element| element.fill == color("#1c3d30")),
        "added / highlight line #1c3d30"
    );
    assert!(
        elements
            .iter()
            .any(|element| element.fill == color("#3a2320")),
        "removed diff line tint"
    );

    // Table frame uses the hairline border token.
    let table = elements
        .iter()
        .find(|element| element.role == "table")
        .expect("table");
    assert!(
        table.rect[0] >= card.rect[0]
            && table.rect[0] + table.rect[2] <= card.rect[0] + card.rect[2]
    );
}

#[test]
fn ui_copy_is_zh_cn_centralized_and_controls_have_accessible_names() {
    // zh-CN strings live in the central catalogue.
    assert_eq!(strings::LANG, "zh-Hans-CN");
    assert_eq!(strings::BACK, "返回");
    assert_eq!(strings::NEW, "新建");
    assert_eq!(strings::OUTLINE, "大纲");
    assert_eq!(strings::DOC_NAV, "文档工具栏");

    let rt = launch();

    // Icon-only controls expose role + accessible name (and are keyboard reachable).
    let back = rt.find_by_role("button", "返回").expect("back button");
    assert_eq!(back.role, "button");
    assert!(back.focusable);
    assert_eq!(back.label.as_deref(), Some("返回"));
    assert_eq!(back.accessible_name.as_deref(), Some("返回"));

    let reading = rt.find_by_role("button", "阅读").expect("reading button");
    assert_eq!(reading.role, "button");
    assert!(reading.focusable);
    assert_eq!(reading.label.as_deref(), Some("阅读"));
    assert_eq!(reading.accessible_name.as_deref(), Some("阅读"));

    let outline = rt.find_by_role("button", "大纲").expect("outline button");
    assert_eq!(outline.role, "button");
    assert!(outline.focusable);
    assert_eq!(outline.label.as_deref(), Some("大纲"));

    // Landmarks and preview content appear in the accessibility tree.
    assert!(
        rt.find_by_role("navigation", "文档工具栏").is_ok(),
        "top bar navigation landmark"
    );
    assert!(rt.find("preview-scroll").is_some(), "main scroll region");
    let a11y = rt.accessibility_json().to_string();
    for expected in [
        "返回",
        "阅读",
        "大纲",
        "文档工具栏",
        "山间小记",
        "Rune 框架",
        "营地示意",
        "丢失的风景",
        "损坏的图片",
    ] {
        assert!(
            a11y.contains(expected),
            "accessibility tree missing {expected:?}"
        );
    }
}

#[test]
fn preview_text_is_selectable_in_reading_mode() {
    let mut rt = launch();
    tap_button(&mut rt, strings::READING);
    assert!(
        rt.find_by_role("button", strings::READING_EXIT).is_ok(),
        "reading mode is active"
    );
    let paragraph = text_containing(&rt.elements(), "清晨的雾还没散").clone();
    let (x0, y0) = (paragraph.rect[0] + 2.0, paragraph.rect[1] + 10.0);
    let (x1, y1) = (
        paragraph.rect[0] + 100.0,
        paragraph.rect[1] + paragraph.rect[3] - 8.0,
    );

    // Rune shows an I-beam over selectable preview text and drags a text selection across it.
    rt.pointer_move(x0, y0);
    rt.frame(1.0 / 60.0);
    assert_eq!(
        rt.cursor(),
        rune::Cursor::Text,
        "I-beam cursor over preview text"
    );
    rt.pointer_down(x0, y0);
    rt.frame(1.0 / 60.0);
    for step in 1..=6 {
        let f = step as f32 / 6.0;
        rt.pointer_move(x0 + (x1 - x0) * f, y0 + (y1 - y0) * f);
        rt.frame(1.0 / 60.0);
    }
    rt.pointer_up(x1, y1);
    rt.frame(1.0 / 60.0);

    let selected = rt.selected_text().expect("dragging selects preview text");
    assert!(
        selected.contains("清晨"),
        "selected preview text: {selected:?}"
    );
}

// ---------------------------------------------------------------------------------------------
// Binary headless CLI: PNG + element tree JSON + local-directory override.
// ---------------------------------------------------------------------------------------------

struct CliOutput {
    dir: PathBuf,
    png: PathBuf,
    tree: Json,
}

impl Drop for CliOutput {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn run_cli(tag: &str, args: &[&str], envs: &[(&str, &str)]) -> CliOutput {
    let dir = std::env::temp_dir().join(format!("amarkdown-headless-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp dir for headless run");
    let png = dir.join("preview.png");
    let tree_path = dir.join("tree.json");

    let mut command = Command::new(env!("CARGO_BIN_EXE_amarkdown"));
    command
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("AMARKDOWN_ROOT")
        .env_remove(amarkdown::app::THEME_PRESET_ENV)
        .env_remove("AMARKDOWN_OPEN");
    command
        .arg("--snap")
        .arg(&png)
        .arg("--tree")
        .arg(&tree_path)
        .arg("--theme")
        .arg("light")
        .args(args);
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

    let tree_text = std::fs::read_to_string(&tree_path).expect("headless --tree writes tree.json");
    let tree: Json = rune_json::parse_owned(&tree_text).expect("tree.json is valid JSON");
    CliOutput { dir, png, tree }
}

fn png_dimensions(path: &Path) -> (u32, u32) {
    let bytes = std::fs::read(path).expect("PNG file readable");
    assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n", "PNG signature");
    assert_eq!(&bytes[12..16], b"IHDR", "PNG starts with IHDR");
    let width = u32::from_be_bytes(bytes[16..20].try_into().unwrap());
    let height = u32::from_be_bytes(bytes[20..24].try_into().unwrap());
    (width, height)
}

fn rgb(hex_color: &str) -> [u8; 3] {
    let h = hex_color.trim_start_matches('#');
    [
        u8::from_str_radix(&h[0..2], 16).unwrap(),
        u8::from_str_radix(&h[2..4], 16).unwrap(),
        u8::from_str_radix(&h[4..6], 16).unwrap(),
    ]
}

fn count_rgb(rgba: &[u8], target: [u8; 3]) -> usize {
    rgba.as_chunks::<4>()
        .0
        .iter()
        .filter(|pixel| pixel[..3] == target[..])
        .count()
}

fn json_num(value: &Json) -> Option<f64> {
    match value {
        Json::Int(n) => Some(*n as f64),
        Json::Uint(n) => Some(*n as f64),
        Json::Float(n) => Some(*n),
        _ => None,
    }
}

fn j_text(element: &Json) -> Option<&str> {
    element.get("text").and_then(Json::as_str)
}

fn j_label(element: &Json) -> Option<&str> {
    element.get("label").and_then(Json::as_str)
}

fn j_role(element: &Json) -> &str {
    element.get("role").and_then(Json::as_str).unwrap_or("")
}

fn j_style(element: &Json, field: &str) -> Option<f64> {
    element
        .get("textStyle")
        .and_then(|style| style.get(field))
        .and_then(json_num)
}

fn tree_rect(element: &Json) -> [f64; 4] {
    let rect = element
        .get("rect")
        .and_then(Json::as_array)
        .expect("element rect");
    assert!(rect.len() == 4, "rect has four numbers");
    [
        json_num(&rect[0]).unwrap(),
        json_num(&rect[1]).unwrap(),
        json_num(&rect[2]).unwrap(),
        json_num(&rect[3]).unwrap(),
    ]
}

fn count_rgb_in_rect(
    rgba: &[u8],
    width: u32,
    height: u32,
    rect: [f64; 4],
    target: [u8; 3],
) -> usize {
    let x0 = rect[0].floor().max(0.0) as usize;
    let y0 = rect[1].floor().max(0.0) as usize;
    let x1 = ((rect[0] + rect[2]).ceil().max(0.0) as usize).min(width as usize);
    let y1 = ((rect[1] + rect[3]).ceil().max(0.0) as usize).min(height as usize);
    let mut count = 0;
    for y in y0..y1 {
        for x in x0..x1 {
            let i = (y * width as usize + x) * 4;
            if rgba[i..i + 3] == target {
                count += 1;
            }
        }
    }
    count
}

fn pixel_at(rgba: &[u8], width: u32, x: u32, y: u32) -> [u8; 4] {
    let i = ((y * width + x) * 4) as usize;
    [rgba[i], rgba[i + 1], rgba[i + 2], rgba[i + 3]]
}

#[test]
fn headless_cli_renders_element_tree_and_png_covering_every_fixture_block() {
    let run = run_cli(
        "fixture",
        &FULL_PAGE_ARGS,
        &[("AMARKDOWN_OPEN", "preview.md")],
    );

    // PNG: 390x1420 RGBA snapshot at scale 1.
    let (width, height) = png_dimensions(&run.png);
    assert_eq!((width, height), (390, 1420), "snapshot PNG dimensions");
    let (decoded_w, decoded_h, rgba) = png_rgba(&run.png);
    assert_eq!((decoded_w, decoded_h), (width, height));

    // Element tree JSON: every fixture block and control is present.
    assert_eq!(
        run.tree.get("title").and_then(Json::as_str),
        Some("AMarkdown")
    );
    let elements = tree_elements(&run.tree);
    let all_text = elements
        .iter()
        .filter_map(|e| j_text(e))
        .collect::<Vec<_>>()
        .join("\n");
    for expected in [
        "山间小记",
        "清晨的雾还没散",
        "相机",
        "三张车票和一张手绘地图",
        "山路不赶人",
        "Rune 框架",
        "行程与花费",
        "第一天",
        "进山扎营",
        "120 元",
        "日出前的代码",
        "fn main()",
        "- tent: 1.2 kg",
        "+ tent: 0.9 kg",
        "山路",
        "垭口",
        "营地",
        "丢失的风景",
        "损坏的图片",
    ] {
        assert!(
            all_text.contains(expected),
            "tree JSON text missing {expected:?}"
        );
    }
    for expected in [
        "返回",
        "阅读",
        "大纲",
        "文档工具栏",
        "rust",
        "Flowchart",
        "营地示意",
    ] {
        let found = elements
            .iter()
            .any(|e| j_label(e) == Some(expected) || j_text(e) == Some(expected));
        assert!(found, "tree JSON element missing label/text {expected:?}");
    }
    assert!(
        elements
            .iter()
            .any(|e| j_role(e) == "button"
                && e.get("key").and_then(Json::as_str) == Some("nav-back"))
    );
    assert!(
        elements
            .iter()
            .any(|e| j_role(e) == "button" && j_label(e) == Some(strings::OUTLINE)),
        "tree JSON has the named 大纲 button"
    );
    let h1 = elements
        .iter()
        .find(|e| j_text(e) == Some("山间小记"))
        .expect("h1 in tree");
    assert_eq!(j_role(h1), "heading");
    assert_eq!(j_style(h1, "size"), Some(30.0));
    assert_eq!(j_style(h1, "weight"), Some(800.0));

    // PNG pixels: the Study light palette is what was actually drawn.
    let paper = rgb("#fbfcf9");
    let paper_px = count_rgb(&rgba, paper);
    let canvas_px = count_rgb(&rgba, rgb("#edf0eb"));
    let code_bg_px = count_rgb(&rgba, rgb("#10231c"));
    let code_hl_px = count_rgb(&rgba, rgb("#1c3d30"));
    let diff_removed_px = count_rgb(&rgba, rgb("#3a2320"));
    let border_px = count_rgb(&rgba, rgb("#dde4dc"));
    let accent_px = count_rgb(&rgba, rgb("#0e6b4f"));
    assert!(canvas_px > 70_000, "canvas #edf0eb pixels: {canvas_px}");
    assert!(paper_px > 200_000, "paper #fbfcf9 pixels: {paper_px}");
    assert!(code_bg_px > 40_000, "code bg #10231c pixels: {code_bg_px}");
    assert!(code_hl_px > 8_000, "highlight #1c3d30 pixels: {code_hl_px}");
    assert!(
        diff_removed_px > 3_000,
        "removed diff tint pixels: {diff_removed_px}"
    );
    assert!(
        border_px > 3_000,
        "hairline border #dde4dc pixels: {border_px}"
    );
    assert!(accent_px > 70, "accent #0e6b4f pixels: {accent_px}");

    // Canvas outside the card, paper inside the card's gutter.
    assert_eq!(pixel_at(&rgba, width, 5, 300)[..3], rgb("#edf0eb")[..]);
    assert_eq!(pixel_at(&rgba, width, 25, 300)[..3], paper[..]);

    // Link inside its paragraph rect is drawn in the accent colour (plus underline).
    let link_para = elements
        .iter()
        .find(|e| j_text(e).is_some_and(|t| t.contains("Rune 框架")))
        .expect("link paragraph in tree");
    let link_accent_px =
        count_rgb_in_rect(&rgba, width, height, tree_rect(link_para), rgb("#0e6b4f"));
    assert!(
        link_accent_px >= 16,
        "accent pixels in link paragraph: {link_accent_px}"
    );

    // Syntax highlighting: coloured token pixels inside the Rust code text rect.
    let code_text = elements
        .iter()
        .find(|e| j_text(e).is_some_and(|t| t.starts_with("fn main() {")))
        .expect("rust code text in tree");
    assert_eq!(
        code_text.get("color").and_then(Json::as_str),
        Some("#e6f1eaff")
    );
    let code_rect = tree_rect(code_text);
    let mut colorful_pixels = 0usize;
    let mut colorful_histogram: HashMap<[u8; 3], usize> = HashMap::new();
    let x0 = code_rect[0].floor() as usize;
    let y0 = code_rect[1].floor() as usize;
    let x1 = ((code_rect[0] + code_rect[2]).ceil() as usize).min(width as usize);
    let y1 = ((code_rect[1] + code_rect[3]).ceil() as usize).min(height as usize);
    for y in y0..y1 {
        for x in x0..x1 {
            let i = (y * width as usize + x) * 4;
            let (r, g, b) = (rgba[i], rgba[i + 1], rgba[i + 2]);
            let spread = r.max(g).max(b) - r.min(g).min(b);
            if spread >= 24 {
                colorful_pixels += 1;
                *colorful_histogram.entry([r, g, b]).or_default() += 1;
            }
        }
    }
    assert!(
        colorful_pixels >= 400,
        "coloured syntax-highlight pixels in code block: {colorful_pixels}"
    );
    let token_colours = colorful_histogram
        .values()
        .filter(|count| **count >= 10)
        .count();
    assert!(
        token_colours >= 5,
        "distinct syntax token colours: {token_colours}"
    );

    // Embedded image: the campsite illustration's own pixels were rasterised at its rect.
    let picture = elements
        .iter()
        .find(|e| j_role(e) == "image" && j_label(e) == Some("营地示意"))
        .expect("picture in tree");
    let picture_rect = tree_rect(picture);
    assert!(
        count_rgb_in_rect(&rgba, width, height, picture_rect, rgb("#d9a441")) > 500,
        "sun pixels inside picture"
    );
    assert!(
        count_rgb_in_rect(&rgba, width, height, picture_rect, rgb("#c56b45")) > 1_500,
        "tent pixels inside picture"
    );
    assert!(
        count_rgb_in_rect(&rgba, width, height, picture_rect, rgb("#eae0cb")) > 20_000,
        "sky pixels inside picture"
    );
}

#[test]
fn amarkdown_root_env_loads_another_local_directory_and_bold_renders_heavier() {
    // A temp notes root with its own preview.md.
    let root = std::env::temp_dir().join(format!("amarkdown-headless-root-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("temp notes root");
    std::fs::write(
        root.join("preview.md"),
        "# 本地笔记\n\n这是来自另一个本地目录的文档。\n\nPlain sample text\n\n**Bold sample text**\n",
    )
    .expect("write temp preview.md");
    let root_str = root.to_str().expect("utf-8 temp path");

    let run = run_cli(
        "override",
        &["--size", "390x520", "--scale", "1"],
        &[
            ("AMARKDOWN_ROOT", root_str),
            ("AMARKDOWN_OPEN", "preview.md"),
        ],
    );
    let elements = tree_elements(&run.tree);
    let all_text = elements
        .iter()
        .filter_map(|e| j_text(e))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(all_text.contains("本地笔记"));
    assert!(all_text.contains("这是来自另一个本地目录的文档。"));
    assert!(
        !all_text.contains("山间小记"),
        "default fixture must not leak when AMARKDOWN_ROOT is set"
    );
    assert!(!all_text.contains("**Bold"), "bold markers are consumed");

    // Bold renders visibly heavier than regular text in the rendered PNG.
    let (width, height, rgba) = png_rgba(&run.png);
    let paper = rgb("#fbfcf9");
    let ink_pixels_in = |text: &str| -> usize {
        let element = elements
            .iter()
            .find(|e| j_text(e) == Some(text))
            .unwrap_or_else(|| panic!("tree text {text:?}"));
        let rect = tree_rect(element);
        let x0 = rect[0].floor() as usize;
        let y0 = rect[1].floor() as usize;
        let x1 = ((rect[0] + rect[2]).ceil() as usize).min(width as usize);
        let y1 = ((rect[1] + rect[3]).ceil() as usize).min(height as usize);
        let mut ink = 0usize;
        for y in y0..y1 {
            for x in x0..x1 {
                let i = (y * width as usize + x) * 4;
                if rgba[i..i + 3] != paper[..] {
                    ink += 1;
                }
            }
        }
        ink
    };
    let plain_ink = ink_pixels_in("Plain sample text");
    let bold_ink = ink_pixels_in("Bold sample text");
    assert!(plain_ink > 100, "plain text draws ink: {plain_ink}");
    assert!(
        bold_ink > plain_ink,
        "bold text draws more ink ({bold_ink}) than plain text ({plain_ink})"
    );

    let _ = std::fs::remove_dir_all(&root);
}

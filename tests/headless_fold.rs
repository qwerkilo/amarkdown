//! Ticket 06 acceptance tests, driven through the project's single test seam: the real Rune app
//! running headlessly (element tree, state, accessibility tree, PNG + tree JSON via the binary).

mod common;

use common::*;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

use amarkdown::{State, strings};
use rune::{ElementInfo, Runtime};
use rune_json::Value as Json;

/// Launches the real app on the repository's fixtures directory and opens one fixture card.
fn open_fixture(name: &str) -> Runtime<State> {
    let mut rt = launch_default();
    rt.click_by_role("button", name);
    pump(&mut rt);
    rt
}

/// Launches the real app on a temp notes root and opens one note.
fn open_in(root: &Path, name: &str) -> Runtime<State> {
    let mut rt = launch_in(root);
    rt.click_by_role("button", name);
    pump(&mut rt);
    rt
}

const FIRST_FOLD_SUMMARY: &str =
    "山里夜里只有 8℃，多带一件抓绒；营地 17:30 后停止入场，晚到请提前电话报备。";

// ---------------------------------------------------------------------------------------------
// 书房 C styling and accessibility contract for the collapsed and expanded states.
// ---------------------------------------------------------------------------------------------

// ---------------------------------------------------------------------------------------------
// Binary headless CLI: PNG pixels + element tree JSON for collapsed, expanded, collapsed-again.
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
    let dir = std::env::temp_dir().join(format!(
        "amarkdown-fold-cli-{tag}-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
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

fn png_rgba(path: &Path) -> (u32, u32, Vec<u8>) {
    let bytes = std::fs::read(path).expect("PNG file readable");
    assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n", "PNG signature");
    let cache = rune::ImageCache::new(Arc::new(|| {}));
    let image = cache.load(bytes);
    let [width, height] = match image.wait() {
        Ok(size) => size,
        Err(_) => panic!("Rune's image decoder rejected the snapshot PNG"),
    };
    let (decoded_w, decoded_h, rgba) = image
        .pixels()
        .to_rgba()
        .expect("decoded PNG pixels readable as RGBA");
    assert_eq!((decoded_w, decoded_h), (width, height));
    assert_eq!(rgba.len(), (width as usize) * (height as usize) * 4);
    (width, height, rgba)
}

fn rgb(hex_color: &str) -> [u8; 3] {
    let h = hex_color.trim_start_matches('#');
    [
        u8::from_str_radix(&h[0..2], 16).unwrap(),
        u8::from_str_radix(&h[2..4], 16).unwrap(),
        u8::from_str_radix(&h[4..6], 16).unwrap(),
    ]
}

fn tree_elements(tree: &Json) -> &[Json] {
    tree.get("elements")
        .and_then(Json::as_array)
        .expect("tree.json elements array")
}

fn j_rect(element: &Json) -> [f64; 4] {
    let rect = element
        .get("rect")
        .and_then(Json::as_array)
        .expect("element rect");
    assert_eq!(rect.len(), 4);
    let num = |v: &Json| match v {
        Json::Int(n) => *n as f64,
        Json::Uint(n) => *n as f64,
        Json::Float(n) => *n,
        other => panic!("rect number, got {other:?}"),
    };
    [num(&rect[0]), num(&rect[1]), num(&rect[2]), num(&rect[3])]
}

fn j_by_key<'a>(elements: &'a [Json], key: &str) -> &'a Json {
    elements
        .iter()
        .find(|element| element.get("key").and_then(Json::as_str) == Some(key))
        .unwrap_or_else(|| panic!("no element with key {key:?} in tree"))
}

fn j_opt<'a>(elements: &'a [Json], key: &str) -> Option<&'a Json> {
    elements
        .iter()
        .find(|element| element.get("key").and_then(Json::as_str) == Some(key))
}

fn j_str<'a>(element: &'a Json, field: &str) -> Option<&'a str> {
    element.get(field).and_then(Json::as_str)
}

fn j_bool(element: &Json, field: &str) -> Option<bool> {
    element.get(field).and_then(Json::as_bool)
}

fn all_tree_text(elements: &[Json]) -> String {
    elements
        .iter()
        .filter_map(|element| j_str(element, "text"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn count_matching_in_rect(
    rgba: &[u8],
    width: u32,
    height: u32,
    rect: [f64; 4],
    pred: impl Fn(u8, u8, u8) -> bool,
) -> usize {
    let x0 = rect[0].floor().max(0.0) as usize;
    let y0 = rect[1].floor().max(0.0) as usize;
    let x1 = ((rect[0] + rect[2]).ceil().max(0.0) as usize).min(width as usize);
    let y1 = ((rect[1] + rect[3]).ceil().max(0.0) as usize).min(height as usize);
    let mut count = 0;
    for y in y0..y1 {
        for x in x0..x1 {
            let i = (y * width as usize + x) * 4;
            if pred(rgba[i], rgba[i + 1], rgba[i + 2]) {
                count += 1;
            }
        }
    }
    count
}

fn count_rgb_in_rect(
    rgba: &[u8],
    width: u32,
    height: u32,
    rect: [f64; 4],
    target: [u8; 3],
) -> usize {
    count_matching_in_rect(rgba, width, height, rect, |r, g, b| [r, g, b] == target)
}

/// Bounding box `[w, h]` of accent-ink pixels (including anti-aliased blends) inside `rect`.
fn accent_ink_bounds(rgba: &[u8], width: u32, height: u32, rect: [f64; 4]) -> Option<[usize; 2]> {
    let x0 = rect[0].floor().max(0.0) as usize;
    let y0 = rect[1].floor().max(0.0) as usize;
    let x1 = ((rect[0] + rect[2]).ceil().max(0.0) as usize).min(width as usize);
    let y1 = ((rect[1] + rect[3]).ceil().max(0.0) as usize).min(height as usize);
    let mut min_x = usize::MAX;
    let mut max_x = 0usize;
    let mut min_y = usize::MAX;
    let mut max_y = 0usize;
    for y in y0..y1 {
        for x in x0..x1 {
            let i = (y * width as usize + x) * 4;
            let (r, g, b) = (rgba[i], rgba[i + 1], rgba[i + 2]);
            // Accent #0e6b4f blended onto the #e1eee7 icon square.
            let is_ink = (g as i32) > (r as i32) + 25 && (g as i32) > (b as i32) + 10 && r < 190;
            if is_ink {
                min_x = min_x.min(x);
                max_x = max_x.max(x);
                min_y = min_y.min(y);
                max_y = max_y.max(y);
            }
        }
    }
    (min_x != usize::MAX).then_some([max_x - min_x + 1, max_y - min_y + 1])
}

fn tree_a11y(tree: &Json) -> &Json {
    tree.get("accessibility")
        .expect("tree.json accessibility tree")
}

fn a11y_node<'a>(node: &'a Json, key: &str) -> Option<&'a Json> {
    if node.get("key").and_then(Json::as_str) == Some(key) {
        return Some(node);
    }
    for child in node
        .get("children")
        .and_then(Json::as_array)
        .into_iter()
        .flatten()
    {
        if let Some(found) = a11y_node(child, key) {
            return Some(found);
        }
    }
    None
}

fn a11y_states(node: &Json) -> Vec<&str> {
    node.get("states")
        .and_then(Json::as_array)
        .map(|states| states.iter().filter_map(Json::as_str).collect())
        .unwrap_or_default()
}

fn a11y_actions(node: &Json) -> Vec<&str> {
    node.get("actions")
        .and_then(Json::as_array)
        .map(|actions| actions.iter().filter_map(Json::as_str).collect())
        .unwrap_or_default()
}

// ---------------------------------------------------------------------------------------------
// Upstream fold grammar: comment delimiters, ATX/bold summaries, default open state, fallback.
// ---------------------------------------------------------------------------------------------

#[test]
fn fold_collapsed_default_and_fold_open_expanded_render_summary_and_body() {
    let rt = open_fixture("fold.md");
    let elements = rt.elements();

    // Standard Markdown around the fold groups renders unchanged.
    let h1 = text_exact(&elements, "山里夜话");
    assert_eq!(h1.role, "heading");
    assert_eq!(h1.level, Some(1));
    assert!(has_text(&elements, "出发前的提醒，写在折叠块里。"));
    assert!(has_text(&elements, "中间段落：折叠块之外的标准 Markdown。"));
    assert!(has_text(&elements, "结尾段落。"));

    // `<!-- fold -->` collapses by default; `<!-- fold open -->` (bold summary) is expanded.
    let toggle0 = by_key(&elements, "fold-toggle-0");
    assert_eq!(toggle0.role, "button");
    assert_eq!(toggle0.label.as_deref(), Some(FIRST_FOLD_SUMMARY));
    assert_eq!(toggle0.help.as_deref(), Some(strings::FOLD_TOGGLE_HELP));
    assert_eq!(toggle0.expanded, Some(false), "collapsed by default");
    assert!(toggle0.focusable, "fold toggle is keyboard focusable");
    let toggle1 = by_key(&elements, "fold-toggle-1");
    assert_eq!(toggle1.role, "button");
    assert_eq!(toggle1.label.as_deref(), Some("第二段折叠内容的首行。"));
    assert_eq!(toggle1.expanded, Some(true), "fold open starts expanded");
    assert!(!rt.state.index.blocks.fold_expanded(0));
    assert!(rt.state.index.blocks.fold_expanded(1));

    // ATX summary is overlong: deterministic ellipsis + Rune single-line truncation.
    let summary0 = by_key(&elements, "fold-summary-0");
    let text0 = summary0.text.as_deref().expect("summary text");
    assert!(text0.starts_with("山里夜里只有 8℃"));
    assert!(
        text0.ends_with('…'),
        "overlong summary ends with ellipsis: {text0:?}"
    );
    assert!(summary0.truncate, "summary uses Rune truncate()");
    assert!(
        summary0.text_cut,
        "Rune actually clipped the summary to one line"
    );
    assert!(!summary0.wrap, "summary stays on one line");
    assert_eq!(summary0.text_color, Some(color("#14201b")));

    // Bold summary shows its inner text, wrappers stripped, no ellipsis.
    let summary1 = by_key(&elements, "fold-summary-1");
    assert_eq!(
        summary1.text.as_deref(),
        Some("第二段折叠内容的首行。"),
        "bold wrappers are stripped from the summary"
    );
    assert!(summary1.truncate);
    assert!(!summary1.wrap);

    // Collapsed first body is not mounted; the `fold open` second body is.
    assert!(rt.find("fold-body-0").is_none());
    assert!(rt.find("fold-body-1").is_some());
    for hidden in [
        "带一件抓绒",
        "头灯备用电池",
        "营地规则",
        "22:00 后保持安静",
        "垃圾全部带走",
    ] {
        assert!(
            !has_text(&elements, hidden),
            "collapsed fold body content is hidden: {hidden:?}"
        );
    }
    assert!(rt.find_by_role("heading", "营地规则").is_err());
    assert!(has_text(&elements, "这里还有更多说明，展开后才可见。"));
    let placeholder = elements
        .iter()
        .find(|element| {
            element.role == "image" && element.label.as_deref() == Some("丢失的折叠图片")
        })
        .expect("missing image placeholder in default-open fold body");
    assert!(placeholder.rect[2] > 20.0);
    assert!(has_text(&elements, "丢失的折叠图片"));

    // Source is read verbatim and never rewritten.
    assert_eq!(rt.state.session.source(), fixture_text("fold.md"));
}

#[test]
fn tapping_fold_overrides_default_state_and_expanded_body_renders_markdown() {
    let mut rt = open_fixture("fold.md");
    let before = rt.state.session.source().to_owned();
    let on_disk = fixture_text("fold.md");

    // Expand the default-collapsed first fold.
    rt.click_by_role("button", FIRST_FOLD_SUMMARY);
    pump(&mut rt);
    assert!(rt.state.index.blocks.fold_expanded(0));
    assert!(rt.state.index.blocks.fold_expanded(1));
    let elements = rt.elements();
    let toggle0 = by_key(&elements, "fold-toggle-0");
    assert_eq!(toggle0.expanded, Some(true));
    assert_eq!(toggle0.help.as_deref(), Some(strings::FOLD_TOGGLE_HELP));
    assert!(rt.find("fold-chevron-down-0").is_some());
    assert!(rt.find("fold-chevron-right-0").is_none());

    // Expanded body is the remaining Markdown lines (summary stays in the header).
    let body0 = by_key(&elements, "fold-body-0");
    assert_eq!(body0.role, "region");
    assert_eq!(body0.label.as_deref(), Some(strings::FOLD));
    assert!(rt.find("fold-markdown-0").is_some());
    let list_items = elements
        .iter()
        .filter(|element| element.role == "listitem")
        .count();
    assert_eq!(list_items, 4, "2 unordered + 2 ordered list items");
    let heading = rt
        .find_by_role("heading", "营地规则")
        .expect("## heading inside fold body renders as standard Markdown");
    assert_eq!(heading.level, Some(2));
    for expected in [
        "带一件抓绒",
        "头灯备用电池",
        "22:00 后保持安静",
        "垃圾全部带走",
    ] {
        assert!(
            has_text_containing(&elements, expected),
            "standard Markdown list item rendered: {expected:?}"
        );
    }
    assert_eq!(
        elements
            .iter()
            .filter(|element| {
                element.text.as_deref() == Some(FIRST_FOLD_SUMMARY)
                    && element.key.as_deref() != Some("fold-summary-0")
            })
            .count(),
        0,
        "the summary line is not duplicated inside the expanded body"
    );

    // Body text is selectable (I-beam cursor) like standard Markdown chunks.
    let selectable = text_exact(&elements, "头灯备用电池").clone();
    let (x, y) = (
        selectable.rect[0] + selectable.rect[2] * 0.5,
        selectable.rect[1] + selectable.rect[3] * 0.5,
    );
    rt.pointer_move(x, y);
    rt.frame(1.0 / 60.0);
    assert_eq!(rt.cursor(), rune::Cursor::Text);

    // Tapping the default-open second fold collapses it via a per-block override.
    rt.click_by_role("button", "第二段折叠内容的首行。");
    pump(&mut rt);
    assert!(
        !rt.state.index.blocks.fold_expanded(1),
        "user override collapses fold open"
    );
    let elements = rt.elements();
    assert!(rt.find("fold-body-1").is_none());
    assert!(rt.find("fold-body-0").is_some());
    assert_eq!(by_key(&elements, "fold-toggle-1").expanded, Some(false));
    assert!(!has_text(&elements, "这里还有更多说明，展开后才可见。"));
    assert!(!has_text(&elements, "丢失的折叠图片"));

    // Tapping again expands it back; the first fold is independent.
    rt.click_by_role("button", "第二段折叠内容的首行。");
    pump(&mut rt);
    assert!(rt.state.index.blocks.fold_expanded(1));
    assert!(rt.state.index.blocks.fold_expanded(0));
    assert!(rt.find("fold-body-1").is_some());

    // Collapse the first fold too.
    rt.click_by_role("button", FIRST_FOLD_SUMMARY);
    pump(&mut rt);
    assert!(!rt.state.index.blocks.fold_expanded(0));
    let elements = rt.elements();
    assert!(rt.find("fold-body-0").is_none());
    assert!(rt.find("fold-body-1").is_some());
    assert_eq!(by_key(&elements, "fold-toggle-0").expanded, Some(false));
    assert_eq!(by_key(&elements, "fold-toggle-1").expanded, Some(true));
    assert!(!has_text(&elements, "22:00 后保持安静"));

    // Pure UI state: in-memory source and the file on disk are byte-identical.
    assert_eq!(rt.state.session.source(), before);
    assert_eq!(fixture_text("fold.md"), on_disk);
}

#[test]
fn fold_missing_summary_unclosed_and_old_fences_fall_back_to_ordinary_markdown() {
    let mut rt = open_fixture("fold-malformed.md");
    let on_disk = fixture_text("fold-malformed.md");
    assert_eq!(
        rt.state.session.source(),
        on_disk,
        "source is never rewritten"
    );

    let elements = rt.elements();
    assert_eq!(text_exact(&elements, "折叠回退").role, "heading");

    // Only the well-formed fold group became a fold block.
    let toggles: Vec<&ElementInfo> = elements
        .iter()
        .filter(|element| {
            element.role == "button"
                && element
                    .key
                    .as_deref()
                    .is_some_and(|k| k.starts_with("fold-toggle-"))
        })
        .collect();
    assert_eq!(
        toggles.len(),
        1,
        "empty/blank/missing-summary/unclosed groups must not become folds"
    );
    assert_eq!(toggles[0].label.as_deref(), Some("唯一有效的折叠块。"));
    assert_eq!(toggles[0].expanded, Some(false));
    assert!(rt.find("fold-block-1").is_none());
    assert!(rt.find("fold-body-0").is_none());

    // Missing-summary and unclosed groups stay ordinary Markdown: comments hidden, text
    // readable as paragraphs/lists, no fold toggle and no code fallback panel.
    assert!(has_text(&elements, "开头不是标题也不是粗体摘要"));
    assert!(has_text(&elements, "这行应留在普通 Markdown 里"));
    assert!(has_text(&elements, "没有闭合的折叠块"));
    assert!(has_text(&elements, "这行也应留在普通 Markdown 里"));
    assert!(elements.iter().all(|element| {
        !element
            .text
            .as_deref()
            .is_some_and(|text| text.contains("<!--"))
    }));
    assert_eq!(
        elements
            .iter()
            .filter(|element| element.role == "code" && element.fill == color("#10231c"))
            .count(),
        0,
        "fallback groups are ordinary Markdown, not code blocks"
    );

    // The one valid fold still expands normally after malformed fallbacks.
    rt.click_by_role("button", "唯一有效的折叠块。");
    pump(&mut rt);
    let elements = rt.elements();
    assert!(rt.state.index.blocks.fold_expanded(0));
    assert!(has_text(&elements, "展开后可见正文。"));
    assert_eq!(rt.state.session.source(), on_disk);

    // Old ```fold fences (and malformed summary variants) degrade to ordinary Markdown or
    // built-in code blocks.
    let root = TempRoot::new("fold-variants");
    let source = "# 变体\n\n\
<!-- fold -->\n\
**  **\n\
空粗体不是摘要\n\
<!-- /fold -->\n\
\n\
<!-- fold -->\n\
\x20\x20\x20\x20# 四格缩进不是标题\n\
正文\n\
<!-- /fold -->\n\
\n\
<!-- fold -->\n\
**摘要** 后面还有字\n\
<!-- /fold -->\n\
\n\
<!-- fold -->\n\
# 标题摘要\n\
正文。\n\
<!-- /fold -->\n\
\n\
```fold\n\
旧围栏摘要\n\
旧围栏正文\n\
```\n";
    root.file("variants.md", source);
    let mut rt = open_in(root.path(), "variants.md");
    assert_eq!(rt.state.session.source(), source);
    let elements = rt.elements();
    let toggles: Vec<&ElementInfo> = elements
        .iter()
        .filter(|element| {
            element.role == "button"
                && element
                    .key
                    .as_deref()
                    .is_some_and(|k| k.starts_with("fold-toggle-"))
        })
        .collect();
    assert_eq!(toggles.len(), 1, "only the ATX-summary group is a fold");
    assert_eq!(toggles[0].label.as_deref(), Some("标题摘要"));
    for visible in ["空粗体不是摘要", "四格缩进不是标题", "摘要 后面还有字"] {
        assert!(
            has_text_containing(&elements, visible),
            "{visible:?} readable"
        );
    }
    let old = text_containing(&elements, "旧围栏摘要");
    assert!(old.text.as_deref().unwrap().contains("旧围栏正文"));
    assert_eq!(old.text_color, Some(color("#e6f1ea")));
    rt.click_by_role("button", "标题摘要");
    pump(&mut rt);
    assert!(rt.state.index.blocks.fold_expanded(0));
    assert!(has_text(&rt.elements(), "正文。"));
}

#[test]
fn fold_closer_scanning_skips_fences_and_whitespace_delimiters_still_match() {
    let root = TempRoot::new("fold-nested");
    let source = "# 折叠嵌套\n\n  <!-- fold -->  \n## 折叠摘要\n\n```text\n<!-- /fold -->\n```\n\n正文末尾。\n  <!-- /fold -->  \n\n<!-- tabs -->\n# | 后标签\n- 后内容\n<!-- /tabs -->\n\n结尾段落。\n";
    root.file("fold-nested.md", source);
    let mut rt = open_in(root.path(), "fold-nested.md");
    assert_eq!(rt.state.session.source(), source);

    let elements = rt.elements();
    assert_eq!(
        by_key(&elements, "fold-toggle-0").label.as_deref(),
        Some("折叠摘要")
    );
    let labels: Vec<&str> = elements
        .iter()
        .filter(|element| element.role == "tab")
        .filter_map(|element| element.label.as_deref())
        .collect();
    assert_eq!(
        labels,
        ["后标签"],
        "the tabs block after the fold still parses as a block"
    );
    assert!(has_text(&elements, "结尾段落。"));

    rt.click_by_role("button", "折叠摘要");
    pump(&mut rt);
    let elements = rt.elements();
    let code = text_containing(&elements, "<!-- /fold -->");
    assert!(
        code.text.as_deref().unwrap().contains("<!-- /fold -->"),
        "the marker inside the fenced block stayed code"
    );
    assert_eq!(code.text_color, Some(color("#e6f1ea")));
    assert!(has_text(&elements, "正文末尾。"));
    assert_eq!(rt.state.session.source(), source);
}

#[test]
fn fold_open_override_persists_on_unchanged_sync_and_clears_on_shape_change() {
    let root = TempRoot::new("fold-override");
    let source = "<!-- fold open -->\n**默认展开**\n\n折叠正文。\n<!-- /fold -->";
    root.file("open.md", source);
    let mut rt = open_in(root.path(), "open.md");
    assert!(rt.state.index.blocks.fold_expanded(0));
    assert!(rt.find("fold-body-0").is_some());
    let elements = rt.elements();
    let toggle = by_key(&elements, "fold-toggle-0");
    assert_eq!(toggle.label.as_deref(), Some("默认展开"));
    assert_eq!(toggle.expanded, Some(true));

    // User override collapses the default-open fold.
    rt.click("fold-toggle-0");
    pump(&mut rt);
    assert!(!rt.state.index.blocks.fold_expanded(0));
    assert!(rt.find("fold-body-0").is_none());

    // Reopening the same note syncs identical source (no-op): override survives.
    rt.click_by_role("button", strings::BACK);
    pump(&mut rt);
    rt.click_by_role("button", "open.md");
    pump(&mut rt);
    assert!(
        !rt.state.index.blocks.fold_expanded(0),
        "override preserved"
    );
    assert!(rt.find("fold-body-0").is_none());

    // Insert a tabs block before the fold: custom-block shape changes, clearing the override
    // so the parsed default (expanded) applies again to the fold now at id 1.
    rt.click_by_role("button", strings::SOURCE);
    pump(&mut rt);
    ensure_editor_focused(&mut rt);
    for _ in 0..source.chars().count() {
        press_key(&mut rt, rune::Key::Left);
    }
    type_text(&mut rt, "/");
    pump(&mut rt);
    rt.click_by_role("button", "内容标签");
    pump(&mut rt);
    rt.click("preview-fab");
    pump(&mut rt);
    assert!(
        rt.state.session.source().starts_with("\n\n<!-- tabs -->"),
        "tabs block inserted before fold"
    );
    assert!(
        rt.state.index.blocks.fold_expanded(1),
        "default open restored after clearing"
    );
    let elements = rt.elements();
    let toggle = by_key(&elements, "fold-toggle-1");
    assert_eq!(toggle.expanded, Some(true));
    assert!(has_text(&elements, "折叠正文。"));
}

#[test]
fn fold_cards_use_study_palette_and_expose_a11y_state() {
    let mut rt = open_fixture("fold.md");
    let elements = rt.elements();

    // White paper card, hairline border, rounded 16pt corners.
    let card = by_key(&elements, "fold-block-0");
    assert_eq!(card.fill, color("#fbfcf9"));
    assert_eq!(card.border_color, Some(color("#dde4dc")));
    assert_eq!(card.radius, 16.0);
    assert!(card.rect[2] > 250.0, "fold card spans the content width");

    // Accent icon square with an accent chevron.
    let icon_square = by_key(&elements, "fold-icon-0");
    assert_eq!(icon_square.fill, color("#e1eee7"));
    assert_eq!(icon_square.radius, 8.0);
    assert!((icon_square.rect[2] - 28.0).abs() < 0.05);
    assert!((icon_square.rect[3] - 28.0).abs() < 0.05);
    let chevron = elements
        .iter()
        .find(|element| {
            element.role == "icon"
                && element.rect[0] >= icon_square.rect[0]
                && element.rect[0] < icon_square.rect[0] + icon_square.rect[2]
        })
        .expect("chevron icon inside the square");
    assert!((chevron.rect[2] - 16.0).abs() < 0.05);

    // Toggle row is a button with the summary as its accessible name, a help hint, and state.
    let toggle = by_key(&elements, "fold-toggle-0");
    assert_eq!(toggle.role, "button");
    assert_eq!(toggle.label.as_deref(), Some(FIRST_FOLD_SUMMARY));
    assert_eq!(toggle.help.as_deref(), Some(strings::FOLD_TOGGLE_HELP));
    assert_eq!(toggle.expanded, Some(false));
    assert!(toggle.focusable);
    assert!(toggle.rect[3] >= 44.0, "comfortable touch target");

    // Accessibility tree starts with fold 0 collapsed and fold 1 expanded (fold open).
    let a11y = rt.accessibility_json().to_string();
    assert!(
        a11y.contains("\"collapsed\""),
        "collapsed state exposed: {a11y}"
    );
    assert!(
        a11y.contains("\"expanded\""),
        "fold open expanded state exposed"
    );
    assert!(a11y.contains(FIRST_FOLD_SUMMARY));
    assert!(a11y.contains("第二段折叠内容的首行。"));
    assert!(
        !a11y.contains("\"fold-body-0\""),
        "first body region absent while collapsed"
    );
    assert!(
        a11y.contains("\"fold-body-1\""),
        "second body region exposed by fold open"
    );

    // Expanding flips the state and exposes the labelled region.
    rt.click_by_role("button", FIRST_FOLD_SUMMARY);
    pump(&mut rt);
    let a11y = rt.accessibility_json().to_string();
    assert!(a11y.contains("\"expanded\""), "expanded state exposed");
    assert!(
        a11y.contains("\"fold-body-0\""),
        "fold body region exposed in a11y tree"
    );
    let elements = rt.elements();
    assert_eq!(by_key(&elements, "fold-toggle-0").expanded, Some(true));
}

#[test]
fn expanded_fold_body_uses_embedded_image_hook() {
    let preview = fixture_text("preview.md");
    let image_line = preview
        .lines()
        .find(|line| line.starts_with("![营地示意]("))
        .expect("embedded data-URL image in preview fixture");
    let source = format!(
        "# 折叠图\n\n<!-- fold -->\n**图注摘要**\n\n{image_line}\n<!-- /fold -->\n\n结尾。\n"
    );
    let root = TempRoot::new("images");
    root.file("fold-image.md", &source);
    let mut rt = open_in(root.path(), "fold-image.md");
    let elements = rt.elements();
    assert!(
        elements.iter().all(|element| element.role != "image"),
        "collapsed fold body does not mount the image"
    );

    rt.click_by_role("button", "图注摘要");
    pump(&mut rt);
    let elements = rt.elements();
    let picture = elements
        .iter()
        .find(|element| element.role == "image" && element.label.as_deref() == Some("营地示意"))
        .expect("embedded data-URL image decoded inside expanded fold");
    let body = by_key(&elements, "fold-body-0");
    assert!(
        picture.rect[0] >= body.rect[0] - 0.05
            && picture.rect[0] + picture.rect[2] <= body.rect[0] + body.rect[2] + 0.05,
        "picture {:?} fits inside fold body {:?}",
        picture.rect,
        body.rect
    );
    assert!(
        picture.rect[2] > 180.0,
        "embedded picture keeps a useful width: {:?}",
        picture.rect
    );
    let ratio = picture.rect[3] / picture.rect[2];
    assert!(
        (ratio - 160.0 / 280.0).abs() < 0.02,
        "embedded picture keeps its 280x160 aspect ratio: {:?}",
        picture.rect
    );
    assert!(
        !has_text(&elements, "营地示意"),
        "decoded picture shows no alt-text placeholder"
    );
    assert_eq!(rt.state.session.source(), source);
}

#[test]
fn fold_state_resets_when_opening_another_note() {
    let root = TempRoot::new("reset");
    root.file(
        "first.md",
        "# 第一篇\n\n<!-- fold -->\n## 折叠摘要。\n\n展开后的正文。\n<!-- /fold -->\n",
    );
    root.file("second.md", "# 第二篇\n\n普通笔记。\n");

    let mut rt = open_in(root.path(), "first.md");
    rt.click_by_role("button", "折叠摘要。");
    pump(&mut rt);
    assert!(rt.state.index.blocks.fold_expanded(0));
    assert!(rt.find("fold-body-0").is_some());

    // Returning to the library and opening another note clears fold view state.
    rt.click_by_role("button", strings::BACK);
    pump(&mut rt);
    rt.click_by_role("button", "second.md");
    pump(&mut rt);
    assert_eq!(
        rt.state.session.doc().map(|doc| doc.name.as_str()),
        Some("second.md")
    );
    assert!(!rt.state.index.blocks.fold_expanded(0));

    rt.click_by_role("button", strings::BACK);
    pump(&mut rt);
    rt.click_by_role("button", "first.md");
    pump(&mut rt);
    assert!(
        !rt.state.index.blocks.fold_expanded(0),
        "reopened fold defaults to collapsed"
    );
    assert!(rt.find("fold-body-0").is_none());
    assert_eq!(
        by_key(&rt.elements(), "fold-toggle-0").expanded,
        Some(false)
    );
}

#[test]
fn headless_cli_renders_fold_fixture_png_tree_and_a11y() {
    let run = run_cli(
        "fold-default",
        &["--size", "390x1300", "--scale", "1"],
        &[("AMARKDOWN_OPEN", "fold.md")],
    );
    let (width, height, rgba) = png_rgba(&run.png);
    assert_eq!((width, height), (390, 1300));

    let elements = tree_elements(&run.tree);
    let card = j_by_key(elements, "fold-block-0");
    assert_eq!(j_str(card, "fill"), Some("#fbfcf9ff"), "white paper card");
    assert_eq!(
        j_str(card, "borderColor"),
        Some("#dde4dcff"),
        "hairline border"
    );
    assert_eq!(card.get("radius").and_then(Json::as_f64), Some(16.0));

    let toggle = j_by_key(elements, "fold-toggle-0");
    assert_eq!(j_str(toggle, "role"), Some("button"));
    assert_eq!(j_str(toggle, "label"), Some(FIRST_FOLD_SUMMARY));
    assert_eq!(j_str(toggle, "help"), Some(strings::FOLD_TOGGLE_HELP));
    assert_eq!(j_bool(toggle, "expanded"), Some(false));
    assert_eq!(j_bool(toggle, "focusable"), Some(true));

    let icon = j_by_key(elements, "fold-icon-0");
    assert_eq!(j_str(icon, "fill"), Some("#e1eee7ff"), "accent tint square");
    assert_eq!(icon.get("radius").and_then(Json::as_f64), Some(8.0));
    assert!(j_opt(elements, "fold-chevron-right-0").is_some());
    assert!(j_opt(elements, "fold-chevron-down-0").is_none());

    let summary = j_by_key(elements, "fold-summary-0");
    let summary_text = j_str(summary, "text").unwrap();
    assert!(
        summary_text.ends_with('…'),
        "truncated summary: {summary_text:?}"
    );
    assert_eq!(summary.get("truncate").and_then(Json::as_bool), Some(true));
    assert_eq!(summary.get("textCut").and_then(Json::as_bool), Some(true));
    assert_eq!(j_str(summary, "color"), Some("#14201bff"));

    let summary1 = j_by_key(elements, "fold-summary-1");
    assert_eq!(j_str(summary1, "text"), Some("第二段折叠内容的首行。"));
    assert_eq!(
        j_bool(j_by_key(elements, "fold-toggle-1"), "expanded"),
        Some(true)
    );

    // Collapsed first body is not mounted; fold open second body is mounted by default.
    assert!(j_opt(elements, "fold-body-0").is_none());
    let body1 = j_by_key(elements, "fold-body-1");
    assert_eq!(j_str(body1, "role"), Some("region"));
    assert_eq!(j_str(body1, "label"), Some(strings::FOLD));
    let all_text = all_tree_text(elements);
    for hidden in [
        "头灯备用电池",
        "营地规则",
        "22:00 后保持安静",
        "垃圾全部带走",
    ] {
        assert!(
            !all_text.contains(hidden),
            "collapsed fold body text absent from tree: {hidden:?}"
        );
    }
    assert!(all_text.contains("这里还有更多说明，展开后才可见。"));
    assert!(all_text.contains("丢失的折叠图片"));

    // Accessibility tree: button name/description, collapsed state, expand action.
    let a11y_toggle =
        a11y_node(tree_a11y(&run.tree), "fold-toggle-0").expect("fold toggle in a11y tree");
    assert_eq!(j_str(a11y_toggle, "role"), Some("button"));
    assert_eq!(j_str(a11y_toggle, "name"), Some(FIRST_FOLD_SUMMARY));
    assert_eq!(
        j_str(a11y_toggle, "description"),
        Some(strings::FOLD_TOGGLE_HELP)
    );
    let states = a11y_states(a11y_toggle);
    assert!(states.contains(&"collapsed"), "states: {states:?}");
    assert!(!states.contains(&"expanded"));
    assert!(a11y_actions(a11y_toggle).contains(&"expand"));
    assert!(a11y_node(tree_a11y(&run.tree), "fold-body-0").is_none());
    let a11y_toggle1 =
        a11y_node(tree_a11y(&run.tree), "fold-toggle-1").expect("fold open toggle in a11y tree");
    assert!(a11y_states(a11y_toggle1).contains(&"expanded"));

    // PNG: 书房 paper card, hairline border, tinted icon square, accent chevron pointing right.
    let card_rect = j_rect(card);
    let paper_px = count_rgb_in_rect(&rgba, width, height, card_rect, rgb("#fbfcf9"));
    assert!(paper_px > 10_000, "paper card pixels: {paper_px}");
    let border_px = count_rgb_in_rect(&rgba, width, height, card_rect, rgb("#dde4dc"));
    assert!(border_px > 100, "hairline border pixels: {border_px}");
    let icon_rect = j_rect(icon);
    let tint_px = count_rgb_in_rect(&rgba, width, height, icon_rect, rgb("#e1eee7"));
    assert!(tint_px > 400, "accent icon square pixels: {tint_px}");
    let accent_px = count_rgb_in_rect(&rgba, width, height, icon_rect, rgb("#0e6b4f"));
    assert!(accent_px >= 4, "accent chevron pixels: {accent_px}");
    let [chev_w, chev_h] = accent_ink_bounds(&rgba, width, height, icon_rect)
        .expect("chevron ink pixels inside icon square");
    assert!(
        chev_h > chev_w,
        "collapsed chevron points right (taller than wide): {chev_w}x{chev_h}"
    );
}

#[test]
fn headless_cli_scripted_fold_tap_expands_tree_and_png() {
    let script_path = std::env::temp_dir().join(format!(
        "amarkdown-fold-expand-{}-{:?}.json",
        std::process::id(),
        std::thread::current().id()
    ));
    std::fs::write(
        &script_path,
        r#"[{"t": 0.15, "type": "tap", "key": "fold-toggle-0", "hold": 0.03}]"#,
    )
    .expect("write script");
    let script = script_path.to_str().expect("utf-8 script path").to_owned();
    let run = run_cli(
        "fold-expanded",
        &[
            "--size", "390x1600", "--scale", "1", "--script", &script, "--at", "0.8",
        ],
        &[("AMARKDOWN_OPEN", "fold.md")],
    );
    let _ = std::fs::remove_file(&script_path);
    let (width, height, rgba) = png_rgba(&run.png);
    assert_eq!((width, height), (390, 1600));

    let elements = tree_elements(&run.tree);
    let toggle = j_by_key(elements, "fold-toggle-0");
    assert_eq!(j_bool(toggle, "expanded"), Some(true));
    assert!(j_opt(elements, "fold-chevron-down-0").is_some());
    assert!(j_opt(elements, "fold-chevron-right-0").is_none());

    let body = j_by_key(elements, "fold-body-0");
    assert_eq!(j_str(body, "role"), Some("region"));
    assert_eq!(j_str(body, "label"), Some(strings::FOLD));
    assert!(j_opt(elements, "fold-markdown-0").is_some());
    assert!(
        j_opt(elements, "fold-body-1").is_some(),
        "default-open second fold stays expanded"
    );
    assert_eq!(
        j_bool(j_by_key(elements, "fold-toggle-1"), "expanded"),
        Some(true)
    );

    // Expanded body renders the remaining Markdown content in the tree (summary stays header).
    let all_text = all_tree_text(elements);
    for expected in [
        "带一件抓绒",
        "头灯备用电池",
        "营地规则",
        "22:00 后保持安静",
        "垃圾全部带走",
        "这里还有更多说明，展开后才可见。",
    ] {
        assert!(
            all_text.contains(expected),
            "expanded fold tree text missing {expected:?}"
        );
    }

    // Accessibility: expanded state + collapse action on toggle, labelled region for body.
    let a11y = tree_a11y(&run.tree);
    let a11y_toggle = a11y_node(a11y, "fold-toggle-0").expect("fold toggle in a11y tree");
    let states = a11y_states(a11y_toggle);
    assert!(states.contains(&"expanded"), "states: {states:?}");
    assert!(!states.contains(&"collapsed"));
    assert!(a11y_actions(a11y_toggle).contains(&"collapse"));
    let a11y_body = a11y_node(a11y, "fold-body-0").expect("fold body in a11y tree");
    assert_eq!(j_str(a11y_body, "name"), Some(strings::FOLD));

    // PNG: expanded card is taller, still paper, with summary/icons painted and chevron down.
    let card_rect = j_rect(j_by_key(elements, "fold-block-0"));
    let collapsed_height = 52.0;
    assert!(
        card_rect[3] > collapsed_height + 150.0,
        "expanded card grew to fit Markdown body: {:?}",
        card_rect
    );
    let paper_px = count_rgb_in_rect(&rgba, width, height, card_rect, rgb("#fbfcf9"));
    assert!(paper_px > 30_000, "expanded paper card pixels: {paper_px}");
    let icon_rect = j_rect(j_by_key(elements, "fold-icon-0"));
    let tint_px = count_rgb_in_rect(&rgba, width, height, icon_rect, rgb("#e1eee7"));
    assert!(
        tint_px > 400,
        "expanded accent icon square pixels: {tint_px}"
    );
    let [chev_w, chev_h] = accent_ink_bounds(&rgba, width, height, icon_rect)
        .expect("chevron ink pixels inside expanded icon square");
    assert!(
        chev_w > chev_h,
        "expanded chevron points down (wider than tall): {chev_w}x{chev_h}"
    );
}

#[test]
fn headless_cli_scripted_fold_tap_twice_collapses_again() {
    let script_path = std::env::temp_dir().join(format!(
        "amarkdown-fold-collapse-{}-{:?}.json",
        std::process::id(),
        std::thread::current().id()
    ));
    std::fs::write(
        &script_path,
        r#"[{"t": 0.15, "type": "tap", "key": "fold-toggle-0", "hold": 0.03}, {"t": 0.45, "type": "tap", "key": "fold-toggle-0", "hold": 0.03}]"#,
    )
    .expect("write script");
    let script = script_path.to_str().expect("utf-8 script path").to_owned();
    let run = run_cli(
        "fold-collapsed-again",
        &[
            "--size", "390x1300", "--scale", "1", "--script", &script, "--at", "0.9",
        ],
        &[("AMARKDOWN_OPEN", "fold.md")],
    );
    let _ = std::fs::remove_file(&script_path);
    let (width, height, rgba) = png_rgba(&run.png);
    assert_eq!((width, height), (390, 1300));

    let elements = tree_elements(&run.tree);
    let toggle = j_by_key(elements, "fold-toggle-0");
    assert_eq!(j_bool(toggle, "expanded"), Some(false));
    assert!(j_opt(elements, "fold-body-0").is_none());
    assert!(j_opt(elements, "fold-chevron-right-0").is_some());
    assert!(j_opt(elements, "fold-chevron-down-0").is_none());
    let all_text = all_tree_text(elements);
    for hidden in ["头灯备用电池", "营地规则", "22:00 后保持安静"] {
        assert!(
            !all_text.contains(hidden),
            "collapsed-again fold body text absent from tree: {hidden:?}"
        );
    }
    assert_eq!(
        j_bool(j_by_key(elements, "fold-toggle-1"), "expanded"),
        Some(true),
        "the other default-open fold is untouched"
    );

    let a11y_toggle =
        a11y_node(tree_a11y(&run.tree), "fold-toggle-0").expect("fold toggle in a11y tree");
    let states = a11y_states(a11y_toggle);
    assert!(states.contains(&"collapsed"), "states: {states:?}");
    assert!(!states.contains(&"expanded"));
    assert!(a11y_node(tree_a11y(&run.tree), "fold-body-0").is_none());

    // PNG: after expanding then collapsing again, the frame matches the default collapsed frame.
    let card_rect = j_rect(j_by_key(elements, "fold-block-0"));
    assert!(
        (card_rect[3] - 52.0).abs() < 0.5,
        "card back to 52pt: {card_rect:?}"
    );
    let paper_px = count_rgb_in_rect(&rgba, width, height, card_rect, rgb("#fbfcf9"));
    assert!(
        paper_px > 10_000,
        "collapsed-again paper pixels: {paper_px}"
    );
    let icon_rect = j_rect(j_by_key(elements, "fold-icon-0"));
    let [chev_w, chev_h] = accent_ink_bounds(&rgba, width, height, icon_rect)
        .expect("chevron ink pixels after collapsing again");
    assert!(
        chev_h > chev_w,
        "collapsed-again chevron points right: {chev_w}x{chev_h}"
    );
}

#[test]
fn fold_multi_span_and_triple_marker_bold_summaries_fall_back_to_markdown() {
    let root = TempRoot::new("fold-strict-bold");
    let source = r#"# 折叠粗体回退

<!-- fold -->
**A** and **B**

多粗体正文
<!-- /fold -->

<!-- fold -->
__A__ and __B__

下划线多粗体正文
<!-- /fold -->

<!-- fold -->
***Bold***

三星号正文
<!-- /fold -->

<!-- fold -->
**未闭合

未闭合正文
<!-- /fold -->
"#;
    root.file("strict.md", source);
    let rt = open_in(root.path(), "strict.md");
    assert_eq!(rt.state.session.source(), source);
    let elements = rt.elements();

    let fold_controls = elements
        .iter()
        .filter(|element| {
            !element.exiting
                && element.role == "button"
                && element.help.as_deref() == Some(strings::FOLD_TOGGLE_HELP)
        })
        .count();
    assert_eq!(
        fold_controls, 0,
        "non-standalone, multi-span, triple-marker and unclosed bold summaries fall back"
    );
    for body in ["多粗体正文", "下划线多粗体正文", "三星号正文", "未闭合正文"]
    {
        assert!(
            has_text(&elements, body),
            "fallback group body stays visible: {body:?}"
        );
    }
    assert!(elements.iter().all(|element| {
        !element
            .text
            .as_deref()
            .is_some_and(|text| text.contains("<!--"))
    }));
    assert_eq!(rt.state.session.source(), source);
}

#[test]
fn fold_summaries_strip_closing_hashes_and_outer_bold_wrappers() {
    let root = TempRoot::new("fold-summary-markers");
    let source = r#"# 摘要标记

<!-- fold -->
## 摘要尾井 ##

尾井正文
<!-- /fold -->

<!-- fold open -->
## **加粗摘要**

加粗正文
<!-- /fold -->

<!-- fold -->
## __下划线标题__

下划线正文
<!-- /fold -->

<!-- fold -->
__下划线粗体摘要__

下划线粗体正文
<!-- /fold -->
"#;
    root.file("markers.md", source);
    let mut rt = open_in(root.path(), "markers.md");
    assert_eq!(rt.state.session.source(), source);

    let elements = rt.elements();
    let labels: Vec<&str> = elements
        .iter()
        .filter(|element| {
            !element.exiting
                && element.role == "button"
                && element.help.as_deref() == Some(strings::FOLD_TOGGLE_HELP)
        })
        .map(|element| element.label.as_deref().unwrap())
        .collect();
    assert_eq!(
        labels,
        ["摘要尾井", "加粗摘要", "下划线标题", "下划线粗体摘要"],
        "ATX closing hashes and outer bold wrappers are stripped from summaries"
    );
    assert!(has_text(&elements, "加粗正文"), "fold open body is visible");
    assert!(!has_text(&elements, "尾井正文"));

    rt.click_by_role("button", "摘要尾井");
    pump(&mut rt);
    assert!(has_text(&rt.elements(), "尾井正文"));
    assert_eq!(rt.state.session.source(), source);
}

//! Ticket 05 acceptance tests, driven through the project's single test seam: the real Rune app
//! running headlessly (element tree, state, accessibility tree, PNG + tree JSON via the binary).

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

use amarkdown::{State, strings};
use rune::{ElementInfo, Runtime};
use rune_json::Value as Json;

mod common;

use common::*;

/// Launches the real app on the repository's fixtures directory and opens one fixture card.
fn open_fixture(name: &str) -> Runtime<State> {
    let mut rt = launch_default();
    rt.click_by_role("button", name);
    pump(&mut rt);
    rt
}

fn tabs(elements: &[ElementInfo]) -> Vec<&ElementInfo> {
    elements
        .iter()
        .filter(|element| !element.exiting && element.role == "tab")
        .collect()
}

fn tab<'a>(elements: &'a [ElementInfo], label: &str) -> &'a ElementInfo {
    elements
        .iter()
        .find(|element| {
            !element.exiting && element.role == "tab" && element.label.as_deref() == Some(label)
        })
        .unwrap_or_else(|| panic!("no tab labelled {label:?}"))
}

/// Launches the real app on a temp notes root and opens one note.
fn open_in(root: &Path, name: &str) -> Runtime<State> {
    let mut rt = launch_in(root);
    rt.click_by_role("button", name);
    pump(&mut rt);
    rt
}

#[test]
fn tabs_comment_syntax_renders_preamble_pipe_headings_and_skips_nested_contexts() {
    let root = TempRoot::new("tabs-upstream");
    let source = "# 上游标签\n\n\
<!-- tabs -->\n\
前言说明。\n\n\
#### | 甲\n\
正文甲\n\n\
### 不在标签内的标题\n\
更多甲\n\n\
```text\n\
## | 代码里的标题\n\
<!-- /tabs -->\n\
```\n\
\n\
> # | 引用里的标题\n\
\n\
- # | 列表里的标题\n\
\n\
## |\t乙\n\
- 乙正文\n\
<!-- /tabs -->\n\
\n\
结尾。\n";
    root.file("upstream.md", source);
    let mut rt = open_in(root.path(), "upstream.md");
    assert_eq!(rt.state.session.source(), source);

    let elements = rt.elements();
    let labels: Vec<&str> = tabs(&elements)
        .iter()
        .map(|pill| pill.label.as_deref().unwrap())
        .collect();
    assert_eq!(labels, ["甲", "乙"], "pipe-prefixed ATX headings open tabs");
    let preamble = text_exact(&elements, "前言说明。");
    let strip = by_key(&elements, "tabs-tablist-0");
    assert!(
        preamble.rect[1] + preamble.rect[3] <= strip.rect[1] + 0.5,
        "preamble renders above the tab pills"
    );
    assert!(has_text(&elements, "正文甲"));
    assert!(has_text(&elements, "更多甲"));
    assert_eq!(
        rt.find_by_role("heading", "不在标签内的标题")
            .expect("plain heading stays in tab body")
            .level,
        Some(3)
    );
    assert!(!has_text(&elements, "## | 代码里的标题"));
    assert!(!has_text(&elements, "乙正文"));

    rt.click_by_role("tab", "乙");
    pump(&mut rt);
    let elements = rt.elements();
    assert!(has_text(&elements, "乙正文"));
    assert!(!has_text(&elements, "正文甲"));
    assert_eq!(rt.state.session.source(), source);
}

// ---------------------------------------------------------------------------------------------
// Plain CommonMark docs keep the ticket 01 rendering path unchanged.
// ---------------------------------------------------------------------------------------------

#[test]
fn plain_commonmark_document_renders_clickable_blocks_without_custom_roles() {
    let rt = open_fixture("preview.md");
    let on_disk = fixture_text("preview.md");
    assert_eq!(
        rt.state.session.doc().map(|doc| doc.name.as_str()),
        Some("preview.md")
    );
    assert_eq!(rt.state.session.source(), on_disk);

    let elements = rt.elements();
    assert!(
        elements.iter().any(|element| element.role == "article"
            && element
                .accessible_name
                .as_deref()
                .is_some_and(|name| name.starts_with("编辑块"))),
        "plain documents split into clickable instant-preview blocks"
    );
    assert!(
        elements
            .iter()
            .any(|element| element.role == "heading" && element.level == Some(1)),
        "standard Markdown headings stay rendered"
    );
    for custom_role in ["tab", "tablist", "tabpanel"] {
        assert!(
            elements.iter().all(|element| element.role != custom_role),
            "no custom tab roles in a plain document"
        );
    }
    assert_eq!(text_exact(&elements, "山间小记").role, "heading");
    assert!(elements.iter().any(|element| element.role == "table"));
    assert_eq!(rt.state.session.source(), on_disk);
}

// ---------------------------------------------------------------------------------------------
// Binary headless CLI: PNG pixels + element tree JSON for default, switched and malformed docs.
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
        "amarkdown-tabs-cli-{tag}-{}-{:?}",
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

fn count_rgb(rgba: &[u8], target: [u8; 3]) -> usize {
    rgba.as_chunks::<4>()
        .0
        .iter()
        .filter(|pixel| pixel[..3] == target[..])
        .count()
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

fn j_find(elements: &[Json], pred: impl Fn(&Json) -> bool) -> &Json {
    elements
        .iter()
        .find(|element| pred(element))
        .unwrap_or_else(|| panic!("no matching element in tree"))
}

fn j_by_key<'a>(elements: &'a [Json], key: &str) -> &'a Json {
    j_find(elements, |e| {
        e.get("key").and_then(Json::as_str) == Some(key)
    })
}

fn j_str<'a>(element: &'a Json, field: &str) -> Option<&'a str> {
    element.get(field).and_then(Json::as_str)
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

#[test]
fn headless_cli_renders_tabs_fixture_png_tree_and_a11y() {
    let run = run_cli(
        "tabs-default",
        &["--size", "390x1300", "--scale", "1"],
        &[("AMARKDOWN_OPEN", "tabs.md")],
    );
    let (width, height, rgba) = png_rgba(&run.png);
    assert_eq!((width, height), (390, 1300));

    let elements = tree_elements(&run.tree);
    let active = j_by_key(elements, "tabs-tab-0-0");
    assert_eq!(j_str(active, "role"), Some("tab"));
    assert_eq!(j_str(active, "label"), Some("装备"));
    assert_eq!(j_str(active, "fill"), Some("#0e6b4fff"));
    let inactive = j_by_key(elements, "tabs-tab-0-1");
    assert_eq!(j_str(inactive, "label"), Some("食物"));
    assert_eq!(j_str(inactive, "fill"), Some("#e1eee7ff"));
    assert!(
        elements.iter().any(|e| j_str(e, "text") == Some("帐篷 ×1")),
        "default first section body in tree"
    );
    assert!(
        elements
            .iter()
            .all(|e| j_str(e, "text") != Some("面包、鸡蛋")),
        "unselected section body absent from tree"
    );
    assert!(
        elements
            .iter()
            .any(|e| j_str(e, "text") == Some("检查门窗")),
        "second tabs block defaults to its first section"
    );
    assert!(
        elements
            .iter()
            .all(|e| j_str(e, "text") != Some("先搭帐篷"))
    );

    // Accessibility tree: tablist/tabpanel names and selected state.
    let tablist = a11y_node(tree_a11y(&run.tree), "tabs-tablist-0").expect("tablist in a11y tree");
    assert_eq!(j_str(tablist, "name"), Some(strings::TABLIST));
    let panel = a11y_node(tree_a11y(&run.tree), "tabs-panel-0").expect("tabpanel in a11y tree");
    assert_eq!(j_str(panel, "name"), Some(strings::TAB_PANEL));
    let a11y_active =
        a11y_node(tree_a11y(&run.tree), "tabs-tab-0-0").expect("active tab in a11y tree");
    assert!(a11y_states(a11y_active).contains(&"selected"));
    let a11y_inactive =
        a11y_node(tree_a11y(&run.tree), "tabs-tab-0-1").expect("inactive tab in a11y tree");
    assert!(!a11y_states(a11y_inactive).contains(&"selected"));

    // PNG: the selected pill is painted with the deep-green accent and on-accent ink, the
    // inactive pill with the tinted accent surface and accent ink.
    let active_rect = j_rect(active);
    let inactive_rect = j_rect(inactive);
    let accent_px = count_rgb_in_rect(&rgba, width, height, active_rect, rgb("#0e6b4f"));
    let surface_px = count_rgb_in_rect(&rgba, width, height, inactive_rect, rgb("#e1eee7"));
    assert!(accent_px > 500, "active pill accent pixels: {accent_px}");
    assert!(
        surface_px > 500,
        "inactive pill surface pixels: {surface_px}"
    );
    // Text is antialiased, so look for light ink blended onto the accent fill and dark accent
    // ink blended onto the tinted surface rather than exact terminal colours.
    let on_accent_px = count_matching_in_rect(&rgba, width, height, active_rect, |r, g, b| {
        r > 100 && g > 140 && b > 120
    });
    let inactive_ink_px = count_matching_in_rect(&rgba, width, height, inactive_rect, |r, g, _| {
        r < 150 && g < 190
    });
    assert!(
        on_accent_px > 100,
        "active pill on-accent text pixels: {on_accent_px}"
    );
    assert!(
        inactive_ink_px > 40,
        "inactive pill accent text pixels: {inactive_ink_px}"
    );
}

#[test]
fn headless_cli_scripted_tab_tap_switches_tree_and_png() {
    let before = fixture_text("tabs.md");
    let script_path = std::env::temp_dir().join(format!(
        "amarkdown-tabs-tap-{}-{:?}.json",
        std::process::id(),
        std::thread::current().id()
    ));
    std::fs::write(
        &script_path,
        r#"[{"t": 0.15, "type": "tap", "key": "tabs-tab-0-1", "hold": 0.03}]"#,
    )
    .expect("write script");
    let script = script_path.to_str().expect("utf-8 script path").to_owned();
    let run = run_cli(
        "tabs-switched",
        &[
            "--size", "390x1300", "--scale", "1", "--script", &script, "--at", "0.8",
        ],
        &[("AMARKDOWN_OPEN", "tabs.md")],
    );
    let _ = std::fs::remove_file(&script_path);
    let (width, height, rgba) = png_rgba(&run.png);

    let elements = tree_elements(&run.tree);
    // Scripted tap switched the first block to 食物.
    assert!(
        elements
            .iter()
            .any(|e| j_str(e, "text") == Some("面包、鸡蛋")),
        "switched section body in tree"
    );
    assert!(elements.iter().all(|e| j_str(e, "text") != Some("帐篷 ×1")));
    let active = j_by_key(elements, "tabs-tab-0-1");
    let inactive = j_by_key(elements, "tabs-tab-0-0");
    assert_eq!(j_str(active, "fill"), Some("#0e6b4fff"));
    assert_eq!(j_str(inactive, "fill"), Some("#e1eee7ff"));
    let a11y_active = a11y_node(tree_a11y(&run.tree), "tabs-tab-0-1").expect("tab in a11y tree");
    assert!(a11y_states(a11y_active).contains(&"selected"));
    let a11y_old = a11y_node(tree_a11y(&run.tree), "tabs-tab-0-0").expect("tab in a11y tree");
    assert!(!a11y_states(a11y_old).contains(&"selected"));

    // PNG now paints 食物 with the accent fill; 装备 is the tinted inactive pill.
    let active_px = count_rgb_in_rect(&rgba, width, height, j_rect(active), rgb("#0e6b4f"));
    let inactive_px = count_rgb_in_rect(&rgba, width, height, j_rect(inactive), rgb("#e1eee7"));
    assert!(
        active_px > 500,
        "switched active pill accent pixels: {active_px}"
    );
    assert!(inactive_px > 500, "old tab surface pixels: {inactive_px}");

    // Scripted UI state never edits the fixture on disk.
    assert_eq!(fixture_text("tabs.md"), before);
}

#[test]
fn headless_cli_renders_malformed_fixture_png_and_tree() {
    let run = run_cli(
        "malformed",
        &["--size", "390x1300", "--scale", "1"],
        &[("AMARKDOWN_OPEN", "malformed.md")],
    );
    let (width, height, rgba) = png_rgba(&run.png);
    assert_eq!((width, height), (390, 1300));

    let elements = tree_elements(&run.tree);
    let pills: Vec<&Json> = elements
        .iter()
        .filter(|e| j_str(e, "role") == Some("tab"))
        .collect();
    assert_eq!(pills.len(), 1, "only the well-formed fence is a tab");
    assert_eq!(j_str(pills[0], "label"), Some("有效"));
    let all_text = elements
        .iter()
        .filter_map(|e| j_str(e, "text"))
        .collect::<Vec<_>>()
        .join("\n");
    for expected in [
        "围栏回退",
        "正常内容",
        "没有分节标题",
        "只是普通文本",
        "普通标题",
        "未知语言的代码",
        "## 旧语法标签",
        "旧折叠摘要",
        "旧折叠正文",
        "这行应留在普通 Markdown 里",
    ] {
        assert!(
            all_text.contains(expected),
            "malformed tree text missing {expected:?}"
        );
    }
    for bad in ["普通标题", "未闭合"] {
        assert!(
            elements
                .iter()
                .all(|e| !(j_str(e, "role") == Some("tab") && j_str(e, "label") == Some(bad))),
            "{bad:?} must not become a tab"
        );
    }
    let code_panels = elements
        .iter()
        .filter(|e| j_str(e, "role") == Some("code") && j_str(e, "fill") == Some("#10231cff"))
        .count();
    assert_eq!(
        code_panels, 3,
        "old tabs/fold fences plus unknown fence render as built-in code panels"
    );
    let a11y_active =
        a11y_node(tree_a11y(&run.tree), "tabs-tab-0-0").expect("valid tab in a11y tree");
    assert!(a11y_states(a11y_active).contains(&"selected"));

    // PNG: the three built-in fallback code blocks draw the dark ink-green code surface.
    let code_bg_px = count_rgb(&rgba, rgb("#10231c"));
    assert!(code_bg_px > 8_000, "dark code panel pixels: {code_bg_px}");
}

// ---------------------------------------------------------------------------------------------
// Upstream content-tabs grammar: headings, preamble, fallbacks, nested groups and old fences.
// ---------------------------------------------------------------------------------------------

#[test]
fn tabs_sections_split_on_any_atx_level_and_render_preamble_and_bodies() {
    let root = TempRoot::new("rules");
    let source = r#"# 规则

<!-- tabs -->
前言说明。

#### | 甲
正文甲

### 子标题
更多甲

> # | 引用标题

- # | 列表标题

```rust
## | 不是标签
let x = 1;
```

# \| 乙
**乙正文**
<!-- /tabs -->

结尾段落。
"#;
    root.file("rules.md", source);
    let mut rt = open_in(root.path(), "rules.md");
    assert_eq!(rt.state.session.source(), source);

    let elements = rt.elements();
    let labels: Vec<&str> = tabs(&elements)
        .iter()
        .map(|pill| pill.label.as_deref().unwrap())
        .collect();
    assert_eq!(
        labels,
        ["甲", "乙"],
        "any ATX level opens a tab (escaped pipe also strips to its label)"
    );
    let preamble = text_exact(&elements, "前言说明。");
    let strip = by_key(&elements, "tabs-tablist-0");
    assert!(
        preamble.rect[1] + preamble.rect[3] <= strip.rect[1] + 0.5,
        "preamble renders above the tab pills"
    );

    // 甲 default: body Markdown incl. a plain h3; plain headings stay in the body.
    assert!(has_text(&elements, "正文甲"));
    assert!(has_text(&elements, "更多甲"));
    let sub = rt
        .find_by_role("heading", "子标题")
        .expect("### inside a body stays a Markdown h3");
    assert_eq!(sub.level, Some(3));
    assert!(rt.find_by_role("heading", "| 甲").is_err());
    assert!(!has_text(&elements, "乙正文"));
    assert!(has_text(&elements, "结尾段落。"));

    // Headings in quotes, lists and fences do not split tabs; the fenced heading stays code.
    assert_eq!(tabs(&elements).len(), 2);
    let code = text_containing(&elements, "## | 不是标签");
    assert!(code.text.as_deref().unwrap().contains("let x = 1;"));
    assert_eq!(code.text_color, Some(color("#e6f1ea")));
    for not_tab in ["不是标签", "引用标题", "列表标题"] {
        assert!(
            rt.find_by_role("tab", not_tab).is_err(),
            "{not_tab:?} must not become a tab"
        );
    }
    assert!(has_text_containing(&elements, "引用标题"));
    assert!(has_text_containing(&elements, "列表标题"));

    // 乙: escaped `\|` heading opens the second tab and renders its body as Markdown.
    rt.click_by_role("tab", "乙");
    pump(&mut rt);
    let elements = rt.elements();
    assert_eq!(tabs(&elements).len(), 2);
    assert!(has_text(&elements, "乙正文"));
    assert_eq!(
        text_exact(&elements, "乙正文").text_color,
        Some(color("#14201b"))
    );
    assert!(!has_text(&elements, "正文甲"));
    assert!(
        has_text(&elements, "前言说明。"),
        "preamble stays above the pills"
    );
    assert_eq!(rt.state.session.source(), source);
}

#[test]
fn nested_tabs_groups_stay_markdown_inside_the_outer_tab_body() {
    let root = TempRoot::new("nested-tabs");
    let source = "# 嵌套\n\n\
<!-- tabs -->\n\
# | 外层\n\
外层正文\n\n\
<!-- tabs -->\n\
# | 内层\n\
内层正文\n\
<!-- /tabs -->\n\
\n\
外层尾部\n\
# | 第二\n\
第二正文\n\
<!-- /tabs -->\n";
    root.file("nested.md", source);
    let mut rt = open_in(root.path(), "nested.md");
    assert_eq!(rt.state.session.source(), source);

    let elements = rt.elements();
    let labels: Vec<&str> = tabs(&elements)
        .iter()
        .map(|pill| pill.label.as_deref().unwrap())
        .collect();
    assert_eq!(
        labels,
        ["外层", "第二"],
        "nested tabs headings do not split the outer group"
    );
    assert_eq!(
        elements
            .iter()
            .filter(|element| !element.exiting && element.role == "tablist")
            .count(),
        1,
        "nested groups are not recursively interactive"
    );
    assert!(has_text(&elements, "外层正文"));
    assert!(has_text_containing(&elements, "内层"));
    assert!(has_text(&elements, "内层正文"));
    assert!(has_text(&elements, "外层尾部"));
    assert!(
        elements.iter().all(|element| {
            !element
                .text
                .as_deref()
                .is_some_and(|text| text.contains("<!--"))
        }),
        "comment markers stay hidden by the built-in renderer"
    );
    assert!(!has_text(&elements, "第二正文"));

    rt.click_by_role("tab", "第二");
    pump(&mut rt);
    let elements = rt.elements();
    assert!(has_text(&elements, "第二正文"));
    assert!(!has_text(&elements, "外层正文"));
    assert!(!has_text(&elements, "内层正文"));
    assert_eq!(rt.state.session.source(), source);
}

#[test]
fn tabs_without_marked_headings_and_unclosed_groups_stay_ordinary_markdown() {
    let root = TempRoot::new("tabs-fallback");
    let source = "# 回退\n\n\
<!-- tabs -->\n\
## 普通标题\n\
只有正文\n\
<!-- /tabs -->\n\n\
<!-- tabs -->\n\
# | 未闭合\n\
- 未闭合正文\n";
    root.file("fallback.md", source);
    let rt = open_in(root.path(), "fallback.md");
    assert_eq!(rt.state.session.source(), source);

    let elements = rt.elements();
    assert!(tabs(&elements).is_empty(), "no marked heading → no tabs");
    assert!(rt.find_by_role("tablist", strings::TABLIST).is_err());
    assert_eq!(text_exact(&elements, "普通标题").role, "heading");
    assert!(has_text(&elements, "只有正文"));
    assert!(has_text_containing(&elements, "未闭合"));
    assert!(has_text(&elements, "未闭合正文"));
    assert!(
        elements.iter().all(|element| {
            !element
                .text
                .as_deref()
                .is_some_and(|text| text.contains("<!--"))
        }),
        "comment delimiters are hidden in ordinary Markdown"
    );
    assert!(
        rt.elements()
            .iter()
            .any(|element| element.role == "article")
    );
}

#[test]
fn old_fenced_tabs_and_fold_render_as_ordinary_builtin_code_blocks() {
    let root = TempRoot::new("old-fences");
    let source = "# 旧语法\n\n```tabs\n## 旧标签\n- 旧内容\n```\n\n```fold\n旧摘要\n旧正文\n```\n";
    root.file("old.md", source);
    let rt = open_in(root.path(), "old.md");
    assert_eq!(rt.state.session.source(), source);

    let elements = rt.elements();
    assert!(tabs(&elements).is_empty());
    assert!(elements.iter().all(|element| {
        !element
            .key
            .as_deref()
            .is_some_and(|key| key.starts_with("fold-toggle-"))
    }));
    let panels: Vec<&ElementInfo> = elements
        .iter()
        .filter(|element| element.role == "code" && element.fill == color("#10231c"))
        .collect();
    assert_eq!(panels.len(), 2, "old fences are built-in code blocks");
    for panel in &panels {
        assert!(
            near(panel.radius, 14.0),
            "built-in code radius 14, got {}",
            panel.radius
        );
    }
    let tabs_code = text_containing(&elements, "## 旧标签");
    assert!(tabs_code.text.as_deref().unwrap().contains("- 旧内容"));
    assert_eq!(tabs_code.text_color, Some(color("#e6f1ea")));
    let fold_code = text_containing(&elements, "旧摘要");
    assert!(fold_code.text.as_deref().unwrap().contains("旧正文"));
    assert_eq!(fold_code.text_color, Some(color("#e6f1ea")));
}

#[test]
fn syncing_unchanged_source_preserves_per_block_ui_state() {
    let root = TempRoot::new("state-same-source");
    let source = "<!-- tabs -->\n# | 甲\n- 内容甲\n\n# | 乙\n- 内容乙\n<!-- /tabs -->\n\n<!-- fold -->\n**折叠摘要**\n\n折叠正文\n<!-- /fold -->";
    root.file("state.md", source);
    let mut rt = open_in(root.path(), "state.md");
    rt.click_by_role("tab", "乙");
    pump(&mut rt);
    rt.click_by_role("button", "折叠摘要");
    pump(&mut rt);
    assert_eq!(rt.state.index.blocks.active_tab(0), 1);
    assert!(rt.state.index.blocks.fold_expanded(1));

    // Reopening the same unchanged document syncs an identical source; it is a no-op, so the
    // selected tab and expanded fold survive instead of being cleared.
    rt.click_by_role("button", strings::BACK);
    pump(&mut rt);
    rt.click_by_role("button", "state.md");
    pump(&mut rt);
    assert_eq!(
        rt.state.index.blocks.active_tab(0),
        1,
        "active tab preserved"
    );
    assert!(
        rt.state.index.blocks.fold_expanded(1),
        "expanded fold preserved"
    );
    let elements = rt.elements();
    assert!(by_key(&elements, "tabs-tab-0-1").item_selected);
    assert!(by_key(&elements, "fold-toggle-1").expanded.unwrap_or(false));
    assert!(rt.find("fold-body-1").is_some());
}

#[test]
fn editing_inserting_or_removing_blocks_clears_old_per_block_ui_state() {
    // Inserting a new tabs block before existing blocks shifts every custom-block ordinal; old
    // tab/fold state must not migrate onto the new block at ordinal 0.
    let root = TempRoot::new("state-insert");
    let source = "<!-- tabs -->\n# | 甲\n- 内容甲\n\n# | 乙\n- 内容乙\n<!-- /tabs -->\n\n<!-- fold -->\n**折叠摘要**\n\n折叠正文\n<!-- /fold -->";
    root.file("state.md", source);
    let mut rt = open_in(root.path(), "state.md");
    rt.click_by_role("tab", "乙");
    pump(&mut rt);
    rt.click_by_role("button", "折叠摘要");
    pump(&mut rt);
    assert_eq!(rt.state.index.blocks.active_tab(0), 1);
    assert!(rt.state.index.blocks.fold_expanded(1));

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
    assert!(
        rt.state
            .session
            .source()
            .starts_with("\n\n<!-- tabs -->\n# | 标签一"),
        "new tabs snippet inserted before the old blocks: {:?}",
        &rt.state.session.source()[..rt.state.session.source().len().min(40)]
    );

    rt.click("preview-fab");
    pump(&mut rt);
    assert_eq!(
        rt.state.index.blocks.active_tab(0),
        0,
        "new tabs block defaults to first tab"
    );
    assert!(
        !rt.state.index.blocks.fold_expanded(2),
        "old fold state was cleared"
    );
    let elements = rt.elements();
    assert!(by_key(&elements, "tabs-tab-0-0").item_selected);
    assert!(!by_key(&elements, "tabs-tab-0-1").item_selected);

    // Removing a trailing fold block changes the shape from tabs+fold to tabs only; the old
    // selected tab (ordinal 0, index 1) must not linger when the fold disappears.
    let root = TempRoot::new("state-remove");
    root.file("state.md", source);
    let mut rt = open_in(root.path(), "state.md");
    rt.click_by_role("tab", "乙");
    pump(&mut rt);
    rt.click_by_role("button", "折叠摘要");
    pump(&mut rt);
    assert_eq!(rt.state.index.blocks.active_tab(0), 1);
    rt.click_by_role("button", strings::SOURCE);
    pump(&mut rt);
    ensure_editor_focused(&mut rt);
    let fold_block_len = "\n\n<!-- fold -->\n**折叠摘要**\n\n折叠正文\n<!-- /fold -->"
        .chars()
        .count();
    for _ in 0..fold_block_len {
        press_key(&mut rt, rune::Key::Backspace);
    }
    rt.click("preview-fab");
    pump(&mut rt);
    assert_eq!(
        rt.state.session.source(),
        "<!-- tabs -->\n# | 甲\n- 内容甲\n\n# | 乙\n- 内容乙\n<!-- /tabs -->"
    );
    assert_eq!(
        rt.state.index.blocks.active_tab(0),
        0,
        "tabs selection resets after a block is removed"
    );
    let elements = rt.elements();
    assert!(by_key(&elements, "tabs-tab-0-0").item_selected);
    assert!(!by_key(&elements, "tabs-tab-0-1").item_selected);
}

#[test]
fn malformed_unknown_and_broken_groups_degrade_without_crashing() {
    let rt = open_fixture("malformed.md");
    let on_disk = fixture_text("malformed.md");
    assert_eq!(
        rt.state.session.source(),
        on_disk,
        "source is never rewritten"
    );

    let elements = rt.elements();
    let h1 = text_exact(&elements, "围栏回退");
    assert_eq!(h1.role, "heading");
    assert_eq!(h1.level, Some(1));

    // Only the well-formed comment-delimited tabs group became a tabs block.
    let pills = tabs(&elements);
    assert_eq!(pills.len(), 1, "malformed groups must not produce tabs");
    assert_eq!(pills[0].label.as_deref(), Some("有效"));
    assert!(pills[0].item_selected);
    assert!(has_text(&elements, "正常内容"));
    assert_eq!(
        elements
            .iter()
            .filter(|element| element.role == "tablist")
            .count(),
        1
    );
    for bad_label in ["普通标题", "未闭合", "有效列表"] {
        assert!(
            rt.find_by_role("tab", bad_label).is_err(),
            "{bad_label:?} is not a tab"
        );
    }

    // Old fences and unknown fences stay built-in fenced code blocks with code ink.
    for (needle, also_expected) in [
        ("## 旧语法标签", &["旧围栏应显示为普通代码块"][..]),
        ("旧折叠摘要", &["旧折叠正文"][..]),
        ("未知语言的代码", &[][..]),
    ] {
        let code = text_containing(&elements, needle);
        let text = code.text.as_deref().unwrap();
        for expected in also_expected {
            assert!(
                text.contains(expected),
                "fallback code text {text:?} should contain {expected:?}"
            );
        }
        assert_eq!(
            code.text_color,
            Some(color("#e6f1ea")),
            "built-in code ink for {needle:?}"
        );
    }
    let panels: Vec<&ElementInfo> = elements
        .iter()
        .filter(|element| element.role == "code" && element.fill == color("#10231c"))
        .collect();
    assert_eq!(panels.len(), 3, "three built-in code panels");
    for panel in &panels {
        assert!(near(panel.radius, 14.0), "built-in code panel radius");
    }

    // A closed group with no marked heading falls back to ordinary Markdown: comments hidden,
    // headings and body readable; unclosed group at EOF falls back to ordinary Markdown too.
    assert_eq!(
        rt.find_by_role("heading", "普通标题")
            .expect("formatting heading remains a heading")
            .level,
        Some(2)
    );
    assert!(has_text(&elements, "没有分节标题"));
    assert!(has_text(&elements, "只是普通文本"));
    assert!(has_text_containing(&elements, "未闭合"));
    assert!(has_text(&elements, "这行应留在普通 Markdown 里"));
    assert!(elements.iter().all(|element| {
        !element
            .text
            .as_deref()
            .is_some_and(|text| text.contains("<!--"))
    }));

    // A document with only malformed/unclosed groups stays plain Markdown: no tab roles.
    let root = TempRoot::new("malformed-only");
    let source = "# 纯回退\n\n<!-- tabs -->\n## 分节\n正文在分节前\n<!-- /tabs -->\n\n<!-- tabs -->\n# | 未闭合\n正文\n";
    root.file("bad.md", source);
    let rt = open_in(root.path(), "bad.md");
    assert_eq!(rt.state.session.source(), source);
    let elements = rt.elements();
    assert!(tabs(&elements).is_empty());
    assert_eq!(text_exact(&elements, "纯回退").role, "heading");
    assert_eq!(text_exact(&elements, "分节").role, "heading");
    assert!(has_text(&elements, "正文在分节前"));
    assert!(has_text(&elements, "正文"));
    assert!(
        rt.elements()
            .iter()
            .any(|element| element.role == "article")
    );
}

#[test]
fn tabs_render_first_section_by_default_in_study_pills() {
    let rt = open_fixture("tabs.md");
    let on_disk = fixture_text("tabs.md");
    assert_eq!(
        rt.state.session.doc().map(|doc| doc.name.as_str()),
        Some("tabs.md")
    );
    assert_eq!(
        rt.state.session.source(),
        on_disk,
        "source is read verbatim, never rewritten"
    );

    let elements = rt.elements();

    // Standard Markdown around and between the tabs groups renders as before.
    let h1 = text_exact(&elements, "周末露营清单");
    assert_eq!(h1.role, "heading");
    assert_eq!(h1.level, Some(1));
    let intro = text_containing(&elements, "周四晚出发");
    assert!(intro.text.as_deref().unwrap().contains("提前标好路线"));
    assert!(!intro.text.as_deref().unwrap().contains("**"));
    for outside in [
        "中间说明：以上清单按类别收拢。",
        "行程结束，记得把垃圾带走。",
    ] {
        assert!(
            has_text(&elements, outside),
            "Markdown outside tabs groups stays visible: {outside:?}"
        );
    }

    // Two tabs blocks → two tablists; five pills in source order; preamble renders above pills.
    let tablists: Vec<&ElementInfo> = elements
        .iter()
        .filter(|element| element.role == "tablist")
        .collect();
    assert_eq!(tablists.len(), 2, "one tablist per tabs block");
    for tablist in &tablists {
        assert_eq!(tablist.label.as_deref(), Some(strings::TABLIST));
        assert!(tablist.rect[2] > 200.0, "tab strip spans the card width");
    }
    let preamble = text_exact(&elements, "出发前先按露营区域收拾，下面分三类清单。");
    assert!(
        preamble.rect[1] + preamble.rect[3] <= tablists[0].rect[1] + 0.5,
        "preamble renders above the first strip"
    );
    let pills = tabs(&elements);
    let labels: Vec<&str> = pills.iter().filter_map(|e| e.label.as_deref()).collect();
    assert_eq!(labels, ["装备", "食物", "应急", "出发前", "到达后"]);
    for pill in &pills {
        assert!(pill.focusable, "tab {:?} is keyboard focusable", pill.label);
        assert!(pill.rect[3] >= 28.0, "pill {:?} tall enough", pill.label);
        assert!(
            pill.radius >= pill.rect[3] / 2.0 - 0.5,
            "pill is fully rounded"
        );
    }

    // Default: first section of each block is selected.
    assert!(tab(&elements, "装备").item_selected);
    assert!(!tab(&elements, "食物").item_selected);
    assert!(!tab(&elements, "应急").item_selected);
    assert!(tab(&elements, "出发前").item_selected);
    assert!(!tab(&elements, "到达后").item_selected);

    // 书房 C pills: selected = accent fill #0e6b4f + on-accent text #ffffff;
    // unselected = accent-surface fill #e1eee7 + accent text #0e6b4f.
    assert_eq!(tab(&elements, "装备").fill, color("#0e6b4f"));
    assert_eq!(
        text_exact(&elements, "装备").text_color,
        Some(color("#ffffff"))
    );
    assert_eq!(tab(&elements, "食物").fill, color("#e1eee7"));
    assert_eq!(
        text_exact(&elements, "食物").text_color,
        Some(color("#0e6b4f"))
    );
    assert_eq!(tab(&elements, "出发前").fill, color("#0e6b4f"));
    assert_eq!(tab(&elements, "到达后").fill, color("#e1eee7"));

    // Strip is horizontal: pills share a baseline and advance left to right.
    let y = tab(&elements, "装备").rect[1];
    assert!(near(tab(&elements, "食物").rect[1], y));
    assert!(near(tab(&elements, "应急").rect[1], y));
    assert!(
        tab(&elements, "装备").rect[0] < tab(&elements, "食物").rect[0]
            && tab(&elements, "食物").rect[0] < tab(&elements, "应急").rect[0]
    );

    // Panels: white paper cards with hairline border, below their pill strips.
    let panels: Vec<&ElementInfo> = elements
        .iter()
        .filter(|element| element.role == "tabpanel")
        .collect();
    assert_eq!(panels.len(), 2);
    for panel in &panels {
        assert_eq!(panel.label.as_deref(), Some(strings::TAB_PANEL));
        assert_eq!(panel.fill, color("#fbfcf9"));
        assert_eq!(panel.border_color, Some(color("#dde4dc")));
        assert!(panel.radius >= 14.0, "panel radius {}", panel.radius);
    }
    assert!(
        tablists[0].rect[1] + tablists[0].rect[3] <= panels[0].rect[1] + 0.5,
        "first panel sits below the first strip"
    );

    // Body of the selected sections renders as standard Markdown (bullet/ordered lists);
    // unselected sections are not in the tree.
    let listitems = elements
        .iter()
        .filter(|element| element.role == "listitem")
        .count();
    assert_eq!(listitems, 5, "3 items in 装备 + 2 items in 出发前");
    for shown in ["帐篷 ×1", "睡袋 ×4", "头灯 ×2", "检查门窗", "给相机充电"] {
        assert!(
            has_text(&elements, shown),
            "selected section body shows {shown:?}"
        );
    }
    for hidden in [
        "面包、鸡蛋",
        "水 2L ×3",
        "气罐 ×1",
        "代码里的清单",
        "急救包",
        "哨子",
        "保温毯",
        "先搭帐篷",
        "再烧水",
    ] {
        assert!(
            !has_text_containing(&elements, hidden),
            "unselected section content is not rendered: {hidden:?}"
        );
    }
    assert!(
        elements.iter().all(|element| !element
            .text
            .as_deref()
            .is_some_and(|text| text.contains("## | 不是标签"))),
        "fenced heading inside unselected tab stays hidden with its tab"
    );

    // Section titles are tab labels only, never duplicated as Markdown headings in the body.
    for title in ["装备", "食物", "应急", "出发前", "到达后"] {
        assert!(
            rt.find_by_role("heading", title).is_err(),
            "section title {title:?} must not render as heading"
        );
    }
    assert_eq!(
        elements
            .iter()
            .filter(|element| element.text.as_deref() == Some("装备"))
            .count(),
        1,
        "装备 appears once, as its pill label"
    );

    // Accessibility roles are exposed with zh-CN names; both blocks are present in the a11y tree.
    assert!(rt.find_by_role("tab", "装备").is_ok());
    assert_eq!(rt.find_all_by_role("tablist", strings::TABLIST).len(), 2);
    assert_eq!(rt.find_all_by_role("tabpanel", strings::TAB_PANEL).len(), 2);
    let a11y = rt.accessibility_json().to_string();
    assert!(a11y.contains(strings::TABLIST));
    assert!(a11y.contains(strings::TAB_PANEL));
    assert!(a11y.contains("\"selected\""));
}

#[test]
fn tapping_tabs_switches_body_and_keeps_source_untouched() {
    let mut rt = open_fixture("tabs.md");
    let before = rt.state.session.source().to_owned();
    let on_disk = fixture_text("tabs.md");
    assert_eq!(before, on_disk);

    // Tap 食物 in the first block.
    rt.click_by_role("tab", "食物");
    pump(&mut rt);
    let elements = rt.elements();

    for shown in ["面包、鸡蛋", "水 2L ×3", "气罐 ×1", "代码里的清单"] {
        assert!(
            has_text_containing(&elements, shown),
            "switched section shows {shown:?}"
        );
    }
    let code = text_containing(&elements, "代码里的清单");
    assert!(
        code.text.as_deref().unwrap().contains("## | 不是标签"),
        "fenced heading inside the switched tab stays code, not a section"
    );
    assert_eq!(
        tabs(&elements).len(),
        5,
        "content heading in the fenced block did not add a tab"
    );
    for hidden in ["帐篷 ×1", "睡袋 ×4", "头灯 ×2", "急救包", "哨子", "保温毯"] {
        assert!(
            !has_text(&elements, hidden),
            "previous/other section content is gone: {hidden:?}"
        );
    }

    // Pills keep stable keys and swap selected styling/state.
    assert_eq!(
        by_key(&elements, "tabs-tab-0-0").label.as_deref(),
        Some("装备")
    );
    assert_eq!(
        by_key(&elements, "tabs-tab-0-1").label.as_deref(),
        Some("食物")
    );
    let food = tab(&elements, "食物");
    let gear = tab(&elements, "装备");
    assert!(food.item_selected);
    assert!(!gear.item_selected);
    assert_eq!(food.fill, color("#0e6b4f"));
    assert_eq!(gear.fill, color("#e1eee7"));
    assert_eq!(
        text_exact(&elements, "食物").text_color,
        Some(color("#ffffff"))
    );
    assert_eq!(
        text_exact(&elements, "装备").text_color,
        Some(color("#0e6b4f"))
    );

    // Second tabs block is independent and still on its first section.
    assert!(tab(&elements, "出发前").item_selected);
    assert!(!tab(&elements, "到达后").item_selected);
    assert!(has_text(&elements, "检查门窗"));
    assert!(!has_text(&elements, "先搭帐篷"));
    assert_eq!(rt.state.index.blocks.active_tab(0), 1);
    assert_eq!(rt.state.index.blocks.active_tab(1), 0);

    // Tap 到达后 in the second block; the first block stays on 食物.
    rt.click_by_role("tab", "到达后");
    pump(&mut rt);
    let elements = rt.elements();
    assert!(has_text(&elements, "先搭帐篷"));
    assert!(has_text(&elements, "再烧水"));
    assert!(!has_text(&elements, "检查门窗"));
    assert!(!has_text(&elements, "给相机充电"));
    assert!(has_text(&elements, "面包、鸡蛋"));
    assert!(!has_text(&elements, "帐篷 ×1"));
    assert!(tab(&elements, "食物").item_selected);
    assert!(tab(&elements, "到达后").item_selected);
    assert_eq!(rt.state.index.blocks.active_tab(0), 1);
    assert_eq!(rt.state.index.blocks.active_tab(1), 1);

    // Switch the first block back to 装备; the second block keeps its own selection.
    rt.click_by_role("tab", "装备");
    pump(&mut rt);
    let elements = rt.elements();
    assert!(has_text(&elements, "帐篷 ×1"));
    assert!(!has_text(&elements, "面包、鸡蛋"));
    assert!(has_text(&elements, "先搭帐篷"));
    assert!(tab(&elements, "装备").item_selected);
    assert!(tab(&elements, "到达后").item_selected);
    assert_eq!(rt.state.index.blocks.active_tab(0), 0);
    assert_eq!(rt.state.index.blocks.active_tab(1), 1);

    // Re-tapping the already active pill is safe and changes nothing.
    rt.click_by_role("tab", "装备");
    pump(&mut rt);
    assert_eq!(rt.state.index.blocks.active_tab(0), 0);

    // Pure UI state: in-memory source and the file on disk are byte-identical.
    assert_eq!(
        rt.state.session.source(),
        before,
        "tab switching never edits source"
    );
    assert_eq!(
        std::fs::read_to_string(fixture_path("tabs.md")).unwrap(),
        on_disk,
        "tab switching never writes the file"
    );
}

#[test]
fn block_markers_inside_plain_fenced_code_are_ignored() {
    let root = TempRoot::new("markers-in-fence");
    let source = "# 代码里的标记\n\n```md\n<!-- tabs -->\n# | 假标签\n<!-- /tabs -->\n<!-- fold -->\n**假摘要**\n<!-- /fold -->\n```\n\n结尾段落。\n";
    root.file("fence.md", source);
    let rt = open_in(root.path(), "fence.md");
    assert_eq!(rt.state.session.source(), source);
    let elements = rt.elements();
    assert!(tabs(&elements).is_empty(), "fence markers do not open tabs");
    assert!(
        elements.iter().all(|element| !element
            .key
            .as_deref()
            .is_some_and(|key| key.starts_with("fold-toggle-"))),
        "fence markers do not open folds"
    );
    let code = text_containing(&elements, "<!-- tabs -->");
    let text = code.text.as_deref().unwrap();
    assert!(text.contains("<!-- /tabs -->"));
    assert!(text.contains("**假摘要**"));
    assert_eq!(code.text_color, Some(color("#e6f1ea")));
    assert!(has_text(&elements, "结尾段落。"));
}

#[test]
fn tabs_do_not_split_on_headings_inside_list_items() {
    let root = TempRoot::new("tabs-lists");
    let source = r#"# 列表里的标题

<!-- tabs -->
# | 无序甲
- 列表项
  ## | 无序乙
- 无序正文
<!-- /tabs -->

<!-- tabs -->
# | 有序甲
1. 有序项
   # | 有序乙
2. 有序正文
<!-- /tabs -->

<!-- tabs -->
# | 嵌套甲
- 外层项
  - 内层项
    内层续行
  ## | 嵌套乙
- 嵌套正文
<!-- /tabs -->

<!-- tabs -->
# | 懒甲
- 列表项
懒续行
  ## | 懒乙
- 懒正文
<!-- /tabs -->

<!-- tabs -->
# | 空行甲
- 列表项

  ## | 空行乙

- 空行正文
<!-- /tabs -->
"#;
    root.file("lists.md", source);
    let rt = open_in(root.path(), "lists.md");
    assert_eq!(rt.state.session.source(), source);

    let elements = rt.elements();
    let labels: Vec<&str> = tabs(&elements)
        .iter()
        .map(|pill| pill.label.as_deref().unwrap())
        .collect();
    assert_eq!(
        labels,
        ["无序甲", "有序甲", "嵌套甲", "懒甲", "空行甲"],
        "list-continuation headings stay inside the current tab body"
    );
    for label in ["无序乙", "有序乙", "嵌套乙", "懒乙", "空行乙"] {
        assert!(
            rt.find_by_role("tab", label).is_err(),
            "heading inside a list must not become a tab: {label:?}"
        );
    }
    for body in ["无序正文", "有序正文", "嵌套正文", "懒正文", "空行正文"] {
        assert!(
            has_text(&elements, body),
            "list body text stays visible in its tab: {body:?}"
        );
    }
    assert_eq!(rt.state.session.source(), source);
}

#[test]
fn tabs_still_split_on_top_level_leading_space_headings() {
    let root = TempRoot::new("tabs-leading-spaces");
    let source = r#"# 行首空格

<!-- tabs -->
   # | 三格甲
三格正文

  ## | 两格乙
两格正文

 # | 一格丙
一格正文
<!-- /tabs -->
"#;
    root.file("spaces.md", source);
    let mut rt = open_in(root.path(), "spaces.md");
    assert_eq!(rt.state.session.source(), source);
    let elements = rt.elements();
    let labels: Vec<&str> = tabs(&elements)
        .iter()
        .map(|pill| pill.label.as_deref().unwrap())
        .collect();
    assert_eq!(labels, ["三格甲", "两格乙", "一格丙"]);
    assert!(has_text(&elements, "三格正文"));

    rt.click_by_role("tab", "两格乙");
    pump(&mut rt);
    let elements = rt.elements();
    assert!(has_text(&elements, "两格正文"));
    assert!(!has_text(&elements, "三格正文"));
    assert_eq!(rt.state.session.source(), source);
}

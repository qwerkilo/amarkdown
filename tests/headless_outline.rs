//! P1 阅读与导航: document outline sheet, heading jumps, and `[TOC]` blocks, driven through
//! the single headless Rune app seam.

mod common;

use common::*;

use amarkdown::strings;
use rune::Key;

fn tap_key(rt: &mut rune::Runtime<amarkdown::State>, key: &str) {
    rt.click(key);
    advance(rt, 0.35);
}

fn outline_buttons(rt: &rune::Runtime<amarkdown::State>) -> Vec<(String, [f32; 4])> {
    let elements = rt.elements();
    let mut entries: Vec<(usize, String, [f32; 4])> = elements
        .iter()
        .filter(|element| {
            !element.exiting
                && element.role == "button"
                && element
                    .key
                    .as_deref()
                    .is_some_and(|key| key.starts_with("outline-entry-"))
        })
        .map(|element| {
            let index = element
                .key
                .as_deref()
                .and_then(|key| key.strip_prefix("outline-entry-"))
                .and_then(|index| index.parse::<usize>().ok())
                .expect("outline entry key carries its source order index");
            let name = element
                .accessible_name
                .clone()
                .or_else(|| element.label.clone())
                .unwrap_or_default();
            (index, name, element.rect)
        })
        .collect();
    entries.sort_by_key(|(index, _, _)| *index);
    entries
        .into_iter()
        .map(|(_, name, rect)| (name, rect))
        .collect()
}

const OUTLINE_DOC: &str = "# 山间指南\n\n\
## **重点**与`code`\n\n\
### 链接 [文档](https://example.com/doc)\n\n\
#### 使用 `code_name` 示例 ##\n\n\
Setext 一级\n\
===========\n\n\
Setext 二级\n\
-----------\n\n\
> # 引用内标题\n\n\
- # 列表内标题\n\n\
```md\n\
# 代码围栏标题\n\
[TOC]\n\
```\n\n\
<!--\n\
# 注释内标题\n\
-->\n\n\
<!-- tabs -->\n\
# | 标签一\n\
## 标签内容标题\n\
正文。\n\
<!-- /tabs -->\n\n\
<!-- fold -->\n\
## 折叠摘要\n\
正文。\n\
<!-- /fold -->\n";

#[test]
fn outline_sheet_lists_cleaned_top_level_headings_and_closes() {
    let root = TempRoot::new("outline-sheet");
    root.file("guide.md", OUTLINE_DOC);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "guide.md");

    // Preview top bar: back + 大纲 round buttons (no old 更多 control on documents).
    let elements = rt.elements();
    let outline_button = by_key(&elements, "nav-outline").clone();
    assert_eq!(outline_button.role, "button");
    assert_eq!(outline_button.label.as_deref(), Some(strings::OUTLINE));
    assert_eq!(
        outline_button.accessible_name.as_deref(),
        Some(strings::OUTLINE)
    );
    assert!(outline_button.focusable);
    assert!(rt.find_by_role("button", strings::OUTLINE).is_ok());
    assert!(rt.find_by_role("button", strings::MORE).is_err());

    tap_key(&mut rt, "nav-outline");
    let dialog = rt
        .find_by_role("dialog", strings::OUTLINE)
        .expect("outline sheet dialog opens");
    assert_eq!(dialog.accessible_name.as_deref(), Some(strings::OUTLINE));
    assert!(has_text(&rt.elements(), strings::OUTLINE));

    let expected = [
        ("山间指南", 1usize),
        ("重点与code", 2),
        ("链接 文档", 3),
        ("使用 code_name 示例", 4),
        ("Setext 一级", 1),
        ("Setext 二级", 2),
    ];
    let entries = outline_buttons(&rt);
    assert_eq!(
        entries
            .iter()
            .map(|(name, _)| name.as_str())
            .collect::<Vec<_>>(),
        expected.iter().map(|(name, _)| *name).collect::<Vec<_>>(),
        "outline keeps top-level ATX + Setext headings in order with plain display text"
    );
    for pair in entries.windows(2) {
        assert!(
            pair[1].1[1] > pair[0].1[1],
            "outline entries stack in source order: {:?} then {:?}",
            pair[0],
            pair[1]
        );
    }
    // Indentation increases with heading level (level 4 deeper than level 1); the text of each
    // entry is placed further right as the heading level deepens.
    let indent_x = |index: usize| {
        rt.elements()
            .into_iter()
            .find(|element| {
                element.key.as_deref() == Some(format!("outline-text-{index}").as_str())
            })
            .unwrap_or_else(|| panic!("outline text {index}"))
            .rect[0]
    };
    assert!(
        indent_x(1) > indent_x(0),
        "level 2 indented more than level 1"
    );
    assert!(
        indent_x(2) > indent_x(1),
        "level 3 indented more than level 2"
    );
    assert!(
        indent_x(3) > indent_x(2),
        "level 4 indented more than level 3"
    );
    assert!(indent_x(4) < indent_x(1), "back to a level 1 heading");
    assert!(indent_x(5) > indent_x(4), "level 2 indented under level 1");

    // Excluded contexts: blockquote, list, fenced code, HTML comment, tabs, fold.
    for excluded in [
        "引用内标题",
        "列表内标题",
        "代码围栏标题",
        "注释内标题",
        "标签一",
        "标签内容标题",
        "折叠摘要",
    ] {
        assert!(
            !entries.iter().any(|(name, _)| name == excluded),
            "outline must exclude {excluded:?}"
        );
    }

    // Escape closes the sheet and returns focus to its trigger.
    press_key(&mut rt, Key::Escape);
    advance(&mut rt, 0.35);
    assert!(rt.find_by_role("dialog", strings::OUTLINE).is_err());
    assert!(
        rt.find("outline-sheet").is_none(),
        "outline sheet unmounts after Escape"
    );
    let trigger = rt
        .elements()
        .into_iter()
        .find(|element| element.key.as_deref() == Some("nav-outline"))
        .expect("preview outline trigger");
    assert!(trigger.focused, "closing the sheet restores focus to 大纲");

    // Close button closes too.
    tap_key(&mut rt, "nav-outline");
    assert!(rt.find_by_role("dialog", strings::OUTLINE).is_ok());
    let close = rt
        .find_by_role("button", strings::CLOSE)
        .expect("outline sheet close button");
    assert!(close.focusable);
    rt.click_by_role("button", strings::CLOSE);
    advance(&mut rt, 0.35);
    assert!(rt.find_by_role("dialog", strings::OUTLINE).is_err());

    // Tapping the scrim outside the sheet closes it.
    tap_key(&mut rt, "nav-outline");
    assert!(rt.find_by_role("dialog", strings::OUTLINE).is_ok());
    rt.pointer_down(5.0, 5.0);
    rt.pointer_up(5.0, 5.0);
    advance(&mut rt, 0.35);
    assert!(
        rt.find_by_role("dialog", strings::OUTLINE).is_err(),
        "scrim tap dismisses the outline sheet"
    );
}

#[test]
fn outline_sheet_empty_state_and_edit_jump_sets_caret_and_focus() {
    let root = TempRoot::new("outline-jump");
    let filler = "这是一段用于让文档足够长的正文，方便验证滚动跳转。\n\n".repeat(40);
    let source = format!("# 开头\n\n{filler}## 目标小节\n\n正文收尾。\n");
    root.file("long.md", &source);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "long.md");

    // Preview jump: tapping the heading entry closes the sheet and scrolls the far heading
    // into view.
    assert_eq!(
        rt.scroll_offset_f64("preview-scroll")
            .map(|(_, y)| y)
            .unwrap_or(0.0),
        0.0
    );
    tap_key(&mut rt, "nav-outline");
    let entries = outline_buttons(&rt);
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[1].0, "目标小节");
    rt.click_by_role("button", "目标小节");
    advance(&mut rt, 1.0);
    assert!(
        rt.find_by_role("dialog", strings::OUTLINE).is_err(),
        "choosing a heading closes the outline sheet"
    );
    let offset = rt
        .scroll_offset_f64("preview-scroll")
        .map(|(_, y)| y)
        .unwrap_or(0.0);
    assert!(offset > 200.0, "jump scrolled the preview down: {offset}");

    // Edit screen: top bar has 查找 + 大纲; choosing an entry collapses the sheet, places the
    // editor caret at the heading's source offset and focuses the editor.
    tap(&mut rt, "edit-fab");
    let elements = rt.elements();
    let find_button = by_key(&elements, "edit-find");
    assert_eq!(find_button.role, "button");
    assert_eq!(find_button.label.as_deref(), Some(strings::FIND));
    assert_eq!(find_button.accessible_name.as_deref(), Some(strings::FIND));
    assert!(find_button.focusable);
    let outline_button = by_key(&elements, "edit-outline");
    assert_eq!(outline_button.role, "button");
    assert_eq!(outline_button.label.as_deref(), Some(strings::OUTLINE));
    assert!(outline_button.focusable);

    tap_key(&mut rt, "edit-outline");
    assert!(rt.find_by_role("dialog", strings::OUTLINE).is_ok());
    rt.click_by_role("button", "目标小节");
    advance(&mut rt, 0.4);
    assert!(rt.find_by_role("dialog", strings::OUTLINE).is_err());
    let editor = rt
        .find_by_role("textbox", strings::EDITOR_LABEL)
        .expect("source editor");
    assert!(editor.focused, "jump focuses the Markdown source editor");
    let expected_offset = source.find("## 目标小节").expect("heading offset");
    assert_eq!(
        rt.state.session.editor().range(),
        (expected_offset, expected_offset),
        "caret sits at the heading's source byte offset"
    );
    type_text(&mut rt, "注");
    assert!(
        rt.state.session.source().contains("注## 目标小节"),
        "typing replaces at the jumped caret: {:?}",
        rt.state.session.source()
    );

    // Empty outline: a note without top-level headings shows the empty copy and no entries.
    let empty = TempRoot::new("outline-empty");
    empty.file("plain.md", "只有正文，没有任何标题。\n\n> # 引用不算\n");
    let mut rt = launch_in(empty.path());
    open_doc(&mut rt, "plain.md");
    tap_key(&mut rt, "nav-outline");
    assert!(rt.find_by_role("dialog", strings::OUTLINE).is_ok());
    assert!(
        has_text(&rt.elements(), strings::OUTLINE_EMPTY),
        "empty outline shows 没有标题"
    );
    assert!(rt.find_by_role("status", strings::OUTLINE_EMPTY).is_ok());
    assert!(
        outline_buttons(&rt).is_empty(),
        "no heading entries in an empty outline"
    );
}

fn button_count_named(rt: &rune::Runtime<amarkdown::State>, name: &str) -> usize {
    rt.elements()
        .iter()
        .filter(|element| {
            !element.exiting
                && element.role == "button"
                && element.accessible_name.as_deref() == Some(name)
        })
        .count()
}

fn has_toc_block(rt: &rune::Runtime<amarkdown::State>) -> bool {
    rt.elements().iter().any(|element| {
        !element.exiting
            && element
                .key
                .as_deref()
                .is_some_and(|key| key.starts_with("toc-block-"))
    })
}

#[test]
fn toc_renders_clickable_nested_lists_and_source_marker_stays_literal_in_edit() {
    let filler = "用于撑开页面高度的段落文字。\n\n".repeat(30);
    let source = format!(
        "# 总览\n\n[TOC]\n\n## 第一节\n\n{filler}[TOC]\n\n### 细节\n\n更多正文。\n\n## 第二节\n\n结束。\n"
    );
    let root = TempRoot::new("toc");
    root.file("toc.md", &source);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "toc.md");

    let elements = rt.elements();
    assert!(by_key(&elements, "toc-block-0").rect[3] >= 0.0);
    assert!(by_key(&elements, "toc-block-1").rect[3] >= 0.0);
    assert!(
        !has_text(&elements, "[TOC]"),
        "recognised [TOC] markers are not rendered as text"
    );
    for heading in ["总览", "第一节", "细节", "第二节"] {
        assert_eq!(
            button_count_named(&rt, heading),
            2,
            "both [TOC] blocks list {heading:?}"
        );
    }
    // Nested indentation by heading level inside the first TOC.
    let elements = rt.elements();
    let entry_0 = by_key(&elements, "toc-0-item-0").clone();
    assert!(entry_0.role == "button" && entry_0.focusable);
    let toc_x = |index: usize| {
        rt.elements()
            .into_iter()
            .find(|element| element.key.as_deref() == Some(format!("toc-0-text-{index}").as_str()))
            .unwrap_or_else(|| panic!("toc text {index}"))
            .rect[0]
    };
    assert!(toc_x(1) > toc_x(0), "level 2 TOC entry indented");
    assert!(toc_x(2) > toc_x(1), "level 3 TOC entry indented");
    assert!(
        toc_x(3) > toc_x(0) && toc_x(3) < toc_x(2),
        "level 2 after level 3"
    );

    // Clicking the last entry scrolls the preview to that heading.
    let before = rt
        .scroll_offset_f64("preview-scroll")
        .map(|(_, y)| y)
        .unwrap_or(0.0);
    rt.click("toc-0-item-3");
    advance(&mut rt, 1.0);
    let after = rt
        .scroll_offset_f64("preview-scroll")
        .map(|(_, y)| y)
        .unwrap_or(0.0);
    assert!(
        after > before + 200.0,
        "TOC jump scrolled preview: {before} -> {after}"
    );

    // Edit mode keeps the literal [TOC] markers in the source buffer.
    tap(&mut rt, "edit-fab");
    let text = textbox_text(&rt);
    assert!(text.contains("[TOC]\n\n## 第一节"));
    assert!(text.contains("[TOC]\n\n### 细节"));
}

#[test]
fn toc_ignores_inline_misplaced_and_custom_block_markers_and_handles_no_headings() {
    let source = "前文 [TOC] 后文\n\n\
[TOC]\n\
不是独立段落\n\n\
> [TOC]\n\n\
- [TOC]\n\n\
```\n\
[TOC]\n\
```\n\n\
<!-- tabs -->\n\
# | 标签\n\
[TOC]\n\
<!-- /tabs -->\n\n\
<!-- fold -->\n\
**摘要**\n\
[TOC]\n\
<!-- /fold -->\n";
    let root = TempRoot::new("toc-misplaced");
    root.file("misplaced.md", source);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "misplaced.md");
    assert!(
        !has_toc_block(&rt),
        "misplaced [TOC] text stays literal and never becomes a TOC block"
    );
    let elements = rt.elements();
    let literal_markers = elements
        .iter()
        .filter(|element| {
            !element.exiting
                && element
                    .text
                    .as_deref()
                    .is_some_and(|text| text.contains("[TOC]"))
        })
        .count();
    assert!(
        literal_markers >= 2,
        "[TOC] remains visible literal text in quote/list/code/custom bodies ({literal_markers})"
    );

    // Standalone [TOC] in a document with no headings renders an empty, zero-height block.
    let empty = TempRoot::new("toc-no-headings");
    empty.file("plain.md", "[TOC]\n\n只有正文。\n");
    let mut rt = launch_in(empty.path());
    open_doc(&mut rt, "plain.md");
    let elements = rt.elements();
    assert!(
        !has_text(&elements, "[TOC]"),
        "the marker is never shown even with no headings"
    );
    let block = by_key(&elements, "toc-block-0");
    assert!(
        block.rect[3] <= 0.5,
        "no-heading TOC occupies zero height: {:?}",
        block.rect
    );
    assert_eq!(button_count_named(&rt, "总览"), 0);

    // A [TOC] line underlined as a Setext heading is a heading, not a TOC marker.
    let setext = TempRoot::new("toc-setext");
    setext.file("setext.md", "[TOC]\n---\n\n正文。\n");
    let mut rt = launch_in(setext.path());
    open_doc(&mut rt, "setext.md");
    assert!(
        !has_toc_block(&rt),
        "[TOC] with a Setext underline is a heading"
    );
    tap_key(&mut rt, "nav-outline");
    let entries = outline_buttons(&rt);
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].0, "[TOC]");
}

#[test]
fn outline_sheet_list_scrolls_for_long_outlines_and_jumps_to_setext_headings() {
    let root = TempRoot::new("outline-scroll");
    let mut source = String::new();
    for index in 0..36 {
        source.push_str(&format!("## 小节 {index:02}\n\n正文 {index:02}。\n\n"));
    }
    source.push_str("Setext 尾部\n===========\n\n结尾正文。\n");
    root.file("long-outline.md", &source);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "long-outline.md");

    tap_key(&mut rt, "nav-outline");
    assert_eq!(outline_buttons(&rt).len(), 37);
    let list = by_key(&rt.elements(), "outline-list").clone();
    assert!(
        list.rect[3] < 360.0,
        "the outline sheet list is bounded inside the card: {:?}",
        list.rect
    );
    let max_y = rt
        .scroll_max_f64("outline-list")
        .map(|(_, y)| y)
        .unwrap_or(0.0);
    assert!(
        max_y > 100.0,
        "long outline list has a real scroll range: {max_y}"
    );
    rt.set_wheel_glide(false);
    let cx = list.rect[0] + list.rect[2] / 2.0;
    let cy = list.rect[1] + list.rect[3] / 2.0;
    rt.wheel(cx, cy, -240.0);
    rt.frame(1.0 / 60.0);
    advance(&mut rt, 0.05);
    let offset = rt
        .scroll_offset_f64("outline-list")
        .map(|(_, y)| y)
        .unwrap_or(0.0);
    assert!(
        offset > 0.0,
        "wheel scrolls the outline heading list: {offset}"
    );

    // Scroll to the trailing entry then jump to the Setext heading: preview scrolls, editor
    // caret lands at the Setext heading's first line offset.
    for _ in 0..30 {
        let elements = rt.elements();
        let entry = by_key(&elements, "outline-entry-36").clone();
        if entry.rect[1] + entry.rect[3] <= list.rect[1] + list.rect[3] + 1.0 {
            break;
        }
        rt.wheel(cx, cy, -240.0);
        rt.frame(1.0 / 60.0);
        advance(&mut rt, 0.02);
    }
    rt.click_by_role("button", "Setext 尾部");
    advance(&mut rt, 1.0);
    assert!(rt.find_by_role("dialog", strings::OUTLINE).is_err());
    let preview_scroll = rt
        .scroll_offset_f64("preview-scroll")
        .map(|(_, y)| y)
        .unwrap_or(0.0);
    assert!(
        preview_scroll > 200.0,
        "Setext heading jump scrolled the preview: {preview_scroll}"
    );

    tap(&mut rt, "edit-fab");
    tap_key(&mut rt, "edit-outline");
    let list = by_key(&rt.elements(), "outline-list").clone();
    let cx = list.rect[0] + list.rect[2] / 2.0;
    let cy = list.rect[1] + list.rect[3] / 2.0;
    for _ in 0..30 {
        let elements = rt.elements();
        let entry = by_key(&elements, "outline-entry-36").clone();
        if entry.rect[1] + entry.rect[3] <= list.rect[1] + list.rect[3] + 1.0 {
            break;
        }
        rt.wheel(cx, cy, -240.0);
        rt.frame(1.0 / 60.0);
        advance(&mut rt, 0.02);
    }
    rt.click_by_role("button", "Setext 尾部");
    advance(&mut rt, 0.4);
    let expected = source.find("Setext 尾部").expect("Setext heading offset");
    assert_eq!(
        rt.state.session.editor().range(),
        (expected, expected),
        "editor caret at the Setext heading's source offset"
    );
    assert!(
        rt.find_by_role("textbox", strings::EDITOR_LABEL)
            .expect("source editor")
            .focused
    );
}

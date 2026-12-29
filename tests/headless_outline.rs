//! P1 阅读与导航: document outline sheet, heading jumps, and nested `[TOC]` blocks, driven
//! through observable roles, names, visible text and geometry at the headless app seam.

mod common;

use common::*;

use amarkdown::State;
use amarkdown::strings;
use rune::{ElementInfo, Key, Runtime};

fn outline_dialog(rt: &Runtime<State>) -> ElementInfo {
    rt.find_by_role("dialog", strings::OUTLINE)
        .unwrap_or_else(|err| panic!("outline sheet dialog: {err}"))
}

fn dialog_buttons(rt: &Runtime<State>, dialog: &ElementInfo) -> Vec<ElementInfo> {
    let prefix = format!("{}/", dialog.path);
    let mut buttons: Vec<ElementInfo> = rt
        .elements()
        .into_iter()
        .filter(|element| {
            !element.exiting
                && element.role == "button"
                && element.path.starts_with(&prefix)
                && element.accessible_name.as_deref() != Some(strings::CLOSE)
        })
        .collect();
    buttons.sort_by(|a, b| {
        a.rect[1]
            .partial_cmp(&b.rect[1])
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(
                a.rect[0]
                    .partial_cmp(&b.rect[0])
                    .unwrap_or(std::cmp::Ordering::Equal),
            )
    });
    buttons
}

fn dialog_button_names(rt: &Runtime<State>, dialog: &ElementInfo) -> Vec<String> {
    dialog_buttons(rt, dialog)
        .into_iter()
        .map(|button| button.accessible_name.unwrap_or_default())
        .collect()
}

/// Text child rendered inside `button` whose visible text equals the button's accessible name.
fn button_text(rt: &Runtime<State>, button: &ElementInfo) -> ElementInfo {
    let prefix = format!("{}/", button.path);
    let name = button.accessible_name.clone().unwrap_or_default();
    rt.elements()
        .into_iter()
        .find(|element| {
            !element.exiting
                && element.path.starts_with(&prefix)
                && element.role == "text"
                && element.text.as_deref() == Some(name.as_str())
        })
        .unwrap_or_else(|| panic!("no visible text inside heading button {name:?}"))
}

fn descendants_with_role(rt: &Runtime<State>, root_path: &str, role: &str) -> Vec<ElementInfo> {
    let prefix = format!("{root_path}/");
    rt.elements()
        .into_iter()
        .filter(|element| {
            !element.exiting && element.path.starts_with(&prefix) && element.role == role
        })
        .collect()
}

fn button_by_name(rt: &Runtime<State>, name: &str) -> ElementInfo {
    rt.find_by_role("button", name)
        .unwrap_or_else(|err| panic!("button {name:?}: {err}"))
}

const MAIN_DOC: &str = r#"# 山间指南

## **重点**与`code`

### 链接 [文档](https://example.com/doc)

#### 使用 `code_name` 示例 ##

## 引用与自动链接 [Docs][d] 和 <https://example.com>

### foo_bar_baz 与 2 * 3

Setext 一级
===========

Setext 二级
-----------

[refdef]: https://example.com/def
---

    # 缩进代码标题

> # 引用内标题

- # 列表内标题

```md
# 代码围栏标题
[TOC]
```

<!--
# 注释内标题
-->

<!-- tabs -->
# | 标签一
## 标签内容标题
正文。
<!-- /tabs -->

<!-- fold -->
## 折叠摘要
正文。
<!-- /fold -->
"#;

#[test]
fn outline_sheet_lists_cleaned_top_level_headings_and_closes() {
    let root = TempRoot::new("outline-sheet");
    root.file("guide.md", MAIN_DOC);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "guide.md");

    // Preview top bar: named back and 大纲 buttons; library-only 新建 control is absent.
    let nav = rt
        .find_by_role("navigation", strings::DOC_NAV)
        .expect("preview top bar landmark");
    assert!(nav.rect[3] > 0.0);
    let outline_button = button_by_name(&rt, strings::OUTLINE);
    assert!(outline_button.focusable);
    assert!(rt.find_by_role("button", strings::NEW).is_err());
    tap_button(&mut rt, strings::OUTLINE);
    let dialog = outline_dialog(&rt);
    assert_eq!(dialog.accessible_name.as_deref(), Some(strings::OUTLINE));
    assert!(has_text(&rt.elements(), strings::OUTLINE));

    let expected = [
        ("山间指南", 1usize),
        ("重点与code", 2),
        ("链接 文档", 3),
        ("使用 code_name 示例", 4),
        ("引用与自动链接 Docs 和 https://example.com", 2),
        ("foo_bar_baz 与 2 * 3", 3),
        ("Setext 一级", 1),
        ("Setext 二级", 2),
    ];
    let buttons = dialog_buttons(&rt, &dialog);
    let actual: Vec<String> = buttons
        .iter()
        .map(|button| button.accessible_name.clone().unwrap_or_default())
        .collect();
    assert_eq!(
        actual,
        expected.iter().map(|(name, _)| *name).collect::<Vec<_>>(),
        "outline keeps top-level ATX + Setext headings in source order with plain display text"
    );
    for pair in buttons.windows(2) {
        assert!(
            pair[1].rect[1] > pair[0].rect[1],
            "outline entries stack in source order: {:?} then {:?}",
            pair[0].rect,
            pair[1].rect
        );
    }

    // Heading levels are observable through shared indentation and typography: deeper levels
    // sit further right and never larger; equal levels align and share size.
    let mut by_level: std::collections::BTreeMap<usize, Vec<(f32, f32)>> =
        std::collections::BTreeMap::new();
    for ((_, level), button) in expected.iter().zip(buttons.iter()) {
        let text = button_text(&rt, button);
        let style = text.text_style.as_ref().expect("heading row typography");
        by_level
            .entry(*level)
            .or_default()
            .push((text.rect[0], style.size));
    }
    for (level, samples) in &by_level {
        let first = samples[0];
        for sample in samples {
            assert!(
                (sample.0 - first.0).abs() < 0.5 && (sample.1 - first.1).abs() < 0.05,
                "level {level} rows share indent and size: {samples:?}"
            );
        }
    }
    assert!(
        by_level[&1][0].0 < by_level[&2][0].0
            && by_level[&2][0].0 < by_level[&3][0].0
            && by_level[&3][0].0 < by_level[&4][0].0,
        "deeper heading levels indent further right: {by_level:?}"
    );
    assert!(
        by_level[&1][0].1 > by_level[&2][0].1
            && by_level[&2][0].1 > by_level[&3][0].1
            && (by_level[&3][0].1 - by_level[&4][0].1).abs() < 0.05,
        "heading typography steps down by level: {by_level:?}"
    );
    for button in &buttons {
        assert!(
            button.focusable,
            "outline heading button is keyboard reachable"
        );
        assert_eq!(button.help.as_deref(), Some(strings::TOC_JUMP_HELP));
    }

    // Excluded contexts: blockquote, list, fenced/indented code, HTML comment, tabs, fold, and
    // the link-reference definition underlined by ---.
    for excluded in [
        "引用内标题",
        "列表内标题",
        "代码围栏标题",
        "缩进代码标题",
        "注释内标题",
        "标签一",
        "标签内容标题",
        "折叠摘要",
        "refdef",
        "https://example.com/def",
    ] {
        assert!(
            !actual.iter().any(|name| name == excluded),
            "outline must exclude {excluded:?}"
        );
        assert!(
            rt.find_by_role("heading", excluded).is_err(),
            "excluded context must not become a heading: {excluded:?}"
        );
    }

    // Escape closes the sheet and returns focus to the trigger.
    press_key(&mut rt, Key::Escape);
    advance(&mut rt, 0.35);
    assert!(rt.find_by_role("dialog", strings::OUTLINE).is_err());
    assert!(
        button_by_name(&rt, strings::OUTLINE).focused,
        "closing the sheet restores focus to 大纲"
    );

    // The close button closes too and is keyboard reachable.
    tap_button(&mut rt, strings::OUTLINE);
    assert!(rt.find_by_role("dialog", strings::OUTLINE).is_ok());
    let close = rt
        .find_by_role("button", strings::CLOSE)
        .expect("outline sheet close button");
    assert!(close.focusable);
    tap_button(&mut rt, strings::CLOSE);
    assert!(rt.find_by_role("dialog", strings::OUTLINE).is_err());

    // Tapping the scrim outside the sheet closes it.
    tap_button(&mut rt, strings::OUTLINE);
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
fn outline_sheet_empty_state_and_jumps_from_preview_and_edit() {
    let root = TempRoot::new("outline-jump");
    let filler = "这是一段用于让文档足够长的正文，方便验证滚动跳转。\n\n".repeat(40);
    let source = format!("# 开头\n\n{filler}## 目标小节\n\n正文收尾。\n");
    root.file("long.md", &source);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "long.md");

    // Preview jump: tapping the heading entry closes the sheet and brings the far heading
    // into the viewport.
    let before = rt
        .find_by_role("heading", "目标小节")
        .expect("target heading renders")
        .rect;
    assert!(
        before[1] > WINDOW.1,
        "target heading starts below the viewport: {before:?}"
    );
    tap_button(&mut rt, strings::OUTLINE);
    let dialog = outline_dialog(&rt);
    assert_eq!(
        dialog_button_names(&rt, &dialog),
        vec!["开头".to_owned(), "目标小节".to_owned()]
    );
    rt.click_by_role_in(&dialog.path, "button", "目标小节");
    advance(&mut rt, 1.0);
    assert!(
        rt.find_by_role("dialog", strings::OUTLINE).is_err(),
        "choosing a heading closes the outline sheet"
    );
    let after = rt
        .find_by_role("heading", "目标小节")
        .expect("target heading still renders")
        .rect;
    assert!(
        after[1] >= 0.0 && after[1] + after[3] <= WINDOW.1 + 1.0,
        "target heading is inside the viewport after the jump: {after:?}"
    );

    // Edit screen: top bar exposes named 查找 + 大纲 buttons; choosing an entry closes the
    // sheet, focuses the source editor and places the caret at the heading's source offset.
    tap_button(&mut rt, strings::SOURCE);
    assert_eq!(rt.state.surface.screen(), amarkdown::app::Screen::Edit);
    let find_button = button_by_name(&rt, strings::FIND);
    assert!(find_button.focusable);
    let outline_button = button_by_name(&rt, strings::OUTLINE);
    assert!(outline_button.focusable);

    tap_button(&mut rt, strings::OUTLINE);
    let dialog = outline_dialog(&rt);
    rt.click_by_role_in(&dialog.path, "button", "目标小节");
    advance(&mut rt, 0.4);
    assert!(rt.find_by_role("dialog", strings::OUTLINE).is_err());
    let editor = rt
        .find_by_role("textbox", strings::EDITOR_LABEL)
        .expect("source editor");
    assert!(editor.focused, "jump focuses the Markdown source editor");
    type_text(&mut rt, "注");
    assert!(
        textbox_text(&rt).contains("注## 目标小节"),
        "typing replaces at the jumped caret: {:?}",
        textbox_text(&rt)
    );
    advance(&mut rt, 0.8);
    assert!(
        root.read_text("long.md").contains("注## 目标小节"),
        "autosave persists the edit at the jumped caret"
    );

    // Empty outline: a note without top-level headings shows the empty copy and no entries.
    let empty = TempRoot::new("outline-empty");
    empty.file("plain.md", "只有正文，没有任何标题。\n\n> # 引用不算\n");
    let mut rt = launch_in(empty.path());
    open_doc(&mut rt, "plain.md");
    tap_button(&mut rt, strings::OUTLINE);
    let dialog = outline_dialog(&rt);
    let empty_status = rt
        .find_by_role_in(&dialog.path, "status", strings::OUTLINE_EMPTY)
        .expect("empty outline status");
    assert_eq!(empty_status.role, "status");
    assert!(has_text(&rt.elements(), strings::OUTLINE_EMPTY));
    assert!(
        dialog_buttons(&rt, &dialog).is_empty(),
        "no heading buttons in an empty outline"
    );
    assert!(
        descendants_with_role(&rt, &dialog.path, "listitem").is_empty(),
        "no empty list items in an empty outline"
    );
}

fn list_depth(rt: &Runtime<State>, button: &ElementInfo, root: &ElementInfo) -> (usize, bool) {
    let elements = rt.elements();
    let mut index = elements
        .iter()
        .position(|element| !element.exiting && element.path == button.path)
        .unwrap_or_else(|| panic!("button {} missing from tree", button.path));
    let mut lists = 0usize;
    let mut saw_listitem = false;
    loop {
        let element = &elements[index];
        if element.role == "listitem" {
            saw_listitem = true;
        }
        if element.role == "list" {
            lists += 1;
        }
        if element.path == root.path {
            break;
        }
        index = element
            .parent
            .unwrap_or_else(|| panic!("button escapes root list"));
    }
    (lists, saw_listitem)
}

fn button_in_root(rt: &Runtime<State>, root_path: &str, name: &str) -> ElementInfo {
    let prefix = format!("{root_path}/");
    rt.elements()
        .into_iter()
        .find(|element| {
            !element.exiting
                && element.role == "button"
                && element.accessible_name.as_deref() == Some(name)
                && element.path.starts_with(&prefix)
        })
        .unwrap_or_else(|| panic!("no button {name:?} inside list {root_path}"))
}

#[test]
fn toc_renders_nested_clickable_lists_and_source_marker_stays_literal_in_edit() {
    let filler = "用于撑开页面高度的段落文字。\n\n".repeat(30);
    let source = format!(
        "# 总览\n\n[TOC]\n\n### 细节\n\n{filler}## 第一节\n\n{filler}#### 深入\n\n更多正文。\n\n## 第二节\n\n结束。\n\n[TOC]\n\n尾注。\n"
    );
    let root = TempRoot::new("toc");
    root.file("toc.md", &source);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "toc.md");

    let elements = rt.elements();
    assert!(
        !has_text(&elements, "[TOC]"),
        "recognised [TOC] markers are not rendered as text"
    );
    let lists = rt.find_all_by_role("list", strings::TOC_LIST);
    assert_eq!(lists.len(), 2, "both [TOC] paragraphs become outline lists");
    let headings = ["总览", "细节", "第一节", "深入", "第二节"];
    // Heading levels [1, 3, 2, 4, 2] produce list nesting depths [1, 2, 2, 3, 2]; the skipped
    // h1 -> h3 level attaches directly under the h1 item instead of inventing an empty level.
    let expected_depths = [1usize, 2, 2, 3, 2];
    for list in &lists {
        assert_eq!(list.role, "list");
        let entries = descendants_with_role(&rt, &list.path, "listitem");
        assert_eq!(
            entries.len(),
            headings.len(),
            "one listitem per heading, no empty ghost list items"
        );
        let nested_lists = descendants_with_role(&rt, &list.path, "list");
        assert_eq!(
            nested_lists.len(),
            2,
            "two nested heading-level lists under the root (skipped levels collapse)"
        );
        let all = rt.elements();
        for nested in &nested_lists {
            let parent = nested
                .parent
                .map(|index| &all[index])
                .expect("nested list has a parent");
            assert_eq!(
                parent.role, "listitem",
                "every nested list is owned by a heading list item"
            );
        }
        for (name, expected_depth) in headings.iter().zip(expected_depths) {
            let button = button_in_root(&rt, &list.path, name);
            assert_eq!(button.role, "button");
            assert!(button.focusable);
            assert_eq!(button.help.as_deref(), Some(strings::TOC_JUMP_HELP));
            let (depth, saw_listitem) = list_depth(&rt, &button, list);
            assert!(saw_listitem, "{name:?} sits inside a listitem");
            assert_eq!(
                depth, expected_depth,
                "{name:?} is nested at heading-level depth {expected_depth}"
            );
        }
    }
    for heading in headings {
        assert_eq!(
            rt.find_all_by_role("button", heading).len(),
            2,
            "both [TOC] blocks list {heading:?}"
        );
    }

    // Clicking the last entry of the first TOC scrolls its far heading into the viewport.
    let first_toc = &lists[0];
    let before = rt
        .find_by_role("heading", "第二节")
        .expect("second section heading renders")
        .rect;
    assert!(
        before[1] > WINDOW.1,
        "far heading starts below the viewport"
    );
    let target = button_in_root(&rt, &first_toc.path, "第二节");
    rt.click(&target.path);
    advance(&mut rt, 1.0);
    let after = rt
        .find_by_role("heading", "第二节")
        .expect("second section heading still renders")
        .rect;
    assert!(
        after[1] >= 0.0 && after[1] + after[3] <= WINDOW.1 + 1.0,
        "TOC jump scrolled the heading into view: {after:?}"
    );

    // Edit mode keeps the literal [TOC] markers in the visible source buffer.
    tap_button(&mut rt, strings::SOURCE);
    assert_eq!(rt.state.surface.screen(), amarkdown::app::Screen::Edit);
    assert_eq!(
        textbox_text(&rt),
        source,
        "edit source keeps both literal [TOC] markers unchanged"
    );
}

#[test]
fn toc_ignores_misplaced_and_custom_markers_and_handles_no_headings_and_trimmed() {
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
        rt.find_all_by_role("list", strings::TOC_LIST).is_empty(),
        "misplaced [TOC] text stays literal and never becomes a TOC block"
    );
    let literal_markers = rt
        .elements()
        .into_iter()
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
    assert!(!has_text(&rt.elements(), "[TOC]"));
    let block = rt
        .find_by_role("list", strings::TOC_LIST)
        .expect("empty TOC block still has list role");
    assert!(
        block.rect[3] <= 0.5,
        "no-heading TOC occupies zero height: {:?}",
        block.rect
    );
    assert!(
        descendants_with_role(&rt, &block.path, "button").is_empty(),
        "zero-heading TOC lists no entries"
    );

    // A [TOC] line underlined as a Setext heading is a heading, not a TOC marker.
    let setext = TempRoot::new("toc-setext");
    setext.file("setext.md", "[TOC]\n---\n\n正文。\n");
    let mut rt = launch_in(setext.path());
    open_doc(&mut rt, "setext.md");
    assert!(
        rt.find_all_by_role("list", strings::TOC_LIST).is_empty(),
        "[TOC] with a Setext underline is a heading, not a TOC block"
    );
    tap_button(&mut rt, strings::OUTLINE);
    let dialog = outline_dialog(&rt);
    assert_eq!(dialog_button_names(&rt, &dialog), vec!["[TOC]".to_owned()]);

    // A trimmed standalone [TOC] paragraph is still recognised.
    let trimmed = TempRoot::new("toc-trimmed");
    trimmed.file("trimmed.md", "# 标题\n\n  [TOC]  \n\n正文。\n");
    let mut rt = launch_in(trimmed.path());
    open_doc(&mut rt, "trimmed.md");
    assert!(
        rt.find_by_role("list", strings::TOC_LIST).is_ok(),
        "trimmed standalone [TOC] becomes a TOC block"
    );
    assert!(rt.find_by_role("button", "标题").is_ok());
    assert!(!has_text(&rt.elements(), "[TOC]"));

    // A link-reference definition underlined by --- is not a Setext heading: the preview shows
    // a thematic break and the outline stays empty.
    let refdef = TempRoot::new("toc-refdef");
    refdef.file("refdef.md", "[foo]: https://example.com\n---\n\n正文。\n");
    let mut rt = launch_in(refdef.path());
    open_doc(&mut rt, "refdef.md");
    assert!(
        rt.find_by_role("heading", "foo]: https://example.com")
            .is_err(),
        "link reference definition with --- does not become a heading"
    );
    tap_button(&mut rt, strings::OUTLINE);
    let dialog = outline_dialog(&rt);
    assert!(
        rt.find_by_role_in(&dialog.path, "status", strings::OUTLINE_EMPTY)
            .is_ok(),
        "link reference definition adds no outline entry"
    );
    assert!(dialog_buttons(&rt, &dialog).is_empty());
}

#[test]
fn outline_inline_cleanup_keeps_literal_markers_and_strips_link_markup() {
    let source = r#"# foo_bar_baz

# 2 * 3

# [Docs][d]

# <https://example.com>

# **粗体** 和 *斜体* 以及 __粗__ 与 _斜_

# ![替代文本](image.png)

# [已定义][ref] 和 [快捷]

# [折叠][]

# [无定义]

# 转义 \*星\* 和 \_下\_

[ref]: https://example.com/ref
[快捷]: https://example.com/quick
"#;
    let root = TempRoot::new("outline-cleanup");
    root.file("cleanup.md", source);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "cleanup.md");
    tap_button(&mut rt, strings::OUTLINE);
    let dialog = outline_dialog(&rt);
    let expected = [
        "foo_bar_baz",
        "2 * 3",
        "Docs",
        "https://example.com",
        "粗体 和 斜体 以及 粗 与 斜",
        "替代文本",
        "已定义 和 快捷",
        "折叠",
        "[无定义]",
        r"转义 *星* 和 _下_",
    ];
    assert_eq!(
        dialog_button_names(&rt, &dialog),
        expected
            .iter()
            .map(|name| (*name).to_owned())
            .collect::<Vec<_>>(),
        "plain heading text strips only real markup and keeps literal underscores/asterisks"
    );
}

fn descendant_buttons_by_name(
    rt: &Runtime<State>,
    root_path: &str,
    name: &str,
) -> Vec<ElementInfo> {
    let prefix = format!("{root_path}/");
    let mut buttons: Vec<ElementInfo> = rt
        .elements()
        .into_iter()
        .filter(|element| {
            !element.exiting
                && element.role == "button"
                && element.accessible_name.as_deref() == Some(name)
                && element.path.starts_with(&prefix)
        })
        .collect();
    buttons.sort_by(|a, b| {
        a.rect[1]
            .partial_cmp(&b.rect[1])
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    buttons
}

fn heading_rects(rt: &Runtime<State>, name: &str) -> Vec<[f32; 4]> {
    let mut headings: Vec<ElementInfo> = rt.find_all_by_role("heading", name);
    headings.sort_by(|a, b| {
        a.rect[1]
            .partial_cmp(&b.rect[1])
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    headings.into_iter().map(|heading| heading.rect).collect()
}

#[test]
fn toc_and_outline_jump_to_duplicate_headings_and_survive_inserted_heading() {
    let gap = "用于撑开页面高度的填充段落。\n\n".repeat(36);
    let source = format!("# 重复\n\n[TOC]\n\n{gap}## 重复\n\n{gap}### 重复\n\n结尾。\n");
    let root = TempRoot::new("outline-duplicates");
    root.file("dup.md", &source);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "dup.md");

    let toc = rt
        .find_by_role("list", strings::TOC_LIST)
        .expect("TOC block renders");
    let duplicates = descendant_buttons_by_name(&rt, &toc.path, "重复");
    assert_eq!(duplicates.len(), 3, "TOC lists all repeated headings");
    rt.click(&duplicates[1].path);
    advance(&mut rt, 1.0);
    let rects = heading_rects(&rt, "重复");
    assert_eq!(rects.len(), 3);
    assert!(
        rects[1][1] >= 0.0 && rects[1][1] + rects[1][3] <= WINDOW.1 + 1.0,
        "second duplicate heading is visible after its TOC jump: {rects:?}"
    );
    assert!(
        rects[0][1] + rects[0][3] <= 0.5,
        "first duplicate heading scrolled above the viewport: {rects:?}"
    );
    assert!(
        rects[2][1] > WINDOW.1,
        "third duplicate heading is still below the viewport: {rects:?}"
    );

    // Outline sheet entries with duplicate texts target the right heading by source order.
    tap_button(&mut rt, strings::OUTLINE);
    let dialog = outline_dialog(&rt);
    let sheet_duplicates = descendant_buttons_by_name(&rt, &dialog.path, "重复");
    assert_eq!(sheet_duplicates.len(), 3);
    rt.click(&sheet_duplicates[2].path);
    advance(&mut rt, 1.0);
    assert!(rt.find_by_role("dialog", strings::OUTLINE).is_err());
    let rects = heading_rects(&rt, "重复");
    assert!(
        rects[2][1] >= 0.0 && rects[2][1] + rects[2][3] <= WINDOW.1 + 1.0,
        "third duplicate heading is visible after its outline jump: {rects:?}"
    );
    assert!(
        rects[1][1] + rects[1][3] <= 0.5,
        "second duplicate heading scrolled above the viewport: {rects:?}"
    );

    // Insert a new heading at the top through real editor input; existing outline entries still
    // jump to the right headings afterwards.
    let stable = TempRoot::new("outline-inserted");
    let stable_source = format!("# 开头\n\n{gap}## 目标\n\n{gap}### 结尾\n");
    stable.file("stable.md", &stable_source);
    let mut rt = launch_in(stable.path());
    open_doc(&mut rt, "stable.md");
    tap_button(&mut rt, strings::SOURCE);
    ensure_editor_focused(&mut rt);
    press_repeat(&mut rt, Key::Up, rune::Mods::CMD, 1);
    type_text(&mut rt, "# 新插入\n\n");
    advance(&mut rt, 0.8);
    let edited = textbox_text(&rt);
    assert!(
        edited.starts_with("# 新插入\n\n# 开头"),
        "new heading inserted at the document start: {edited:?}"
    );
    tap_button(&mut rt, strings::PREVIEW);
    assert_eq!(rt.state.surface.screen(), amarkdown::app::Screen::Preview);
    tap_button(&mut rt, strings::OUTLINE);
    let dialog = outline_dialog(&rt);
    assert_eq!(
        dialog_button_names(&rt, &dialog),
        vec![
            "新插入".to_owned(),
            "开头".to_owned(),
            "目标".to_owned(),
            "结尾".to_owned()
        ]
    );
    rt.click_by_role_in(&dialog.path, "button", "目标");
    advance(&mut rt, 1.0);
    let target = rt
        .find_by_role("heading", "目标")
        .expect("target heading renders")
        .rect;
    assert!(
        target[1] >= 0.0 && target[1] + target[3] <= WINDOW.1 + 1.0,
        "existing heading jump still lands on 目标 after insertion: {target:?}"
    );
}

#[test]
fn outline_sheet_fits_safe_area_and_stays_above_keyboard_inset() {
    for (viewport, keyboard) in [
        ((390.0, 844.0), 0.0),
        ((390.0, 844.0), 300.0),
        ((360.0, 640.0), 240.0),
    ] {
        let root = TempRoot::new("outline-geometry");
        root.file("guide.md", MAIN_DOC);
        let state = State::new(root.path());
        let mut rt = launch_state_in(state, false, viewport);
        rt.set_keyboard_inset(keyboard);
        advance(&mut rt, 0.1);
        open_doc(&mut rt, "guide.md");
        tap_button(&mut rt, strings::OUTLINE);
        let dialog = outline_dialog(&rt);
        let visible = (viewport.0, viewport.1 - keyboard);
        let what = format!("outline sheet viewport={viewport:?} keyboard={keyboard}");
        assert_rect_inside_viewport(dialog.rect, visible, &what);
        let budget_h = (viewport.1 - keyboard - 32.0).max(180.0);
        assert!(
            dialog.rect[2] <= 342.0 + 0.5,
            "{what}: width stays within study sheet cap: {:?}",
            dialog.rect
        );
        assert!(
            dialog.rect[3] <= budget_h + 0.5,
            "{what}: height stays within available budget {budget_h}: {:?}",
            dialog.rect
        );
        let close = rt
            .find_by_role("button", strings::CLOSE)
            .expect("outline close button");
        assert_rect_inside_viewport(close.rect, visible, &format!("{what} close button"));
        let first = dialog_buttons(&rt, &dialog)
            .into_iter()
            .next()
            .expect("outline entry");
        assert_rect_inside_viewport(first.rect, visible, &format!("{what} first entry"));
    }
}

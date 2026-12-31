//! Ticket 12 acceptance tests: table, math, image and `[TOC]` core extension blocks in the
//! block-level instant preview editor through the single headless Rune app seam. Assertions use
//! only observable roles, accessible names, visible text, geometry, focus, keyboard, rendered
//! PNGs and real disk bytes.

mod common;

use common::*;

use std::path::Path;

use amarkdown::State;
use amarkdown::image_picker::{FileImagePicker, ImagePicker};
use amarkdown::strings;
use amarkdown::theme::StudyTheme;
use rune::{ElementInfo, Key, Runtime};

fn article_label(ordinal: usize, kind: &str) -> String {
    strings::edit_block_label(ordinal, kind)
}

fn active_label(ordinal: usize, kind: &str) -> String {
    strings::editing_block_label(ordinal, kind)
}

fn block_source(rt: &Runtime<State>) -> String {
    rt.find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
        .ok()
        .and_then(|element| element.text)
        .unwrap_or_default()
}

fn click_block(rt: &mut Runtime<State>, ordinal: usize, kind: &str) {
    rt.click_by_role("article", &article_label(ordinal, kind));
    advance(rt, 0.15);
}

fn assert_active_block(rt: &Runtime<State>, ordinal: usize, kind: &str) -> String {
    let label = active_label(ordinal, kind);
    assert!(
        rt.find_by_role("group", &label).is_ok(),
        "active block card {label:?} is exposed"
    );
    assert!(
        rt.find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
            .expect("inline block source editor")
            .focused,
        "inline block source editor holds focus"
    );
    assert!(
        rt.find_by_role("group", strings::BLOCK_LIVE_PREVIEW)
            .is_ok(),
        "active block exposes its live re-render"
    );
    block_source(rt)
}

/// Replaces the whole active block source through the real inline editor keyboard path.
fn replace_block_source(rt: &mut Runtime<State>, text: &str) {
    focus_textbox(rt, strings::BLOCK_EDITOR_LABEL);
    select_all(rt);
    for ch in text.chars() {
        if ch == '\n' {
            press_key(rt, Key::Enter);
        } else {
            type_text(rt, &ch.to_string());
        }
    }
    advance(rt, 0.1);
}

fn math_image_named<'a>(elements: &'a [ElementInfo], needle: &str) -> Option<&'a ElementInfo> {
    elements.iter().find(|element| {
        !element.exiting
            && element.role == "img"
            && accessible_name_of(element).is_some_and(|name| name.contains(needle))
    })
}

fn text_with<'a>(elements: &'a [ElementInfo], needle: &str) -> &'a ElementInfo {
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

fn rendered_text(rt: &Runtime<State>, exact: &str) -> bool {
    rt.elements().iter().any(|element| {
        !element.exiting && element.role != "textbox" && element.text.as_deref() == Some(exact)
    })
}

fn assert_fits_width(rect: [f32; 4], viewport: (f32, f32), what: &str) {
    assert!(
        rect[0] >= -0.5 && rect[0] + rect[2] <= viewport.0 + 0.5,
        "{what}: rect {rect:?} overflows viewport width {}",
        viewport.0
    );
}

fn small_png() -> Vec<u8> {
    let (w, h) = (48u32, 32u32);
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            rgba.extend_from_slice(&[
                (x * 255 / (w - 1)) as u8,
                (y * 255 / (h - 1)) as u8,
                96,
                255,
            ]);
        }
    }
    rune::image::encode_png_rgba8(w, h, &rgba).expect("encode small PNG fixture")
}

fn small_png_data_url() -> String {
    format!(
        "data:image/png;base64,{}",
        amarkdown::images::encode_base64(&small_png())
    )
}

fn launch_with_picker(root: &Path, picker: impl ImagePicker + 'static) -> Runtime<State> {
    launch_state(State::new(root).with_image_picker(Box::new(picker)), false)
}

#[test]
fn table_block_renders_edits_inline_source_live_and_writes_back() {
    let root = TempRoot::new("instant-core-table");
    let source = "# 表格示例\n\n| 名称 | 说明 |\n| --- | --- |\n| 甲 | 一 |\n\n尾段。\n";
    root.file("note.md", source);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");

    // Inactive table block renders a real GFM table without leaking the Markdown table source.
    let table_article = rt
        .find_by_role("article", &article_label(2, strings::BLOCK_TABLE))
        .expect("inactive table article");
    assert!(table_article.focusable);
    assert!(
        !has_text_containing(&rt.elements(), "| --- |"),
        "inactive table does not show raw delimiter source"
    );
    let table = rt
        .find_by_role("table", "")
        .ok()
        .or_else(|| {
            rt.elements()
                .into_iter()
                .find(|element| !element.exiting && element.role == "table")
        })
        .expect("rendered role=table");
    assert_fits_width(table.rect, WINDOW, "inactive table");
    assert_eq!(
        rt.elements()
            .into_iter()
            .filter(|element| !element.exiting && element.role == "columnheader")
            .count(),
        2,
        "table renders both column headers"
    );
    for cell in ["名称", "说明", "甲", "一"] {
        assert!(rendered_text(&rt, cell), "rendered table cell {cell:?}");
    }

    // Clicking opens the block's inline Markdown table source at its position.
    click_block(&mut rt, 2, strings::BLOCK_TABLE);
    assert_eq!(
        assert_active_block(&rt, 2, strings::BLOCK_TABLE),
        "| 名称 | 说明 |\n| --- | --- |\n| 甲 | 一 |"
    );
    assert!(
        rt.find_by_role("article", &article_label(1, strings::BLOCK_HEADING))
            .is_ok(),
        "other blocks stay rendered while the table is active"
    );

    // Editing the table source re-renders the table live inside the active block.
    replace_block_source(&mut rt, "| 名称 | 数量 |\n| --- | --- |\n| 乙 | 二 |");
    assert!(rendered_text(&rt, "名称"));
    assert!(rendered_text(&rt, "数量"));
    assert!(rendered_text(&rt, "乙"));
    assert!(rendered_text(&rt, "二"));
    assert!(
        !rendered_text(&rt, "甲"),
        "old table cell disappears after live re-render"
    );
    assert_eq!(root.read_text("note.md"), source, "write stays debounced");
    advance(&mut rt, 0.8);
    let expected = source.replace(
        "| 名称 | 说明 |\n| --- | --- |\n| 甲 | 一 |",
        "| 名称 | 数量 |\n| --- | --- |\n| 乙 | 二 |",
    );
    assert_eq!(root.read_text("note.md"), expected, "table edit autosaves");

    // Completing returns to a rendered table article with the edited cells.
    tap_button(&mut rt, strings::BLOCK_DONE);
    advance(&mut rt, 0.15);
    assert!(
        rt.find_by_role("article", &article_label(2, strings::BLOCK_TABLE))
            .is_ok()
    );
    assert!(rendered_text(&rt, "乙"));
    assert!(rendered_text(&rt, "二"));
    assert!(!has_text_containing(&rt.elements(), "| --- |"));
}

#[test]
fn inline_and_display_math_render_edit_tex_live_and_write_back() {
    let root = TempRoot::new("instant-core-math");
    let source = "$$q$$\n\n# 数学公式\n\n行内公式 $a^2 + b^2 = c^2$。\n\n$$\n\\int_0^1 x^2 \\, dx = \\frac{1}{3}\n$$\n";
    let control_source =
        "# 数学公式\n\n行内公式 \\$a^2 + b^2 = c^2\\$。\n\n新公式 \\$x^2 + y^2 = z^2\\$。\n";
    root.file("math.md", source);
    root.file("control.md", control_source);
    let mut control_rt = launch_in(root.path());
    open_doc(&mut control_rt, "control.md");
    let control_elements = control_rt.elements();
    let control_inline = text_with(&control_elements, "行内公式").text_size;
    let control_edited = text_with(&control_elements, "新公式").text_size;
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "math.md");

    // Inactive inline and display math render through the existing async math client. Inline math
    // overlays the paragraph (changing its laid-out text size versus the escaped control);
    // display math renders as a labeled math bitmap.
    pump_until_elements(&mut rt, "inactive display math", |elements| {
        math_image_named(elements, "\\int_0^1").is_some()
    });
    let elements = pump_until_elements(&mut rt, "inactive inline math overlay", |elements| {
        let inline = text_with(elements, "行内公式");
        match (inline.text_size, control_inline) {
            (Some(math), Some(plain)) => {
                (math[0] - plain[0]).abs() > 1.0 || (math[1] - plain[1]).abs() > 1.0
            }
            _ => false,
        }
    });
    assert!(
        math_image_named(&elements, "\\int_0^1").is_some(),
        "display math renders as a math bitmap labeled with its TeX source"
    );
    assert!(
        elements.iter().any(|element| {
            !element.exiting
                && element
                    .text
                    .as_deref()
                    .is_some_and(|text| text.contains("$a^2 + b^2 = c^2$"))
        }),
        "inline math keeps its raw TeX source readable on the paragraph"
    );
    assert!(
        rt.find_by_role("article", &article_label(4, strings::BLOCK_MATH))
            .is_ok(),
        "multiline display math is its own editable math block"
    );
    assert!(
        rt.find_by_role("article", &article_label(3, strings::BLOCK_PARAGRAPH))
            .is_ok(),
        "paragraph containing inline math stays a clickable paragraph block"
    );
    for (ordinal, kind) in [(4usize, strings::BLOCK_MATH), (3, strings::BLOCK_PARAGRAPH)] {
        let article = rt
            .find_by_role("article", &article_label(ordinal, kind))
            .expect("core math block article");
        assert_fits_width(article.rect, WINDOW, &format!("math block {ordinal}"));
    }
    assert_a11y_clean(&rt, "instant-core-math-inactive");

    // Clicking the inline-math paragraph opens its whole paragraph source and live re-renders.
    click_block(&mut rt, 3, strings::BLOCK_PARAGRAPH);
    assert_eq!(
        assert_active_block(&rt, 3, strings::BLOCK_PARAGRAPH),
        "行内公式 $a^2 + b^2 = c^2$。"
    );
    replace_block_source(&mut rt, "新公式 $x^2 + y^2 = z^2$。");
    let inline_live = pump_until_elements(&mut rt, "live inline math re-render", |elements| {
        let Some(edited) = elements.iter().find(|element| {
            !element.exiting
                && element
                    .text
                    .as_deref()
                    .is_some_and(|text| text.contains("新公式"))
        }) else {
            return false;
        };
        match (edited.text_size, control_edited) {
            (Some(math), Some(plain)) => {
                (math[0] - plain[0]).abs() > 1.0 || (math[1] - plain[1]).abs() > 1.0
            }
            _ => false,
        }
    });
    assert!(
        inline_live.iter().any(|element| {
            !element.exiting
                && element
                    .text
                    .as_deref()
                    .is_some_and(|text| text.contains("$x^2 + y^2 = z^2$"))
        }),
        "live inline preview keeps the edited TeX source readable"
    );
    advance(&mut rt, 0.8);
    let expected_inline =
        source.replace("行内公式 $a^2 + b^2 = c^2$。", "新公式 $x^2 + y^2 = z^2$。");
    assert_eq!(
        root.read_text("math.md"),
        expected_inline,
        "inline TeX edit autosaves"
    );
    tap_button(&mut rt, strings::BLOCK_DONE);
    advance(&mut rt, 0.15);
    pump_until_elements(&mut rt, "inactive edited inline math", |elements| {
        let Some(edited) = elements.iter().find(|element| {
            !element.exiting
                && element
                    .text
                    .as_deref()
                    .is_some_and(|text| text.contains("新公式"))
        }) else {
            return false;
        };
        match (edited.text_size, control_edited) {
            (Some(math), Some(plain)) => {
                (math[0] - plain[0]).abs() > 1.0 || (math[1] - plain[1]).abs() > 1.0
            }
            _ => false,
        }
    });

    // Clicking the display math block opens its exact TeX source and live re-renders edits.
    click_block(&mut rt, 4, strings::BLOCK_MATH);
    assert_eq!(
        assert_active_block(&rt, 4, strings::BLOCK_MATH),
        "$$\n\\int_0^1 x^2 \\, dx = \\frac{1}{3}\n$$"
    );
    pump_until_elements(&mut rt, "live display math", |elements| {
        math_image_named(elements, "\\int_0^1").is_some()
    });
    replace_block_source(&mut rt, "$$\nE = mc^2\n$$");
    pump_until_elements(&mut rt, "live edited display math", |elements| {
        math_image_named(elements, "E = mc^2").is_some()
    });
    advance(&mut rt, 0.8);
    let expected_display = expected_inline.replace(
        "$$\n\\int_0^1 x^2 \\, dx = \\frac{1}{3}\n$$",
        "$$\nE = mc^2\n$$",
    );
    assert_eq!(
        root.read_text("math.md"),
        expected_display,
        "display TeX edit autosaves"
    );
    tap_button(&mut rt, strings::BLOCK_DONE);
    advance(&mut rt, 0.15);
    pump_until_elements(&mut rt, "inactive edited display math", |elements| {
        math_image_named(elements, "E = mc^2").is_some()
    });
    assert_a11y_clean(&rt, "instant-core-math-edited");
}

#[test]
fn active_core_block_editors_fit_both_viewports_and_font_sizes_with_a11y() {
    for (viewport_name, viewport) in [("390x844", (390.0, 844.0)), ("360x640", (360.0, 640.0))] {
        for font_size in [
            amarkdown::settings::FontSize::Standard,
            amarkdown::settings::FontSize::Large,
            amarkdown::settings::FontSize::ExtraLarge,
        ] {
            let root = TempRoot::new(&format!(
                "instant-core-active-{}-{}",
                viewport_name,
                font_size.as_str()
            ));
            let data_url = small_png_data_url();
            let source = format!(
                "# 核心块\n\n[TOC]\n\n| 甲 | 乙 |\n| --- | --- |\n| 1 | 2 |\n\n$$\na^2 + b^2 = c^2\n$$\n\n![示意]({data_url})\n"
            );
            root.file("core.md", &source);
            let mut rt = launch_in_viewport(root.path(), viewport);
            rt.update(move |state, _| state.set_font_size(font_size));
            rt.frame(0.0);
            open_doc(&mut rt, "core.md");
            let blocks = [
                (2usize, strings::BLOCK_TOC, "[TOC]"),
                (
                    3,
                    strings::BLOCK_TABLE,
                    "| 甲 | 乙 |\n| --- | --- |\n| 1 | 2 |",
                ),
                (4, strings::BLOCK_MATH, "$$\na^2 + b^2 = c^2\n$$"),
                (
                    5usize,
                    strings::BLOCK_IMAGE,
                    "![示意](data:image/png;base64,",
                ),
            ];
            for (ordinal, kind, expected_source) in blocks {
                if kind == strings::BLOCK_TOC {
                    tap_button(&mut rt, strings::TOC_EDIT);
                } else {
                    click_block(&mut rt, ordinal, kind);
                }
                let label = format!("{viewport_name} {} block {ordinal}", font_size.as_str());
                assert_active_block(&rt, ordinal, kind);
                let active_source = block_source(&rt);
                if kind == strings::BLOCK_IMAGE {
                    assert!(
                        active_source.starts_with(expected_source) && active_source.ends_with(')'),
                        "{label}: active image markdown source"
                    );
                } else {
                    assert_eq!(active_source, expected_source, "{label}: active source");
                }
                let card = rt
                    .find_by_role("group", &active_label(ordinal, kind))
                    .unwrap_or_else(|err| panic!("{label}: active card: {err}"));
                assert_fits_width(card.rect, viewport, &format!("{label} active card"));
                let editor = rt
                    .find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
                    .expect("active inline editor");
                assert!(editor.focused, "{label}: editor focused");
                assert_fits_width(editor.rect, viewport, &format!("{label} active editor"));
                assert!(
                    editor.rect[1] >= -0.5 && editor.rect[1] + editor.rect[3] <= viewport.1 + 0.5,
                    "{label}: active editor stays inside viewport height: {:?} vs {viewport:?}",
                    editor.rect
                );
                assert_a11y_clean(&rt, &format!("active-core-{label}"));
                tap_button(&mut rt, strings::BLOCK_DONE);
                advance(&mut rt, 0.15);
            }
        }
    }
}

#[test]
fn failed_math_keeps_source_fallback_in_inactive_and_active_blocks() {
    let root = TempRoot::new("instant-core-math-fallback");
    let source = "# 回退\n\n坏公式 $\\notacommand{x}$ 保持源。\n\n$$\n\\notacommand{y}\n$$\n";
    root.file("fallback.md", source);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "fallback.md");
    advance(&mut rt, 0.5);
    let elements = rt.elements();
    assert!(
        elements.iter().any(|element| {
            !element.exiting
                && element
                    .text
                    .as_deref()
                    .is_some_and(|text| text.contains("$\\notacommand{x}$"))
        }),
        "failed inline math keeps its raw TeX source readable as fallback"
    );
    assert!(
        elements.iter().any(|element| {
            !element.exiting
                && element
                    .text
                    .as_deref()
                    .is_some_and(|text| text.contains("\\notacommand{y}"))
        }),
        "failed display math keeps its raw TeX source readable as fallback"
    );
    assert!(
        elements.iter().all(|element| {
            element.exiting
                || element.role != "img"
                || !accessible_name_of(element).is_some_and(|name| name.contains("notacommand"))
        }),
        "failed math never renders a math bitmap"
    );
    click_block(&mut rt, 3, strings::BLOCK_MATH);
    assert_eq!(
        assert_active_block(&rt, 3, strings::BLOCK_MATH),
        "$$\n\\notacommand{y}\n$$"
    );
    advance(&mut rt, 0.2);
    assert!(
        rt.elements().iter().any(|element| {
            !element.exiting
                && element.role != "textbox"
                && element
                    .text
                    .as_deref()
                    .is_some_and(|text| text.contains("\\notacommand{y}"))
        }),
        "active live preview keeps the TeX source fallback for unrendered math"
    );
    assert_eq!(root.read_text("fallback.md"), source);
}

#[test]
fn image_block_renders_embedded_and_placeholder_and_replaces_via_embed_flow() {
    let root = TempRoot::new("instant-core-image");
    let data_url = small_png_data_url();
    let image_literal = format!("![营地示意]({data_url})");
    let source = format!("# 图片\n\n{image_literal}\n\n![丢失的风景](missing.png)\n\n尾段。\n");
    root.file("note.md", &source);
    let replacement = root.bytes_file("fresh]photo.png", &small_png());
    let mut rt = launch_with_picker(root.path(), FileImagePicker::new(&replacement));
    open_doc(&mut rt, "note.md");

    // Inactive embedded data-URL image renders as a real image using theme tokens; missing images
    // keep their alt-text placeholder behavior.
    let picture = rt
        .find_by_role("image", "营地示意")
        .expect("decoded embedded image in inactive block");
    assert!(
        picture.rect[2] > 100.0 && picture.rect[3] > 50.0,
        "embedded image renders at content size: {:?}",
        picture.rect
    );
    assert_fits_width(picture.rect, WINDOW, "embedded image");
    assert_eq!(picture.radius, 20.0, "embedded image uses framed radius");
    assert_eq!(
        picture.border_color,
        Some(StudyTheme::for_theme(false).palette.border),
        "embedded image hairline uses the resolved theme border token"
    );
    let missing = rt
        .find_by_role("image", "丢失的风景")
        .expect("missing image placeholder");
    assert!(
        missing.rect[3] > 10.0 && missing.rect[3] < 60.0,
        "missing image stays a compact placeholder: {:?}",
        missing.rect
    );
    let missing_elements = rt.elements();
    let missing_alt = text_exact(&missing_elements, "丢失的风景");
    assert!(
        missing_alt.rect[0] >= missing.rect[0] - 1.0
            && missing_alt.rect[1] >= missing.rect[1] - 1.0
            && missing_alt.rect[0] + missing_alt.rect[2] <= missing.rect[0] + missing.rect[2] + 1.0
            && missing_alt.rect[1] + missing_alt.rect[3] <= missing.rect[1] + missing.rect[3] + 1.0,
        "missing placeholder shows its alt text inside the placeholder frame"
    );
    assert!(
        rt.find_by_role("article", &article_label(2, strings::BLOCK_IMAGE))
            .is_ok()
    );
    assert_a11y_clean(&rt, "instant-core-image-inactive");

    // Clicking the image block opens its Markdown image syntax (including the data URL).
    click_block(&mut rt, 2, strings::BLOCK_IMAGE);
    assert_eq!(
        assert_active_block(&rt, 2, strings::BLOCK_IMAGE),
        image_literal
    );
    assert!(
        rt.find_by_role("image", "营地示意")
            .map(|image| image.rect[2] > 100.0)
            .unwrap_or(false),
        "active image live preview renders the embedded image"
    );

    // The existing embed flow replaces the active image block's source and writes it back with
    // the sanitized file-name alt preserved.
    tap_button(&mut rt, strings::PALETTE_OPEN);
    advance(&mut rt, 0.4);
    assert!(rt.find_by_role("dialog", strings::PALETTE_TITLE).is_ok());
    rt.click_by_role("button", strings::PALETTE_IMAGE_NAME);
    let elements = pump_until_elements(&mut rt, "replacement image markdown", |elements| {
        elements.iter().any(|element| {
            !element.exiting
                && element.role == "textbox"
                && element.accessible_name.as_deref() == Some(strings::BLOCK_EDITOR_LABEL)
                && element.text.as_deref().is_some_and(|text| {
                    text.starts_with("![fresh photo.png](data:image/jpeg;base64,")
                        && text.ends_with(')')
                })
        })
    });
    let _ = elements;
    let new_markdown = block_source(&rt);
    assert!(new_markdown.starts_with("![fresh photo.png](data:image/jpeg;base64,"));
    assert!(
        !new_markdown.contains("营地示意") && !new_markdown.contains(&data_url),
        "replacement removes the prior image markdown instead of appending a second image"
    );
    let inner = &new_markdown["![fresh photo.png](".len()..new_markdown.len() - 1];
    let bytes =
        amarkdown::images::decode_base64_data_url(inner).expect("replacement data URL decodes");
    assert_eq!(&bytes[..3], &[0xFF, 0xD8, 0xFF], "replacement encodes JPEG");
    assert!(bytes.len() <= amarkdown::images::MAX_IMAGE_BYTES);
    assert!(
        rt.find_by_role("image", "fresh photo.png").is_ok(),
        "live preview renders the replacement image with its filename alt"
    );
    assert_eq!(root.read_text("note.md"), source, "write stays debounced");
    advance(&mut rt, 0.8);
    let expected = format!("# 图片\n\n{new_markdown}\n\n![丢失的风景](missing.png)\n\n尾段。\n");
    assert_eq!(
        root.read_text("note.md"),
        expected,
        "replacement image writes back into the shared source"
    );
    tap_button(&mut rt, strings::BLOCK_DONE);
    advance(&mut rt, 0.15);
    assert!(
        rt.find_by_role("article", &article_label(2, strings::BLOCK_IMAGE))
            .is_ok()
    );
    assert!(rt.find_by_role("image", "fresh photo.png").is_ok());

    // The placeholder image block also opens its exact Markdown source and re-renders alt edits.
    click_block(&mut rt, 3, strings::BLOCK_IMAGE);
    assert_eq!(
        assert_active_block(&rt, 3, strings::BLOCK_IMAGE),
        "![丢失的风景](missing.png)"
    );
    replace_block_source(&mut rt, "![新占位](missing.png)");
    assert!(rt.find_by_role("image", "新占位").is_ok());
    advance(&mut rt, 0.8);
    assert_eq!(
        root.read_text("note.md"),
        expected.replace("![丢失的风景](missing.png)", "![新占位](missing.png)"),
        "placeholder alt edit writes back"
    );
}

#[test]
fn toc_block_renders_nested_jumps_edits_inline_refreshes_and_keeps_empty_state_editable() {
    let root = TempRoot::new("instant-core-toc");
    let filler = "用于撑开页面高度的填充段落。\n\n".repeat(30);
    let source = format!("# 总览\n\n[TOC]\n\n## 第一节\n\n{filler}## 第二节\n\n正文二。\n");
    root.file("note.md", &source);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");

    // Inactive [TOC] renders the nested clickable outline list inside its editable block article.
    assert!(
        rt.find_by_role("article", &article_label(2, strings::BLOCK_TOC))
            .is_ok(),
        "inactive [TOC] is a standard clickable block"
    );
    assert!(
        !has_text(&rt.elements(), "[TOC]"),
        "inactive [TOC] never leaks its literal marker"
    );
    let toc = rt
        .find_by_role("list", strings::TOC_LIST)
        .expect("named nested TOC list");
    for heading in ["总览", "第一节", "第二节"] {
        let entry = rt
            .find_by_role_in(&toc.path, "button", heading)
            .unwrap_or_else(|err| panic!("TOC entry {heading:?}: {err}"));
        assert!(entry.focusable);
        assert_eq!(entry.help.as_deref(), Some(strings::TOC_JUMP_HELP));
    }
    let nested = rt
        .elements()
        .into_iter()
        .filter(|element| {
            !element.exiting
                && element.role == "list"
                && element.path.starts_with(&format!("{}/", toc.path))
        })
        .count();
    assert_eq!(nested, 1, "h2 entries nest under the h1 heading");

    // Reading mode hides the edit entry while keeping the clickable nested TOC links.
    tap_button(&mut rt, strings::READING);
    assert!(
        rt.find_by_role("button", strings::TOC_EDIT).is_err(),
        "reading mode hides the TOC source edit entry"
    );
    assert!(
        rt.find_by_role("button", "第二节").is_ok(),
        "reading mode keeps clickable TOC heading links"
    );
    tap_button(&mut rt, strings::READING_EXIT);
    advance(&mut rt, 0.2);

    // Clicking a nested heading link jumps without opening the source editor and actually
    // scrolls the far target heading into the viewport.
    let before_jump = rt
        .find_by_role("heading", "第二节")
        .expect("far section heading renders")
        .rect;
    assert!(
        before_jump[1] > WINDOW.1,
        "far heading starts below the viewport: {before_jump:?}"
    );
    rt.click_by_role("button", "第二节");
    advance(&mut rt, 1.0);
    assert!(
        rt.find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
            .is_err(),
        "clicking a TOC heading link must not open the block editor"
    );
    let after_jump = rt
        .find_by_role("heading", "第二节")
        .expect("second section heading still renders")
        .rect;
    assert!(
        after_jump[1] >= 0.0 && after_jump[1] + after_jump[3] <= WINDOW.1 + 1.0,
        "TOC heading click scrolled the target heading into view: {after_jump:?}"
    );

    // Scroll back to the top for keyboard activation checks.
    rt.set_wheel_glide(false);
    rt.wheel(195.0, 400.0, 100_000.0);
    pump(&mut rt);

    // Keyboard Enter on the nested TOC heading button jumps without leaking to the parent
    // article's edit activation.
    rt.focus_by_role("button", "第二节");
    advance(&mut rt, 0.05);
    press_key(&mut rt, Key::Enter);
    advance(&mut rt, 1.0);
    assert!(
        rt.find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
            .is_err(),
        "Enter on a TOC heading link must not open the block editor"
    );
    let after_key_jump = rt
        .find_by_role("heading", "第二节")
        .expect("second section heading after keyboard jump")
        .rect;
    assert!(
        after_key_jump[1] >= 0.0 && after_key_jump[1] + after_key_jump[3] <= WINDOW.1 + 1.0,
        "Enter on TOC heading button scrolled the target heading into view: {after_key_jump:?}"
    );
    rt.wheel(195.0, 400.0, 100_000.0);
    pump(&mut rt);

    // A clear visible edit entry opens the [TOC] block inline source editor via keyboard Enter.
    let edit = rt
        .find_by_role("button", strings::TOC_EDIT)
        .expect("visible TOC edit entry");
    assert!(edit.focusable);
    assert_eq!(edit.help.as_deref(), Some(strings::TOC_EDIT_HELP));
    assert!(
        edit.rect[1] >= 0.0 && edit.rect[1] + edit.rect[3] <= WINDOW.1 + 1.0,
        "TOC edit entry is back inside the viewport: {:?}",
        edit.rect
    );
    rt.focus_by_role("button", strings::TOC_EDIT);
    advance(&mut rt, 0.05);
    press_key(&mut rt, Key::Enter);
    advance(&mut rt, 0.15);
    assert_eq!(
        assert_active_block(&rt, 2, strings::BLOCK_TOC),
        "[TOC]",
        "Enter on 编辑目录 opens the TOC source editor"
    );
    tap_button(&mut rt, strings::BLOCK_DONE);
    advance(&mut rt, 0.15);
    let restored = rt
        .find_by_role("article", &article_label(2, strings::BLOCK_TOC))
        .expect("restored TOC article after keyboard edit");
    assert!(
        restored.focused,
        "完成 returns focus to the rendered TOC block after keyboard edit"
    );

    // Pointer activation of the visible edit entry also opens the inline source editor.
    let edit = rt
        .find_by_role("button", strings::TOC_EDIT)
        .expect("visible TOC edit entry after keyboard edit");
    rt.click(&edit.path);
    advance(&mut rt, 0.15);
    assert_eq!(assert_active_block(&rt, 2, strings::BLOCK_TOC), "[TOC]");
    let live_toc = rt
        .find_by_role("list", strings::TOC_LIST)
        .expect("active TOC live preview renders the nested TOC list");
    for heading in ["总览", "第一节", "第二节"] {
        assert!(
            rt.find_by_role_in(&live_toc.path, "button", heading)
                .is_ok(),
            "active TOC live preview lists {heading:?}"
        );
    }
    assert_a11y_clean(&rt, "instant-core-toc-active");
    tap_button(&mut rt, strings::BLOCK_DONE);
    advance(&mut rt, 0.15);
    let restored = rt
        .find_by_role("article", &article_label(2, strings::BLOCK_TOC))
        .expect("restored TOC article");
    assert!(
        restored.focused,
        "完成 returns focus to the rendered TOC block"
    );

    // Tapping the TOC block's own blank surface also opens its inline source editor; the nested
    // heading buttons keep their jump behavior because their own press handler wins.
    let blank = restored.rect;
    rt.pointer_down(blank[0] + 8.0, blank[1] + 8.0);
    rt.pointer_up(blank[0] + 8.0, blank[1] + 8.0);
    advance(&mut rt, 0.15);
    assert_eq!(
        assert_active_block(&rt, 2, strings::BLOCK_TOC),
        "[TOC]",
        "tapping the TOC block blank area opens its inline source editor"
    );
    tap_button(&mut rt, strings::BLOCK_DONE);
    advance(&mut rt, 0.15);

    // Editing a heading in another block refreshes the rendered TOC live and after saving.
    click_block(&mut rt, 1, strings::BLOCK_HEADING);
    replace_block_source(&mut rt, "# 更新总览");
    assert!(
        rt.find_by_role("button", "更新总览").is_ok(),
        "source changes refresh the inactive TOC entry text live"
    );
    assert!(
        rt.find_by_role("button", "总览").is_err(),
        "stale TOC entry disappears after the heading edit"
    );
    advance(&mut rt, 0.8);
    assert_eq!(
        root.read_text("note.md"),
        source.replace("# 总览", "# 更新总览")
    );
    tap_button(&mut rt, strings::BLOCK_DONE);
    advance(&mut rt, 0.15);

    // Editing the [TOC] block's own source writes back and re-parses as a TOC block.
    let edit_path = rt.find_by_role("button", strings::TOC_EDIT).unwrap().path;
    rt.click(&edit_path);
    advance(&mut rt, 0.15);
    assert_eq!(assert_active_block(&rt, 2, strings::BLOCK_TOC), "[TOC]");
    replace_block_source(&mut rt, "  [TOC]  ");
    advance(&mut rt, 0.8);
    let edited = root.read_text("note.md");
    assert!(
        edited.starts_with("# 更新总览\n\n  [TOC]  \n\n## 第一节"),
        "TOC source edit writes back only its own bytes: {edited:?}"
    );
    tap_button(&mut rt, strings::BLOCK_DONE);
    advance(&mut rt, 0.15);
    assert!(
        rt.find_by_role("article", &article_label(2, strings::BLOCK_TOC))
            .is_ok(),
        "whitespace-trimmed [TOC] remains an editable TOC block"
    );
    for heading in ["更新总览", "第一节", "第二节"] {
        assert!(
            rt.find_by_role("button", heading).is_ok(),
            "TOC keeps listing {heading:?} after editing its own source"
        );
    }

    // Empty no-heading TOC keeps its zero-height empty list state while staying editable.
    let empty = TempRoot::new("instant-core-toc-empty");
    empty.file("plain.md", "[TOC]\n\n只有正文。\n");
    let mut rt = launch_in(empty.path());
    open_doc(&mut rt, "plain.md");
    assert!(!has_text(&rt.elements(), "[TOC]"));
    let empty_list = rt
        .find_by_role("list", strings::TOC_LIST)
        .expect("empty TOC list");
    assert!(
        empty_list.rect[3] <= 0.5,
        "no-heading TOC keeps its zero-height empty state: {:?}",
        empty_list.rect
    );
    assert!(
        rt.elements().iter().all(|element| {
            element.exiting
                || !element.path.starts_with(&format!("{}/", empty_list.path))
                || element.role != "button"
        }),
        "empty TOC list has no heading entries"
    );
    let edit = rt
        .find_by_role("button", strings::TOC_EDIT)
        .expect("empty TOC still has an operable edit entry");
    rt.click(&edit.path);
    advance(&mut rt, 0.15);
    assert_eq!(assert_active_block(&rt, 1, strings::BLOCK_TOC), "[TOC]");
    tap_button(&mut rt, strings::BLOCK_DONE);
    advance(&mut rt, 0.15);
    click_block(&mut rt, 2, strings::BLOCK_PARAGRAPH);
    replace_block_source(&mut rt, "# 新标题");
    assert!(
        rt.find_by_role("button", "新标题").is_ok(),
        "adding a heading refreshes the empty TOC into a populated list"
    );
    advance(&mut rt, 0.8);
    assert_eq!(empty.read_text("plain.md"), "[TOC]\n\n# 新标题\n");
}

#[test]
fn toc_editor_stays_mounted_focused_and_live_after_enter_trailing_newline() {
    let root = TempRoot::new("instant-core-toc-newline");
    let source = "# 总览\n\n[TOC]\n\n## 第一节\n\n正文一。\n\n## 第二节\n\n正文二。\n";
    root.file("note.md", source);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    tap_button(&mut rt, strings::TOC_EDIT);
    assert_eq!(assert_active_block(&rt, 2, strings::BLOCK_TOC), "[TOC]");

    // The inline editor opens with the caret at the end of `[TOC]`; Enter appends a trailing
    // newline and the active range becomes wider than the trimmed TOC block range.
    press_key(&mut rt, Key::Enter);
    advance(&mut rt, 0.2);

    let editor = rt
        .find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
        .expect("TOC editor stays mounted after a trailing newline");
    assert!(editor.focused, "TOC inline editor keeps keyboard focus");
    assert_eq!(editor.text.as_deref(), Some("[TOC]\n"));
    assert!(
        rt.find_by_role("group", &active_label(2, strings::BLOCK_TOC))
            .is_ok(),
        "active TOC card stays mounted after the trailing newline"
    );
    let live_preview = rt
        .find_by_role("group", strings::BLOCK_LIVE_PREVIEW)
        .expect("active TOC live preview group");
    let live_toc = rt
        .find_by_role_in(&live_preview.path, "list", strings::TOC_LIST)
        .expect("active TOC live preview still renders the TOC list");
    for heading in ["总览", "第一节", "第二节"] {
        assert!(
            rt.find_by_role_in(&live_toc.path, "button", heading)
                .is_ok(),
            "active TOC live preview still lists {heading:?}"
        );
    }
    assert_eq!(root.read_text("note.md"), source, "write stays debounced");
    advance(&mut rt, 0.8);
    let expected = source.replace("[TOC]\n\n## 第一节", "[TOC]\n\n\n## 第一节");
    assert_eq!(
        root.read_text("note.md"),
        expected,
        "trailing newline writes back into the shared source"
    );

    // Done closes the editor and restores the rendered TOC article with focus.
    tap_button(&mut rt, strings::BLOCK_DONE);
    advance(&mut rt, 0.15);
    let restored = rt
        .find_by_role("article", &article_label(2, strings::BLOCK_TOC))
        .expect("rendered TOC article after Done");
    assert!(restored.focused, "Done restores focus to the TOC article");
    assert!(
        rt.find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
            .is_err()
    );
    assert!(rt.find_by_role("list", strings::TOC_LIST).is_ok());
}

#[test]
fn toc_source_edited_to_lowercase_or_paragraph_retargets_active_block() {
    let root = TempRoot::new("instant-core-toc-retarget");
    let source = "# 总览\n\n[TOC]\n\n## 第一节\n\n正文。\n";
    root.file("note.md", source);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    tap_button(&mut rt, strings::TOC_EDIT);
    assert_eq!(assert_active_block(&rt, 2, strings::BLOCK_TOC), "[TOC]");

    // A lowercase marker is an ordinary paragraph: the active block retargets and stays mounted.
    replace_block_source(&mut rt, "[toc]");
    assert_eq!(
        assert_active_block(&rt, 2, strings::BLOCK_PARAGRAPH),
        "[toc]"
    );
    assert!(
        rt.find_by_role("list", strings::TOC_LIST).is_err(),
        "lowercase [toc] no longer renders as a TOC list"
    );
    assert!(
        rt.elements().iter().any(|element| {
            !element.exiting
                && element.role != "textbox"
                && element
                    .accessible_name
                    .as_deref()
                    .is_some_and(|name| name.contains("[toc]"))
        }),
        "live preview renders the lowercase marker as ordinary paragraph text"
    );
    advance(&mut rt, 0.8);
    assert_eq!(root.read_text("note.md"), source.replace("[TOC]", "[toc]"));

    // Editing to a plain paragraph keeps editing in place, then editing back to `[TOC]`
    // retargets to a TOC block again and live-renders the outline list.
    replace_block_source(&mut rt, "普通段落");
    assert_eq!(
        assert_active_block(&rt, 2, strings::BLOCK_PARAGRAPH),
        "普通段落"
    );
    assert!(rendered_text(&rt, "普通段落"));
    replace_block_source(&mut rt, "[TOC]");
    assert_eq!(assert_active_block(&rt, 2, strings::BLOCK_TOC), "[TOC]");
    let live_preview = rt
        .find_by_role("group", strings::BLOCK_LIVE_PREVIEW)
        .expect("active TOC live preview group");
    assert!(
        rt.find_by_role_in(&live_preview.path, "button", "第一节")
            .is_ok(),
        "returning to [TOC] live-renders the nested TOC list"
    );
    advance(&mut rt, 0.8);
    assert_eq!(root.read_text("note.md"), source);
    tap_button(&mut rt, strings::BLOCK_DONE);
    advance(&mut rt, 0.15);
    assert!(
        rt.find_by_role("article", &article_label(2, strings::BLOCK_TOC))
            .is_ok()
    );
}

#[test]
fn image_block_replaced_via_clipboard_paste_uses_default_alt_and_writes_back() {
    let root = TempRoot::new("instant-core-image-clipboard");
    let old_data_url = small_png_data_url();
    let source = format!("# 图片\n\n![旧图]({old_data_url})\n\n尾段。\n");
    root.file("note.md", &source);
    let (mut rt, clipboard) = launch_state_with_clipboard(State::new(root.path()), false, WINDOW);
    open_doc(&mut rt, "note.md");
    click_block(&mut rt, 2, strings::BLOCK_IMAGE);
    assert_eq!(
        assert_active_block(&rt, 2, strings::BLOCK_IMAGE),
        format!("![旧图]({old_data_url})")
    );

    let clip = rune::ClipboardImage::from_png(small_png()).expect("valid PNG clipboard image");
    clipboard.set_content(rune::ClipboardContent::new("").with_image(clip));
    rt.update(|_, tx| tx.request_paste());
    rt.frame(0.0);
    let alt_prefix = format!("![{}](", strings::IMAGE_ALT_DEFAULT);
    let _ = pump_until_elements(&mut rt, "clipboard image block replacement", |elements| {
        elements.iter().any(|element| {
            !element.exiting
                && element.role == "textbox"
                && element.accessible_name.as_deref() == Some(strings::BLOCK_EDITOR_LABEL)
                && element.text.as_deref().is_some_and(|text| {
                    text.starts_with(&alt_prefix)
                        && text.ends_with(')')
                        && text.contains("data:image/jpeg;base64,")
                })
        })
    });
    let new_markdown = block_source(&rt);
    assert!(
        new_markdown.starts_with(&alt_prefix) && new_markdown.ends_with(')'),
        "clipboard replacement uses the default alt and Markdown image syntax: {new_markdown:?}"
    );
    assert!(
        !new_markdown.contains("旧图") && !new_markdown.contains(&old_data_url),
        "clipboard replacement removes the prior image block instead of appending"
    );
    let inner = &new_markdown[alt_prefix.len()..new_markdown.len() - 1];
    let bytes = amarkdown::images::decode_base64_data_url(inner)
        .expect("clipboard replacement data URL decodes");
    assert_eq!(
        &bytes[..3],
        &[0xFF, 0xD8, 0xFF],
        "clipboard image encodes JPEG"
    );
    assert!(
        rt.find_by_role("image", strings::IMAGE_ALT_DEFAULT).is_ok(),
        "live preview renders the pasted replacement image with the default alt"
    );
    assert_eq!(root.read_text("note.md"), source, "write stays debounced");
    advance(&mut rt, 0.8);
    assert_eq!(
        root.read_text("note.md"),
        format!("# 图片\n\n{new_markdown}\n\n尾段。\n")
    );
    tap_button(&mut rt, strings::BLOCK_DONE);
    advance(&mut rt, 0.15);
    assert!(
        rt.find_by_role("article", &article_label(2, strings::BLOCK_IMAGE))
            .is_ok()
    );
    assert!(rt.find_by_role("image", strings::IMAGE_ALT_DEFAULT).is_ok());
}

#[test]
fn toc_block_save_failure_keeps_draft_retries_and_blocks_navigation() {
    let root = TempRoot::new("instant-core-toc-failure");
    let original = "# 原文\n\n[TOC]\n\n## 一节\n\n正文。\n";
    root.file("note.md", original);
    root.file("other.md", "# 另一篇\n");
    let (mut rt, local) = launch_with_local(root.path());
    open_doc(&mut rt, "note.md");
    tap_button(&mut rt, strings::TOC_EDIT);
    assert_eq!(assert_active_block(&rt, 2, strings::BLOCK_TOC), "[TOC]");

    replace_block_source(&mut rt, "  [TOC]  ");
    local.set_writable(false);
    advance(&mut rt, 0.8);
    let edited = original.replace("[TOC]", "  [TOC]  ");
    assert_eq!(root.read_text("note.md"), original);
    let editor = rt
        .find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
        .expect("TOC editor with failed-save draft");
    assert_eq!(editor.text.as_deref(), Some("  [TOC]  "));
    assert!(
        editor.focused,
        "failed save keeps the inline editor focused"
    );
    let elements = rt.elements();
    assert!(has_text(&elements, strings::SAVE_FAILED));
    assert!(!has_text(&elements, strings::SAVED));
    assert!(rt.find_by_role("button", strings::RETRY_SAVE).is_ok());

    // Back navigation and opening another note stay blocked while the draft is unsaved.
    tap_button(&mut rt, strings::BACK);
    advance(&mut rt, 0.2);
    assert!(rt.find_by_role("navigation", strings::DOC_NAV).is_ok());
    assert!(rt.find_by_role("heading", strings::LIB_TITLE).is_err());
    assert!(has_text(&rt.elements(), strings::SAVE_FAILED));
    assert_eq!(block_source(&rt), "  [TOC]  ");
    rt.update(|s, _| assert!(!s.open_note("other.md")));
    advance(&mut rt, 0.2);
    assert!(rt.find_by_role("navigation", strings::DOC_NAV).is_ok());
    assert_eq!(block_source(&rt), "  [TOC]  ");
    assert_eq!(root.read_text("note.md"), original);

    // Retrying while still unwritable keeps the draft and failure state; after restoring write
    // access, retry writes the draft and clears the failure notice.
    tap_button(&mut rt, strings::RETRY_SAVE);
    advance(&mut rt, 0.1);
    assert_eq!(root.read_text("note.md"), original);
    assert!(has_text(&rt.elements(), strings::SAVE_FAILED));
    local.set_writable(true);
    tap_button(&mut rt, strings::RETRY_SAVE);
    advance(&mut rt, 0.1);
    assert_eq!(root.read_text("note.md"), edited);
    assert!(has_text(&rt.elements(), strings::SAVED));
    assert!(rt.find_by_role("button", strings::RETRY_SAVE).is_err());
    assert_eq!(block_source(&rt), "  [TOC]  ");
    tap_button(&mut rt, strings::BLOCK_DONE);
    advance(&mut rt, 0.15);
    assert!(
        rt.find_by_role("article", &article_label(2, strings::BLOCK_TOC))
            .is_ok()
    );
    assert!(rt.find_by_role("button", "一节").is_ok());
}

#[test]
fn long_virtualized_document_keeps_toc_and_table_editing_mounted() {
    let root = TempRoot::new("instant-core-virtualized");
    let mut source = String::from("# 长目录\n\n| 甲 | 乙 |\n| --- | --- |\n| 1 | 2 |\n\n[TOC]\n\n");
    for index in 0..260 {
        source.push_str(&format!("## 第 {index} 节\n\n这是第 {index} 节正文。\n\n"));
    }
    root.file("long.md", &source);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "long.md");

    let mounted_articles = |rt: &Runtime<State>| {
        rt.elements()
            .iter()
            .filter(|element| !element.exiting && element.role == "article")
            .count()
    };
    let initial_articles = mounted_articles(&rt);
    assert!(
        initial_articles < 200,
        "long virtualized preview mounts a bounded article window: {initial_articles}"
    );
    assert!(
        rt.find_by_role("article", &article_label(2, strings::BLOCK_TABLE))
            .is_ok()
    );
    assert!(
        rt.find_by_role("article", &article_label(3, strings::BLOCK_TOC))
            .is_ok()
    );

    // Active TOC editing works on the virtualized path, and pressing Enter (which widens the
    // active range and switches to the dynamic slot fallback) keeps the editor mounted.
    tap_button(&mut rt, strings::TOC_EDIT);
    assert_eq!(assert_active_block(&rt, 3, strings::BLOCK_TOC), "[TOC]");
    press_key(&mut rt, Key::Enter);
    advance(&mut rt, 0.2);
    let editor = rt
        .find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
        .expect("virtualized TOC editor stays mounted after trailing newline");
    assert!(editor.focused);
    assert_eq!(editor.text.as_deref(), Some("[TOC]\n"));
    assert!(
        rt.find_by_role("group", &active_label(3, strings::BLOCK_TOC))
            .is_ok()
    );
    let live_preview = rt
        .find_by_role("group", strings::BLOCK_LIVE_PREVIEW)
        .expect("virtualized TOC live preview");
    assert!(
        rt.find_by_role_in(&live_preview.path, "button", "第 259 节")
            .is_ok(),
        "active TOC live preview lists the far heading"
    );
    rt.set_wheel_glide(false);
    rt.wheel(195.0, 400.0, 100_000.0);
    pump(&mut rt);
    tap_button(&mut rt, strings::BLOCK_DONE);
    advance(&mut rt, 0.15);
    assert!(
        rt.find_by_role("article", &article_label(3, strings::BLOCK_TOC))
            .is_ok()
    );
    assert!(
        rt.find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
            .is_err()
    );
    let restored_articles = mounted_articles(&rt);
    assert!(
        restored_articles < 200,
        "closing the active TOC returns to bounded virtualized rows: {restored_articles}"
    );

    // Core table editing also works through the virtualized slot path.
    click_block(&mut rt, 2, strings::BLOCK_TABLE);
    assert_eq!(
        assert_active_block(&rt, 2, strings::BLOCK_TABLE),
        "| 甲 | 乙 |\n| --- | --- |\n| 1 | 2 |"
    );
    replace_block_source(&mut rt, "| 甲 | 乙 |\n| --- | --- |\n| 1 | 3 |");
    assert!(rendered_text(&rt, "3"));
    advance(&mut rt, 0.8);
    let expected = source
        .replace("[TOC]", "[TOC]\n")
        .replace("| 1 | 2 |", "| 1 | 3 |");
    assert_eq!(
        root.read_text("long.md"),
        expected,
        "virtualized core block edit writes back"
    );
    rt.wheel(195.0, 400.0, 100_000.0);
    pump(&mut rt);
    tap_button(&mut rt, strings::BLOCK_DONE);
    advance(&mut rt, 0.15);
    assert!(
        rt.find_by_role("article", &article_label(2, strings::BLOCK_TABLE))
            .is_ok()
    );
}

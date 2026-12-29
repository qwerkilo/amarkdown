//! P2 写作工具: preview reading mode acceptance tests through observable chrome, roles, names,
//! visible text, geometry and file bytes at the headless app seam.

mod common;

use common::*;

use amarkdown::strings;
use amarkdown::theme::StudyPalette;
use rune::Key;

const NOTE: &str = "# 标题\n\n正文 [链接](https://example.test)\n\n- [ ] 待办事项\n";

fn open_preview(tag: &str) -> (TempRoot, rune::Runtime<amarkdown::State>) {
    let root = TempRoot::new(tag);
    root.file("note.md", NOTE);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    (root, rt)
}

fn assert_normal_chrome(rt: &mut rune::Runtime<amarkdown::State>, scene: &str) {
    assert!(
        rt.find_by_role("navigation", strings::DOC_NAV).is_ok(),
        "{scene}: top bar visible"
    );
    for name in [
        strings::BACK,
        strings::READING,
        strings::OUTLINE,
        strings::SOURCE,
    ] {
        assert!(
            rt.find_by_role("button", name).is_ok(),
            "{scene}: {name} button visible"
        );
    }
    assert!(
        rt.find_by_role("button", strings::READING_EXIT).is_err(),
        "{scene}: exit reading button absent"
    );
    assert!(
        has_text(&rt.elements(), strings::SAVED),
        "{scene}: preview metadata row visible"
    );
}

#[test]
fn reading_button_hides_chrome_keeps_content_interactive_and_exit_restores_it() {
    let (root, mut rt) = open_preview("reading-toggle");
    let p = StudyPalette::for_theme(false);
    let normal = rt.elements();
    let heading_normal = text_exact(&normal, "标题").rect;

    let reading = rt
        .find_by_role("button", strings::READING)
        .expect("preview reading button");
    assert_eq!(reading.role, "button");
    assert_eq!(reading.label.as_deref(), Some(strings::READING));
    assert_eq!(reading.accessible_name.as_deref(), Some(strings::READING));
    assert!(reading.focusable);
    assert_eq!(reading.fill, p.paper, "paper round button fill");
    assert_eq!(
        reading.border_color,
        Some(p.border),
        "hairline round button border"
    );
    assert!(
        reading.rect[2] >= 36.0 && reading.rect[3] >= 36.0,
        "reading button touch target: {:?}",
        reading.rect
    );
    let outline = rt
        .find_by_role("button", strings::OUTLINE)
        .expect("outline button");
    assert!(
        reading.rect[0] + reading.rect[2] <= outline.rect[0] + 0.5,
        "reading button sits alongside 大纲 on the right: reading={:?} outline={:?}",
        reading.rect,
        outline.rect
    );
    assert_normal_chrome(&mut rt, "before reading mode");

    tap_button(&mut rt, strings::READING);
    advance(&mut rt, 0.25);
    let reading_elements = rt.elements();

    // Navigation, metadata and editing affordances are hidden.
    for name in [
        strings::BACK,
        strings::READING,
        strings::OUTLINE,
        strings::SOURCE,
    ] {
        assert!(
            rt.find_by_role("button", name).is_err(),
            "{name} hidden in reading mode"
        );
    }
    assert!(
        rt.find_by_role("navigation", strings::DOC_NAV).is_err(),
        "preview top bar hidden in reading mode"
    );
    assert!(!has_text(&reading_elements, strings::SAVED));
    assert!(!has_text(&reading_elements, strings::ROOT_GROUP));
    assert!(rt.find_by_role("main", strings::PREVIEW_MAIN).is_ok());

    // The document card remains visible and shifts up into the reclaimed chrome space.
    let heading_reading = text_exact(&reading_elements, "标题");
    assert!(
        heading_reading.rect[1] < heading_normal[1] - 10.0,
        "document moves up when chrome is hidden: normal {:?} reading {:?}",
        heading_normal,
        heading_reading.rect
    );
    assert!(text_containing(&reading_elements, "正文").text.is_some());
    assert!(has_text_containing(&reading_elements, "待办事项"));

    // Links and task checkboxes remain in the document tree and clickable (not hijacked).
    let link_text = reading_elements
        .iter()
        .find(|element| {
            !element.exiting
                && element
                    .text
                    .as_deref()
                    .is_some_and(|text| text.contains("链接"))
        })
        .expect("link text remains in reading mode")
        .clone();
    let checkbox = reading_elements
        .iter()
        .find(|element| !element.exiting && element.role == "checkbox")
        .expect("task checkbox remains in reading mode")
        .clone();
    assert_eq!(checkbox.accessible_name.as_deref(), Some("待办事项"));
    rt.try_click(&link_text.path)
        .expect("link text remains clickable");
    advance(&mut rt, 0.15);
    assert!(
        rt.find_by_role("button", strings::READING_EXIT).is_ok(),
        "clicking a link does not leave reading mode"
    );
    assert!(
        rt.try_click(&checkbox.path).is_ok(),
        "task checkbox remains clickable"
    );
    advance(&mut rt, 0.15);
    assert!(has_text_containing(&rt.elements(), "待办事项"));

    // A floating exit button is pinned bottom-right above the safe area with a visible label.
    let exit = rt
        .find_by_role("button", strings::READING_EXIT)
        .expect("exit reading button");
    assert_eq!(exit.role, "button");
    assert_eq!(exit.label.as_deref(), Some(strings::READING_EXIT));
    assert_eq!(exit.accessible_name.as_deref(), Some(strings::READING_EXIT));
    assert!(exit.focusable);
    assert_eq!(exit.fill, p.accent, "accent exit FAB fill");
    assert!(
        exit.rect[2] >= 36.0 && exit.rect[3] >= 36.0,
        "exit button touch target: {:?}",
        exit.rect
    );
    assert!(
        exit.rect[0] >= -0.5
            && exit.rect[1] >= -0.5
            && exit.rect[0] + exit.rect[2] <= WINDOW.0 + 0.5
            && exit.rect[1] + exit.rect[3] <= WINDOW.1 + 0.5,
        "exit button inside viewport: {:?}",
        exit.rect
    );
    assert!(
        near(WINDOW.0 - (exit.rect[0] + exit.rect[2]), 16.0),
        "exit button sits 16pt from right: {:?}",
        exit.rect
    );
    assert!(
        near(WINDOW.1 - (exit.rect[1] + exit.rect[3]), 20.0),
        "exit button sits 20pt above bottom: {:?}",
        exit.rect
    );
    assert!(
        rt.elements().iter().any(|element| {
            !element.exiting
                && element.text.as_deref() == Some(strings::READING_EXIT)
                && element.path.starts_with(&format!("{}/", exit.path))
        }),
        "exit button exposes its visible label"
    );
    let a11y = rt.accessibility_json().to_string();
    assert!(a11y.contains(strings::READING_EXIT));
    assert!(!a11y.contains(strings::DOC_NAV));
    assert!(!a11y.contains(strings::SOURCE));

    // Clicking the exit button restores all chrome without touching source or disk.
    tap_button(&mut rt, strings::READING_EXIT);
    advance(&mut rt, 0.25);
    assert_normal_chrome(&mut rt, "after exit button");
    assert!(
        rt.find_by_role("button", strings::READING_EXIT).is_err(),
        "exit button disappears after leaving reading mode"
    );
    let restored_heading = text_exact(&rt.elements(), "标题").rect;
    assert!(
        (restored_heading[1] - heading_normal[1]).abs() < 1.0,
        "preview returns to its normal layout: {:?} vs {:?}",
        restored_heading,
        heading_normal
    );
    assert_eq!(root.bytes("note.md"), NOTE.as_bytes());
    advance(&mut rt, 0.7);
    assert_eq!(
        root.bytes("note.md"),
        NOTE.as_bytes(),
        "reading mode never writes the document"
    );
}

#[test]
fn reading_exit_button_activates_with_keyboard_return() {
    let (root, mut rt) = open_preview("reading-return");
    tap_button(&mut rt, strings::READING);
    advance(&mut rt, 0.2);
    let exit = rt
        .find_by_role("button", strings::READING_EXIT)
        .expect("exit reading button");
    assert!(exit.focusable);
    rt.focus_by_role("button", strings::READING_EXIT);
    advance(&mut rt, 0.1);
    assert!(
        rt.find_by_role("button", strings::READING_EXIT)
            .expect("focused exit button")
            .focused
    );
    press_key(&mut rt, Key::Enter);
    advance(&mut rt, 0.3);
    assert_normal_chrome(&mut rt, "after Return on exit button");
    assert!(rt.find_by_role("button", strings::READING_EXIT).is_err());
    assert_eq!(root.bytes("note.md"), NOTE.as_bytes());
}

#[test]
fn reading_mode_keeps_embedded_image_content_and_click_unhijacked() {
    let preview = fixture_text("preview.md");
    let image_line = preview
        .lines()
        .find(|line| line.starts_with("![营地示意]("))
        .expect("preview fixture embedded image markdown");
    let note = format!("{NOTE}\n{image_line}\n");
    let root = TempRoot::new("reading-image");
    root.file("note.md", &note);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    let elements = pump_until_elements(&mut rt, "decoded embedded image", |elements| {
        elements.iter().any(|element| {
            !element.exiting
                && element.role == "image"
                && element.label.as_deref() == Some("营地示意")
        })
    });
    let normal_image = elements
        .iter()
        .find(|element| !element.exiting && element.role == "image")
        .expect("embedded image element")
        .clone();
    assert!(
        normal_image.rect[2] > 100.0 && normal_image.rect[3] > 30.0,
        "embedded image renders at content size: {:?}",
        normal_image.rect
    );

    tap_button(&mut rt, strings::READING);
    advance(&mut rt, 0.25);
    let image = rt
        .elements()
        .into_iter()
        .find(|element| {
            !element.exiting
                && element.role == "image"
                && element.label.as_deref() == Some("营地示意")
        })
        .expect("embedded image remains in reading mode");
    assert!(
        image.rect[2] > 100.0 && image.rect[3] > 30.0,
        "embedded image keeps its content size in reading mode: {:?}",
        image.rect
    );
    assert!(
        rt.try_click(&image.path).is_ok(),
        "embedded image remains hit-testable/clickable in reading mode"
    );
    advance(&mut rt, 0.15);
    assert!(
        rt.find_by_role("button", strings::READING_EXIT).is_ok(),
        "clicking an image does not leave reading mode"
    );
    assert_eq!(root.bytes("note.md"), note.as_bytes());
}

#[test]
fn escape_exits_reading_mode_from_page_and_from_the_exit_button() {
    let (root, mut rt) = open_preview("reading-escape");
    tap_button(&mut rt, strings::READING);
    advance(&mut rt, 0.2);
    assert!(rt.find_by_role("button", strings::READING_EXIT).is_ok());

    press_key(&mut rt, Key::Escape);
    advance(&mut rt, 0.3);
    assert_normal_chrome(&mut rt, "after Escape");
    assert!(rt.find_by_role("button", strings::READING_EXIT).is_err());

    // Escape also works while the floating exit button has keyboard focus.
    tap_button(&mut rt, strings::READING);
    advance(&mut rt, 0.2);
    rt.focus_by_role("button", strings::READING_EXIT);
    advance(&mut rt, 0.1);
    assert!(
        rt.find_by_role("button", strings::READING_EXIT)
            .expect("exit button")
            .focused
    );
    press_key(&mut rt, Key::Escape);
    advance(&mut rt, 0.3);
    assert_normal_chrome(&mut rt, "after focused Escape");
    assert_eq!(root.bytes("note.md"), NOTE.as_bytes());
}

#[test]
fn reading_mode_resets_on_open_note_back_to_library_and_enter_edit() {
    let root = TempRoot::new("reading-reset");
    root.file("a.md", "# 甲文档\n\n甲正文。\n");
    root.file("b.md", "# 乙文档\n\n乙正文。\n");
    let mut rt = launch_in(root.path());

    // Reading mode hides the back/edit/library controls, so these three destination transitions
    // are unreachable through visible UI while reading is active. Exercise the minimal set of
    // public State transitions directly and assert only observable chrome/content/file results.
    open_doc(&mut rt, "a.md");
    tap_button(&mut rt, strings::READING);
    advance(&mut rt, 0.2);
    assert!(rt.find_by_role("button", strings::READING_EXIT).is_ok());
    rt.update(|s, _| {
        assert!(s.open_note("b.md"));
    });
    pump(&mut rt);
    assert!(
        rt.find_by_role("button", strings::READING_EXIT).is_err(),
        "opening another note resets reading mode"
    );
    assert!(has_text_containing(&rt.elements(), "乙文档"));
    assert!(has_text_containing(&rt.elements(), "乙正文。"));
    assert_normal_chrome(&mut rt, "after open_note");

    tap_button(&mut rt, strings::READING);
    advance(&mut rt, 0.2);
    assert!(rt.find_by_role("button", strings::READING_EXIT).is_ok());
    rt.update(|s, tx| s.back_to_library(tx));
    pump(&mut rt);
    assert!(has_text(&rt.elements(), strings::LIB_TITLE));
    assert!(rt.find_by_role("button", strings::READING_EXIT).is_err());
    open_doc(&mut rt, "a.md");
    assert_normal_chrome(&mut rt, "after back_to_library");

    tap_button(&mut rt, strings::READING);
    advance(&mut rt, 0.2);
    assert!(rt.find_by_role("button", strings::READING_EXIT).is_ok());
    rt.update(|s, tx| s.enter_edit(tx));
    pump(&mut rt);
    assert_eq!(
        textbox_text(&rt),
        "# 甲文档\n\n甲正文。\n",
        "enter_edit shows the original source"
    );
    assert!(rt.find_by_role("toolbar", strings::FORMAT_BAR).is_ok());
    tap_button(&mut rt, strings::PREVIEW);
    advance(&mut rt, 0.25);
    assert_normal_chrome(&mut rt, "after enter_edit + preview");
    assert!(has_text_containing(&rt.elements(), "甲文档"));
    assert_eq!(root.bytes("a.md"), "# 甲文档\n\n甲正文。\n".as_bytes());
    assert_eq!(root.bytes("b.md"), "# 乙文档\n\n乙正文。\n".as_bytes());
}

#[test]
fn entering_reading_mode_closes_an_open_outline_overlay_intentionally() {
    let (root, mut rt) = open_preview("reading-outline");
    tap_button(&mut rt, strings::OUTLINE);
    assert!(
        rt.find_by_role("dialog", strings::OUTLINE).is_ok(),
        "outline overlay opens before reading mode"
    );
    // The modal outline makes the background 阅读 button unreachable, so invoke the public
    // transition directly to verify the intentional outline reset documented in the spec.
    rt.update(|s, _| s.surface.enter_reading());
    pump(&mut rt);
    assert!(
        rt.find_by_role("dialog", strings::OUTLINE).is_err(),
        "entering reading mode closes the outline overlay"
    );
    assert!(rt.find_by_role("button", strings::READING_EXIT).is_ok());
    assert!(rt.find_by_role("navigation", strings::DOC_NAV).is_err());
    tap_button(&mut rt, strings::READING_EXIT);
    advance(&mut rt, 0.25);
    assert_normal_chrome(&mut rt, "after closing reading with outline");
    assert!(
        rt.find_by_role("dialog", strings::OUTLINE).is_err(),
        "outline stays closed after leaving reading mode"
    );
    assert_eq!(root.bytes("note.md"), NOTE.as_bytes());
}

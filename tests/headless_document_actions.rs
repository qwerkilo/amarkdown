//! P4 document actions acceptance tests through the single headless app seam: the preview/edit
//! share sheet, real clipboard copy with transient notices, and the injected system-share seam.

mod common;

use common::*;

use amarkdown::State;
use amarkdown::files::LocalDir;
use amarkdown::root::NotesRoot;
use amarkdown::share::{ShareError, UnavailableSharer};
use amarkdown::strings;
use rune::{Key, Runtime};

fn actions_fixture() -> TempRoot {
    let root = TempRoot::new("actions");
    root.file("山间小记.md", "# 山间小记\n\n原始内容。\n");
    root
}

fn action_state(root: &TempRoot, sharer: impl amarkdown::share::Sharer + 'static) -> State {
    State::with_root(NotesRoot::local(LocalDir::new(root.path()))).with_sharer(sharer)
}

fn tap_quick(rt: &mut Runtime<State>, role: &str, name: &str) {
    rt.click_by_role(role, name);
    rt.frame(0.0);
    advance(rt, 0.12);
}

fn has_notice(rt: &Runtime<State>, role: &str, text: &str) -> bool {
    rt.find_by_role(role, text).is_ok()
}

fn open_sheet(rt: &mut Runtime<State>) {
    tap_quick(rt, "button", strings::SHARE);
    assert!(
        rt.find_by_role("dialog", strings::SHARE_SHEET_TITLE)
            .is_ok(),
        "share sheet should open named 分享文档"
    );
}

#[test]
fn share_buttons_are_in_topbar_order_and_sheet_close_paths_return_focus() {
    let root = actions_fixture();
    let state = action_state(&root, FakeSharer::ok());
    let mut rt = launch_state_in(state, false, (390.0, 844.0));

    // Preview top bar: 返回 / 阅读 / 大纲 / 分享.
    open_card(&mut rt, "山间小记.md");
    let topbar = rt
        .find_by_role("navigation", strings::DOC_NAV)
        .expect("preview top bar");
    let names: Vec<String> = rt
        .elements()
        .into_iter()
        .filter(|e| {
            !e.exiting && e.role == "button" && e.path.starts_with(&format!("{}/", topbar.path))
        })
        .filter_map(|e| e.accessible_name)
        .collect();
    assert_eq!(
        names,
        vec![
            strings::BACK.to_string(),
            strings::READING.to_string(),
            strings::OUTLINE.to_string(),
            strings::SHARE.to_string(),
        ],
        "preview top bar action order"
    );
    let share = rt
        .find_by_role("button", strings::SHARE)
        .expect("preview share button");
    assert!(share.focusable);
    assert_eq!(share.help.as_deref(), Some(strings::SHARE_HELP));

    // Open sheet: title heading, current file name, three actions.
    open_sheet(&mut rt);
    let dialog = rt
        .find_by_role("dialog", strings::SHARE_SHEET_TITLE)
        .expect("share dialog");
    let title = rt
        .find_by_role_in(&dialog.path, "heading", strings::SHARE_SHEET_TITLE)
        .expect("share sheet title heading");
    assert_eq!(title.level, Some(2));
    assert!(
        rt.elements()
            .iter()
            .any(|e| !e.exiting && e.text.as_deref() == Some("山间小记.md"))
    );
    for action in [
        strings::COPY_MARKDOWN,
        strings::SHARE_MARKDOWN,
        strings::CANCEL,
    ] {
        let button = rt
            .find_by_role_in(&dialog.path, "button", action)
            .unwrap_or_else(|err| panic!("share action {action}: {err}"));
        assert!(button.focusable);
    }

    // Cancel closes and returns focus to the trigger.
    tap_quick(&mut rt, "button", strings::CANCEL);
    assert!(
        rt.find_by_role("dialog", strings::SHARE_SHEET_TITLE)
            .is_err()
    );
    assert!(
        rt.find_by_role("button", strings::SHARE)
            .expect("share trigger")
            .focused
    );

    // Scrim closes and returns focus.
    open_sheet(&mut rt);
    tap_scrim(&mut rt);
    assert!(
        rt.find_by_role("dialog", strings::SHARE_SHEET_TITLE)
            .is_err()
    );
    assert!(
        rt.find_by_role("button", strings::SHARE)
            .expect("share trigger after scrim")
            .focused
    );

    // Escape closes and returns focus.
    open_sheet(&mut rt);
    press_escape(&mut rt);
    assert!(
        rt.find_by_role("dialog", strings::SHARE_SHEET_TITLE)
            .is_err()
    );
    assert!(
        rt.find_by_role("button", strings::SHARE)
            .expect("share trigger after escape")
            .focused
    );

    // Keyboard: focus cancel and activate with Return.
    open_sheet(&mut rt);
    rt.focus_by_role("button", strings::CANCEL);
    rt.frame(0.0);
    press_key(&mut rt, Key::Enter);
    advance(&mut rt, 0.2);
    assert!(
        rt.find_by_role("dialog", strings::SHARE_SHEET_TITLE)
            .is_err()
    );

    // Edit top bar: 返回 / 查找 / 大纲 / 分享, with help on share.
    tap_button(&mut rt, strings::EDIT);
    let topbar = rt
        .find_by_role("navigation", strings::DOC_NAV)
        .expect("edit top bar");
    let names: Vec<String> = rt
        .elements()
        .into_iter()
        .filter(|e| {
            !e.exiting && e.role == "button" && e.path.starts_with(&format!("{}/", topbar.path))
        })
        .filter_map(|e| e.accessible_name)
        .collect();
    assert_eq!(
        names,
        vec![
            strings::BACK.to_string(),
            strings::FIND.to_string(),
            strings::OUTLINE.to_string(),
            strings::SHARE.to_string(),
        ],
        "edit top bar action order"
    );
    let share = rt
        .find_by_role("button", strings::SHARE)
        .expect("edit share button");
    assert!(share.focusable);
    assert_eq!(share.help.as_deref(), Some(strings::SHARE_HELP));
    open_sheet(&mut rt);
    tap_quick(&mut rt, "button", strings::CANCEL);
    assert!(
        rt.find_by_role("dialog", strings::SHARE_SHEET_TITLE)
            .is_err()
    );
    assert!(
        rt.find_by_role("button", strings::SHARE)
            .expect("edit share trigger")
            .focused
    );
}

#[test]
fn copy_takes_latest_unsaved_source_shows_status_notice_and_autodismisses() {
    let root = actions_fixture();
    let state = action_state(&root, FakeSharer::ok());
    let (mut rt, clipboard) = launch_state_with_clipboard(state, false, (390.0, 844.0));
    open_card(&mut rt, "山间小记.md");
    tap_quick(&mut rt, "button", strings::EDIT);
    ensure_editor_focused(&mut rt);
    type_text(&mut rt, "未保存插入");
    let expected = textbox_text(&rt);
    assert!(
        expected.contains("未保存插入"),
        "unsaved edit is in the editor buffer: {expected:?}"
    );
    assert_ne!(
        root.bytes("山间小记.md"),
        expected.as_bytes(),
        "unsaved edit differs from disk before autosave"
    );

    open_sheet(&mut rt);
    tap_quick(&mut rt, "button", strings::COPY_MARKDOWN);
    advance(&mut rt, 0.05);
    assert!(
        rt.find_by_role("dialog", strings::SHARE_SHEET_TITLE)
            .is_err()
    );
    assert_eq!(
        clipboard.text().as_deref().map(|text| text.as_str()),
        Some(expected.as_str()),
        "clipboard holds the exact latest in-memory source"
    );
    assert!(
        has_notice(&rt, "status", strings::COPIED_MARKDOWN),
        "copy success shows non-blocking status notice"
    );
    assert!(
        rt.elements()
            .iter()
            .any(|e| !e.exiting && e.text.as_deref() == Some(strings::COPIED_MARKDOWN))
    );
    // Copy did not touch disk or source/autosave state (still before debounce).
    assert_eq!(root.read_text("山间小记.md"), "# 山间小记\n\n原始内容。\n");
    assert_eq!(textbox_text(&rt), expected);
    // Still enters the normal debounced autosave once time advances.
    advance(&mut rt, 0.7);
    assert_eq!(root.read_text("山间小记.md"), expected);
    // Status notice stays visible inside its 2s window and auto-dismisses after it.
    assert!(has_notice(&rt, "status", strings::COPIED_MARKDOWN));
    advance(&mut rt, 1.5);
    assert!(!has_notice(&rt, "status", strings::COPIED_MARKDOWN));
}

#[test]
fn copy_notice_timing_repeat_and_navigation_clear() {
    let root = actions_fixture();
    let state = action_state(&root, FakeSharer::ok());
    let (mut rt, clipboard) = launch_state_with_clipboard(state, false, (390.0, 844.0));
    open_card(&mut rt, "山间小记.md");

    // First copy from preview.
    open_sheet(&mut rt);
    tap_quick(&mut rt, "button", strings::COPY_MARKDOWN);
    advance(&mut rt, 0.05);
    assert!(has_notice(&rt, "status", strings::COPIED_MARKDOWN));
    assert_eq!(
        clipboard.text().as_deref().map(|t| t.as_str()),
        Some("# 山间小记\n\n原始内容。\n")
    );
    advance(&mut rt, 1.2);
    assert!(
        has_notice(&rt, "status", strings::COPIED_MARKDOWN),
        "notice stays at 1.2s"
    );

    // Repeat copy resets the 2s timer.
    open_sheet(&mut rt);
    tap_quick(&mut rt, "button", strings::COPY_MARKDOWN);
    advance(&mut rt, 0.05);
    assert!(has_notice(&rt, "status", strings::COPIED_MARKDOWN));
    advance(&mut rt, 0.9);
    assert!(
        has_notice(&rt, "status", strings::COPIED_MARKDOWN),
        "repeat copy reset the timer (past the first deadline)"
    );
    advance(&mut rt, 1.2);
    assert!(
        !has_notice(&rt, "status", strings::COPIED_MARKDOWN),
        "notice auto-dismisses 2s after the last copy"
    );

    // Switching screen clears an active notice.
    open_sheet(&mut rt);
    tap_quick(&mut rt, "button", strings::COPY_MARKDOWN);
    advance(&mut rt, 0.05);
    assert!(has_notice(&rt, "status", strings::COPIED_MARKDOWN));
    tap_quick(&mut rt, "button", strings::EDIT);
    assert!(
        !has_notice(&rt, "status", strings::COPIED_MARKDOWN),
        "preview -> edit clears the notice"
    );

    // Returning to the library also clears it.
    open_sheet(&mut rt);
    tap_quick(&mut rt, "button", strings::COPY_MARKDOWN);
    advance(&mut rt, 0.05);
    tap_quick(&mut rt, "button", strings::BACK);
    assert!(
        rt.find_by_role("dialog", strings::SHARE_SHEET_TITLE)
            .is_err()
    );
    assert!(!has_notice(&rt, "status", strings::COPIED_MARKDOWN));
}

#[test]
fn copy_failure_shows_alert_notice_without_mutating_document() {
    let root = actions_fixture();
    let state = action_state(&root, FakeSharer::ok());
    let (mut rt, clipboard) = launch_state_with_clipboard(state, false, (390.0, 844.0));
    clipboard.fail_writes(Some("denied"));
    open_card(&mut rt, "山间小记.md");
    open_sheet(&mut rt);
    tap_quick(&mut rt, "button", strings::COPY_MARKDOWN);
    advance(&mut rt, 0.05);
    assert!(
        rt.find_by_role("dialog", strings::SHARE_SHEET_TITLE)
            .is_err()
    );
    assert!(
        has_notice(&rt, "alert", strings::COPY_FAILED_MARKDOWN),
        "clipboard failure shows role=alert 无法复制 Markdown"
    );
    assert!(!has_notice(&rt, "status", strings::COPIED_MARKDOWN));
    assert!(
        rt.elements()
            .iter()
            .any(|e| !e.exiting && e.text.as_deref() == Some(strings::COPY_FAILED_MARKDOWN))
    );
    assert_eq!(root.read_text("山间小记.md"), "# 山间小记\n\n原始内容。\n");
    advance(&mut rt, 2.2);
    assert!(!has_notice(&rt, "alert", strings::COPY_FAILED_MARKDOWN));
}

#[test]
fn share_fake_receives_filename_and_latest_source_without_side_effects() {
    let root = actions_fixture();
    let fake = FakeSharer::ok();
    let state = action_state(&root, fake.clone());
    let mut rt = launch_state_in(state, false, (390.0, 844.0));
    open_card(&mut rt, "山间小记.md");
    tap_quick(&mut rt, "button", strings::EDIT);
    ensure_editor_focused(&mut rt);
    type_text(&mut rt, "分享前未保存");
    let expected = textbox_text(&rt);
    assert!(expected.contains("分享前未保存"));
    assert_eq!(root.read_text("山间小记.md"), "# 山间小记\n\n原始内容。\n");

    open_sheet(&mut rt);
    tap_quick(&mut rt, "button", strings::SHARE_MARKDOWN);
    advance(&mut rt, 0.05);
    assert!(
        rt.find_by_role("dialog", strings::SHARE_SHEET_TITLE)
            .is_err()
    );
    let calls = fake.calls();
    assert_eq!(calls.len(), 1, "one share hand-off");
    assert_eq!(calls[0].0, "山间小记.md", "subject is the file name");
    assert_eq!(
        calls[0].1, expected,
        "markdown is the latest in-memory source"
    );
    // No success notice for a share hand-off; document/source/disk untouched before debounce.
    assert!(!has_notice(&rt, "alert", strings::SHARE_FAILED));
    assert!(!has_notice(&rt, "status", strings::COPIED_MARKDOWN));
    assert_eq!(textbox_text(&rt), expected);
    assert_eq!(root.read_text("山间小记.md"), "# 山间小记\n\n原始内容。\n");
    assert!(
        rt.find_by_role("button", strings::SHARE)
            .expect("edit share trigger")
            .focused
    );
    // Normal debounced autosave still writes the edit exactly once.
    advance(&mut rt, 0.8);
    assert_eq!(root.read_text("山间小记.md"), expected);

    // Preview share uses the same model and hands off the latest saved source.
    tap_button(&mut rt, strings::PREVIEW);
    open_sheet(&mut rt);
    tap_quick(&mut rt, "button", strings::SHARE_MARKDOWN);
    let calls = fake.calls();
    assert_eq!(calls.len(), 2, "preview share hand-off recorded");
    assert_eq!(calls[1].0, "山间小记.md");
    assert_eq!(calls[1].1, expected);
    assert!(
        rt.find_by_role("dialog", strings::SHARE_SHEET_TITLE)
            .is_err()
    );
    assert!(!has_notice(&rt, "alert", strings::SHARE_FAILED));
    assert_eq!(root.read_text("山间小记.md"), expected);
}

#[test]
fn share_errors_show_alert_notice_and_close_sheet() {
    for (error, label) in [
        (ShareError::Unavailable, "unavailable"),
        (ShareError::Failed, "failed"),
    ] {
        let root = actions_fixture();
        let fake = FakeSharer::returning(Err(error));
        let state = action_state(&root, fake.clone());
        let mut rt = launch_state_in(state, false, (390.0, 844.0));
        open_card(&mut rt, "山间小记.md");
        open_sheet(&mut rt);
        tap_quick(&mut rt, "button", strings::SHARE_MARKDOWN);
        advance(&mut rt, 0.05);
        assert!(
            rt.find_by_role("dialog", strings::SHARE_SHEET_TITLE)
                .is_err(),
            "{label}: sheet closes after error"
        );
        assert_eq!(fake.calls().len(), 1);
        assert_eq!(fake.calls()[0].0, "山间小记.md");
        assert!(
            has_notice(&rt, "alert", strings::SHARE_FAILED),
            "{label}: role=alert 无法打开系统分享 shown"
        );
        assert!(
            rt.elements()
                .iter()
                .any(|e| !e.exiting && e.text.as_deref() == Some(strings::SHARE_FAILED))
        );
        assert_eq!(root.read_text("山间小记.md"), "# 山间小记\n\n原始内容。\n");
        advance(&mut rt, 2.2);
        assert!(!has_notice(&rt, "alert", strings::SHARE_FAILED));
    }

    // Host default sharer behaves as unavailable.
    let root = actions_fixture();
    let state = State::with_root(NotesRoot::local(LocalDir::new(root.path())));
    let mut rt = launch_state_in(state, false, (390.0, 844.0));
    open_card(&mut rt, "山间小记.md");
    open_sheet(&mut rt);
    tap_quick(&mut rt, "button", strings::SHARE_MARKDOWN);
    advance(&mut rt, 0.05);
    assert!(has_notice(&rt, "alert", strings::SHARE_FAILED));
    let _ = UnavailableSharer;
}

#[test]
fn no_open_document_means_no_share_or_copy_action() {
    let root = actions_fixture();
    let fake = FakeSharer::ok();
    let state = action_state(&root, fake.clone());
    let (mut rt, clipboard) = launch_state_with_clipboard(state, false, (390.0, 844.0));
    assert!(
        rt.find_by_role("button", strings::SHARE).is_err(),
        "library has no share trigger"
    );
    rt.update(|s: &mut State, tx: &mut rune::Tx| {
        s.open_share_sheet();
        s.copy_markdown(tx);
        s.share_markdown(tx);
    });
    rt.frame(0.0);
    advance(&mut rt, 0.2);
    assert!(
        rt.find_by_role("dialog", strings::SHARE_SHEET_TITLE)
            .is_err()
    );
    assert!(fake.calls().is_empty());
    assert!(clipboard.text().is_none());
    assert_eq!(root.read_text("山间小记.md"), "# 山间小记\n\n原始内容。\n");
}

#[test]
fn share_sheet_and_edit_topbar_fit_both_viewports_with_long_filename() {
    for viewport in [(390.0, 844.0), (360.0, 640.0)] {
        let root = TempRoot::new("actions-geometry");
        let long_name = "很长很长的山间旅行笔记文件名用于检查截断与按钮不重叠.md";
        root.file(long_name, "# 标题\n\n正文。\n");
        let state = action_state(&root, FakeSharer::ok());
        let mut rt = launch_state_in(state, false, viewport);
        open_card(&mut rt, long_name);

        let topbar = rt
            .find_by_role("navigation", strings::DOC_NAV)
            .expect("preview topbar");
        for name in [
            strings::BACK,
            strings::READING,
            strings::OUTLINE,
            strings::SHARE,
        ] {
            let button = rt
                .find_by_role_in(&topbar.path, "button", name)
                .unwrap_or_else(|err| panic!("preview {name} at {viewport:?}: {err}"));
            assert_rect_inside_viewport(button.rect, viewport, "preview topbar button");
        }
        open_sheet(&mut rt);
        let dialog = rt
            .find_by_role("dialog", strings::SHARE_SHEET_TITLE)
            .expect("share sheet");
        assert_rect_inside_viewport(dialog.rect, viewport, "share sheet inside viewport");
        for action in [
            strings::COPY_MARKDOWN,
            strings::SHARE_MARKDOWN,
            strings::CANCEL,
        ] {
            let button = rt
                .find_by_role_in(&dialog.path, "button", action)
                .unwrap_or_else(|err| panic!("share action {action}: {err}"));
            assert_rect_inside_viewport(
                button.rect,
                viewport,
                &format!("share action {action} at {viewport:?}"),
            );
            assert!(
                button.rect[0] >= dialog.rect[0] - 0.5
                    && button.rect[0] + button.rect[2] <= dialog.rect[0] + dialog.rect[2] + 0.5,
                "share action inside sheet at {viewport:?}: button={:?} dialog={:?}",
                button.rect,
                dialog.rect
            );
        }
        // Long file name is truncated inside the sheet.
        let filename = rt
            .elements()
            .into_iter()
            .find(|e| !e.exiting && e.text.as_deref() == Some(long_name))
            .expect("share sheet filename");
        assert!(
            filename.rect[0] >= dialog.rect[0]
                && filename.rect[0] + filename.rect[2] <= dialog.rect[0] + dialog.rect[2] + 0.5,
            "long filename fits sheet width at {viewport:?}: {:?} dialog={:?}",
            filename.rect,
            dialog.rect
        );
        tap_quick(&mut rt, "button", strings::CANCEL);

        // Edit top bar keeps its three actions inside 390/360 and truncates document info.
        tap_button(&mut rt, strings::EDIT);
        let topbar = rt
            .find_by_role("navigation", strings::DOC_NAV)
            .expect("edit topbar");
        let mut buttons = Vec::new();
        for name in [
            strings::BACK,
            strings::FIND,
            strings::OUTLINE,
            strings::SHARE,
        ] {
            let button = rt
                .find_by_role_in(&topbar.path, "button", name)
                .unwrap_or_else(|err| panic!("edit {name} at {viewport:?}: {err}"));
            assert_rect_inside_viewport(button.rect, viewport, "edit topbar button");
            buttons.push(button);
        }
        let doc_name = rt
            .elements()
            .into_iter()
            .find(|e| !e.exiting && e.text.as_deref() == Some(long_name))
            .expect("edit doc name");
        let find = &buttons[1];
        assert!(
            doc_name.rect[0] >= 0.0 && doc_name.rect[0] + doc_name.rect[2] <= find.rect[0] + 0.5,
            "edit doc name truncates before find button at {viewport:?}: name={:?} find={:?}",
            doc_name.rect,
            find.rect
        );
        assert_rect_inside_viewport(doc_name.rect, viewport, "edit doc name");
        assert!(doc_name.truncate, "long edit doc name is truncated");
        open_sheet(&mut rt);
        let dialog = rt
            .find_by_role("dialog", strings::SHARE_SHEET_TITLE)
            .expect("edit share sheet");
        assert_rect_inside_viewport(dialog.rect, viewport, "edit share sheet");
        tap_quick(&mut rt, "button", strings::CANCEL);
    }
}

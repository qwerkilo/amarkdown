//! Android file-manager external Markdown opening acceptance tests through the single headless
//! Rune app seam. A fake `ExternalDocuments` stands in for the Android JNI bridge; assertions use
//! only observable roles/names/visible text/geometry/file bytes and the injected fake's captures.

mod common;

use common::*;

use amarkdown::State;
use amarkdown::files::{FileError, LocalDir};
use amarkdown::root::{FolderState, NotesRoot};
use amarkdown::strings;
use rune::Runtime;

fn open_external(rt: &mut Runtime<State>, fake: &FakeExternalDocuments, name: &str, content: &str) {
    fake.deliver_open(name, content);
    pump(rt);
}

fn enter_source_and_type(rt: &mut Runtime<State>, text: &str) {
    tap_button(rt, strings::SOURCE);
    ensure_editor_focused(rt);
    type_text(rt, text);
}

fn assert_library_cleanly_returned(rt: &Runtime<State>, expected_note: Option<&str>) {
    assert!(rt.find_by_role("heading", strings::LIB_TITLE).is_ok());
    assert!(rt.find_by_role("navigation", strings::DOC_NAV).is_err());
    let elements = rt.elements();
    if let Some(note) = expected_note {
        assert!(has_text(&elements, note), "library still shows {note}");
    }
    for element in &elements {
        if !element.exiting {
            assert_ne!(
                element.accessible_name.as_deref(),
                Some("外部文件.md"),
                "external document must not become a library row"
            );
        }
    }
}

#[test]
fn external_open_from_library_shows_preview_and_back_returns_without_adding_row() {
    let root = TempRoot::new("external-open-basic");
    root.file("note.md", "# 库内笔记\n\n正文\n");
    let fake = FakeExternalDocuments::new();
    let mut rt = launch_in_with_external(root.path(), fake.clone());

    open_external(&mut rt, &fake, "外部文件.md", "# 外部标题\n\n外部正文。\n");

    assert!(rt.find_by_role("navigation", strings::DOC_NAV).is_ok());
    let elements = rt.elements();
    assert!(has_text(&elements, "外部标题"));
    assert!(has_text_containing(&elements, "外部正文。"));
    assert!(has_text_containing(&elements, "外部文件.md"));
    assert!(rt.find_by_role("heading", strings::LIB_TITLE).is_err());
    assert_eq!(fake.accepted(), 1);

    tap_button(&mut rt, strings::BACK);
    assert_library_cleanly_returned(&rt, Some("note.md"));
    assert_eq!(fake.cleared(), 1);
}

#[test]
fn external_instant_and_source_edits_autosave_back_to_active_uri() {
    let root = TempRoot::new("external-edit");
    root.file("note.md", "# 库内\n\n正文\n");
    let fake = FakeExternalDocuments::new();
    let mut rt = launch_in_with_external(root.path(), fake.clone());

    open_external(&mut rt, &fake, "外部编辑.md", "# 标题\n\n段落正文\n");

    // Instant-preview inline edit on the external document.
    rt.click_by_role(
        "article",
        &strings::edit_block_label(2, strings::BLOCK_PARAGRAPH),
    );
    advance(&mut rt, 0.15);
    let block_editor = rt
        .find_by_role("textbox", strings::BLOCK_EDITOR_LABEL)
        .expect("active inline block editor");
    assert!(
        block_editor.focused,
        "clicking an external block focuses it"
    );
    type_text(&mut rt, "即时");
    advance(&mut rt, 0.7);
    let writes = fake.writes();
    assert!(
        writes
            .last()
            .is_some_and(|bytes| String::from_utf8_lossy(bytes).contains("即时")),
        "instant edit autosaves to the external URI: {writes:?}"
    );
    assert!(has_text(&rt.elements(), strings::SAVED));

    // Source-editor edit shares the same external session/provider.
    tap_button(&mut rt, strings::SOURCE);
    ensure_editor_focused(&mut rt);
    type_text(&mut rt, "源码");
    advance(&mut rt, 0.7);
    let writes = fake.writes();
    let saved = String::from_utf8(writes.last().cloned().expect("write")).expect("utf8");
    assert!(
        saved.contains("即时") && saved.contains("源码"),
        "saved: {saved:?}"
    );
    assert!(has_text(&rt.elements(), strings::SAVED));

    tap_button(&mut rt, strings::BACK);
    assert_library_cleanly_returned(&rt, Some("note.md"));
    assert_eq!(fake.cleared(), 1);
}

#[test]
fn external_save_failure_keeps_draft_and_retry_writes_when_provider_recovers() {
    let root = TempRoot::new("external-save-fail");
    root.file("note.md", "# 库内\n\n正文\n");
    let fake = FakeExternalDocuments::new();
    let mut rt = launch_in_with_external(root.path(), fake.clone());
    open_external(&mut rt, &fake, "外部失败.md", "# 标题\n\n旧正文\n");

    fake.fail_writes(Some(FileError::Unwritable));
    enter_source_and_type(&mut rt, "失败草稿");
    advance(&mut rt, 0.7);

    let elements = rt.elements();
    assert!(has_text(&elements, strings::SAVE_FAILED));
    assert!(rt.find_by_role("button", strings::RETRY_SAVE).is_ok());
    assert!(textbox_text(&rt).contains("失败草稿"));
    assert!(
        fake.writes()
            .last()
            .is_some_and(|bytes| String::from_utf8_lossy(bytes).contains("失败草稿")),
        "failed write still attempted the external active URI"
    );
    assert!(!has_text(&elements, strings::SAVED));

    fake.fail_writes(None);
    tap_button(&mut rt, strings::RETRY_SAVE);
    advance(&mut rt, 0.2);
    let elements = rt.elements();
    assert!(has_text(&elements, strings::SAVED));
    assert!(!has_text(&elements, strings::SAVE_FAILED));
    assert!(rt.find_by_role("button", strings::RETRY_SAVE).is_err());
    assert!(
        fake.writes()
            .last()
            .is_some_and(|bytes| String::from_utf8_lossy(bytes).contains("失败草稿")),
        "retry writes the retained draft after recovery"
    );

    tap_button(&mut rt, strings::BACK);
    assert_library_cleanly_returned(&rt, Some("note.md"));
    assert_eq!(fake.cleared(), 1);
}

#[test]
fn external_back_flush_failure_stays_with_draft_and_retry_then_back_clears() {
    let root = TempRoot::new("external-back-fail");
    root.file("note.md", "# 库内\n\n正文\n");
    let fake = FakeExternalDocuments::new();
    let mut rt = launch_in_with_external(root.path(), fake.clone());
    open_external(&mut rt, &fake, "外部返回.md", "# 标题\n\n旧正文\n");

    enter_source_and_type(&mut rt, "返回草稿");
    fake.fail_writes(Some(FileError::Unwritable));
    tap_button(&mut rt, strings::BACK);

    // Back is blocked by the failed flush: the external draft, status and retry remain.
    assert!(rt.find_by_role("navigation", strings::DOC_NAV).is_ok());
    assert!(rt.find_by_role("heading", strings::LIB_TITLE).is_err());
    let elements = rt.elements();
    assert!(has_text(&elements, strings::SAVE_FAILED));
    assert!(rt.find_by_role("button", strings::RETRY_SAVE).is_ok());
    assert!(textbox_text(&rt).contains("返回草稿"));
    assert_eq!(fake.cleared(), 0);

    fake.fail_writes(None);
    tap_button(&mut rt, strings::RETRY_SAVE);
    advance(&mut rt, 0.2);
    assert!(has_text(&rt.elements(), strings::SAVED));
    assert!(
        fake.writes()
            .last()
            .is_some_and(|bytes| String::from_utf8_lossy(bytes).contains("返回草稿"))
    );

    tap_button(&mut rt, strings::BACK);
    assert_library_cleanly_returned(&rt, Some("note.md"));
    assert_eq!(fake.cleared(), 1);
}

#[test]
fn external_open_while_library_note_dirty_flushes_library_draft_first() {
    let root = TempRoot::new("external-flush-library");
    root.file("note.md", "# 库内\n\n旧正文\n");
    let dir = LocalDir::new(root.path());
    let fake = FakeExternalDocuments::new();
    let state = State::with_root(NotesRoot::local(dir)).with_external_documents(fake.clone());
    let mut rt = launch_state(state, false);

    open_card(&mut rt, "note.md");
    enter_source_and_type(&mut rt, "库内草稿");
    assert!(!root.read_text("note.md").contains("库内草稿"));

    fake.deliver_open("外部.md", "# 外部\n\n外部内容\n");
    pump(&mut rt);

    assert!(
        root.read_text("note.md").contains("库内草稿"),
        "current library draft is flushed to the library provider before opening external"
    );
    assert!(rt.find_by_role("navigation", strings::DOC_NAV).is_ok());
    let elements = rt.elements();
    assert!(has_text(&elements, "外部"));
    assert!(has_text_containing(&elements, "外部内容"));
    assert!(has_text_containing(&elements, "外部.md"));
    assert_eq!(fake.accepted(), 1);
    assert!(
        fake.writes().is_empty(),
        "library draft must never be written to the external fake"
    );

    tap_button(&mut rt, strings::BACK);
    assert_library_cleanly_returned(&rt, Some("note.md"));
    assert_eq!(fake.cleared(), 1);
}

#[test]
fn external_open_flush_failure_preserves_library_draft_and_blocks_switch() {
    let root = TempRoot::new("external-flush-fail");
    root.file("note.md", "# 库内\n\n旧正文\n");
    let dir = LocalDir::new(root.path());
    dir.set_writable(false);
    let fake = FakeExternalDocuments::new();
    let state =
        State::with_root(NotesRoot::local(dir.clone())).with_external_documents(fake.clone());
    let mut rt = launch_state(state, false);

    open_card(&mut rt, "note.md");
    enter_source_and_type(&mut rt, "保留草稿");
    fake.deliver_open("外部.md", "# 外部\n\n外部内容\n");
    pump(&mut rt);

    assert!(rt.find_by_role("navigation", strings::DOC_NAV).is_ok());
    let elements = rt.elements();
    assert!(has_text(&elements, strings::SAVE_FAILED));
    assert!(rt.find_by_role("button", strings::RETRY_SAVE).is_ok());
    assert!(textbox_text(&rt).contains("保留草稿"));
    assert!(!has_text_containing(&elements, "外部内容"));
    assert_eq!(fake.accepted(), 0);
    assert!(fake.discarded() >= 1);
    assert!(!root.read_text("note.md").contains("保留草稿"));

    dir.set_writable(true);
    tap_button(&mut rt, strings::RETRY_SAVE);
    advance(&mut rt, 0.2);
    assert!(has_text(&rt.elements(), strings::SAVED));
    assert!(root.read_text("note.md").contains("保留草稿"));
    assert!(
        !has_text_containing(&rt.elements(), "外部.md"),
        "failed external open is discarded rather than silently replacing the draft"
    );

    tap_button(&mut rt, strings::BACK);
    assert_library_cleanly_returned(&rt, Some("note.md"));
}

#[test]
fn second_external_open_flushes_current_external_draft_and_switches_to_latest() {
    let root = TempRoot::new("external-switch");
    root.file("note.md", "# 库内\n\n正文\n");
    let fake = FakeExternalDocuments::new();
    let mut rt = launch_in_with_external(root.path(), fake.clone());
    open_external(&mut rt, &fake, "外部一.md", "# 外部一\n\n旧内容\n");

    enter_source_and_type(&mut rt, "外部草稿一");
    fake.deliver_open("外部二.md", "# 外部二\n\n新内容\n");
    pump(&mut rt);

    assert_eq!(fake.accepted(), 2);
    assert!(
        fake.writes()
            .last()
            .is_some_and(|bytes| String::from_utf8_lossy(bytes).contains("外部草稿一")),
        "dirty external document is flushed to its active URI before switching"
    );
    let elements = rt.elements();
    assert!(has_text(&elements, "外部二"));
    assert!(has_text_containing(&elements, "新内容"));
    assert!(has_text_containing(&elements, "外部二.md"));

    tap_button(&mut rt, strings::BACK);
    assert_library_cleanly_returned(&rt, Some("note.md"));
    assert_eq!(fake.cleared(), 1);
}

#[test]
fn rapid_and_pending_external_opens_keep_latest_pending_result() {
    let root = TempRoot::new("external-rapid");
    root.file("note.md", "# 库内\n\n正文\n");
    let fake = FakeExternalDocuments::new();
    let mut rt = launch_in_with_external(root.path(), fake.clone());

    fake.queue_pending();
    pump(&mut rt);
    assert!(rt.find_by_role("heading", strings::LIB_TITLE).is_ok());
    assert_eq!(fake.accepted(), 0);

    fake.deliver_open("第一.md", "# 第一\n\n旧内容\n");
    fake.deliver_open("第二.md", "# 第二\n\n最新内容\n");
    pump(&mut rt);

    assert_eq!(fake.accepted(), 1);
    let elements = rt.elements();
    assert!(has_text(&elements, "第二"));
    assert!(has_text_containing(&elements, "最新内容"));
    assert!(!has_text_containing(&elements, "旧内容"));

    tap_button(&mut rt, strings::BACK);
    assert_library_cleanly_returned(&rt, Some("note.md"));
    assert_eq!(fake.cleared(), 1);
}

#[test]
fn external_open_failures_and_invalid_utf8_show_alert_and_preserve_current_content() {
    let root = TempRoot::new("external-fail-notice");
    root.file("note.md", "# 库内标题\n\n库内正文\n");
    let fake = FakeExternalDocuments::new();
    let mut rt = launch_in_with_external(root.path(), fake.clone());

    for (error, message) in [
        (
            ExternalOpenError::Unsupported,
            strings::EXTERNAL_OPEN_UNSUPPORTED,
        ),
        (
            ExternalOpenError::TooLarge,
            strings::EXTERNAL_OPEN_TOO_LARGE,
        ),
        (
            ExternalOpenError::ReadError,
            strings::EXTERNAL_OPEN_READ_FAILED,
        ),
    ] {
        fake.fail_open(error);
        pump(&mut rt);
        let alert = rt
            .find_by_role("alert", message)
            .unwrap_or_else(|err| panic!("external failure alert {message:?}: {err}"));
        assert_rect_inside_viewport(alert.rect, WINDOW, "external failure notice");
        assert!(rt.find_by_role("heading", strings::LIB_TITLE).is_ok());
        assert_eq!(fake.accepted(), 0);
        advance(&mut rt, 2.2);
        assert!(rt.find_by_role("alert", message).is_err());
    }

    open_card(&mut rt, "note.md");
    assert!(has_text_containing(&rt.elements(), "库内正文"));
    fake.deliver_open_bytes(Some("坏文件.md"), vec![0xff, 0xfe, 0xfd]);
    pump(&mut rt);

    assert!(
        rt.find_by_role("alert", strings::EXTERNAL_OPEN_READ_FAILED)
            .is_ok()
    );
    assert!(has_text_containing(&rt.elements(), "库内正文"));
    assert!(!has_text_containing(&rt.elements(), "坏文件.md"));
    assert_eq!(fake.accepted(), 0);
    assert!(fake.discarded() >= 1);
}

#[test]
fn external_open_and_back_work_without_authorized_library_folder() {
    for (folder_state, gate_title) in [
        (FolderState::Unselected, strings::ONBOARD_TITLE),
        (FolderState::Revoked, strings::REVOKED_TITLE),
    ] {
        let root = TempRoot::new("external-unauthorized");
        let (backend, _control) = TestBackend::new(root.path(), folder_state);
        let fake = FakeExternalDocuments::new();
        let state = State::with_root(NotesRoot::new(backend)).with_external_documents(fake.clone());
        let mut rt = launch_state(state, false);
        assert!(
            has_text(&rt.elements(), gate_title),
            "folder gate shown before external open"
        );

        open_external(&mut rt, &fake, "外部.md", "# 外部标题\n\n无授权也能打开\n");
        assert!(rt.find_by_role("navigation", strings::DOC_NAV).is_ok());
        let elements = rt.elements();
        assert!(has_text(&elements, "外部标题"));
        assert!(has_text_containing(&elements, "无授权也能打开"));
        assert!(
            !has_role_name(&rt, "button", strings::SETTINGS),
            "folder-gate settings gear stays hidden over an external document"
        );

        enter_source_and_type(&mut rt, "外部修改");
        advance(&mut rt, 0.7);
        assert!(
            fake.writes()
                .last()
                .is_some_and(|bytes| String::from_utf8_lossy(bytes).contains("外部修改"))
        );

        tap_button(&mut rt, strings::BACK);
        assert!(rt.find_by_role("navigation", strings::DOC_NAV).is_err());
        assert!(has_text(&rt.elements(), gate_title));
        assert_eq!(fake.cleared(), 1);
    }
}

#[test]
fn external_document_supports_outline_reading_stats_and_find() {
    let root = TempRoot::new("external-features");
    root.file("note.md", "# 库内\n\n正文\n");
    let fake = FakeExternalDocuments::new();
    let mut rt = launch_in_with_external(root.path(), fake.clone());
    open_external(
        &mut rt,
        &fake,
        "外部功能.md",
        "# 外部标题\n\n搜索正文内容\n",
    );

    let elements = rt.elements();
    assert!(has_text_containing(&elements, "外部功能.md"));
    assert!(has_text_containing(&elements, "搜索正文内容"));

    tap_button(&mut rt, strings::OUTLINE);
    assert!(rt.find_by_role("dialog", strings::OUTLINE).is_ok());
    let outline_elements = rt.elements();
    assert!(has_text(&outline_elements, "外部标题"));
    assert!(has_text(&outline_elements, strings::STATS_WORDS));
    press_escape(&mut rt);
    assert!(rt.find_by_role("dialog", strings::OUTLINE).is_err());

    tap_button(&mut rt, strings::READING);
    assert!(rt.find_by_role("button", strings::READING_EXIT).is_ok());
    assert!(rt.find_by_role("button", strings::SOURCE).is_err());
    assert!(has_text_containing(&rt.elements(), "搜索正文内容"));
    tap_button(&mut rt, strings::READING_EXIT);
    assert!(rt.find_by_role("button", strings::SOURCE).is_ok());

    tap_button(&mut rt, strings::SOURCE);
    tap_button(&mut rt, strings::FIND);
    assert!(rt.find_by_role("search", strings::FIND_TITLE).is_ok());
    replace_text_input(&mut rt, strings::FIND_QUERY_LABEL, "搜索");
    assert!(has_text(&rt.elements(), &strings::find_match_status(1, 1)));
    tap_button(&mut rt, strings::FIND_CLOSE);
    assert!(rt.find_by_role("search", strings::FIND_TITLE).is_err());
}

#[test]
fn external_preview_edit_and_failure_notice_pass_a11y_and_geometry_at_both_viewports() {
    for (size, dark) in [((390.0, 844.0), false), ((360.0, 640.0), true)] {
        let root = TempRoot::new("external-a11y");
        root.file("note.md", "# 库内\n\n正文\n");
        let fake = FakeExternalDocuments::new();
        let state = State::new(root.path()).with_external_documents(fake.clone());
        let mut rt = launch_state_in(state, dark, size);

        open_external(&mut rt, &fake, "外部.md", "# 外部标题\n\n外部正文\n");
        assert_a11y_clean(&rt, &format!("external preview at {size:?}"));
        let nav = rt
            .find_by_role("navigation", strings::DOC_NAV)
            .expect("external preview top bar");
        assert_rect_inside_viewport(nav.rect, size, "external preview top bar");

        tap_button(&mut rt, strings::SOURCE);
        assert_a11y_clean(&rt, &format!("external edit at {size:?}"));
        let editor = textbox_wrapper_rect(&rt, strings::EDITOR_LABEL);
        assert_rect_inside_viewport(editor, size, "external source editor");

        tap_button(&mut rt, strings::BACK);
        assert_library_cleanly_returned(&rt, Some("note.md"));
        fake.fail_open(ExternalOpenError::Unsupported);
        pump(&mut rt);
        let alert = rt
            .find_by_role("alert", strings::EXTERNAL_OPEN_UNSUPPORTED)
            .expect("external failure notice");
        assert_rect_inside_viewport(alert.rect, size, "external failure notice");
        assert_a11y_clean(&rt, &format!("library external failure at {size:?}"));
    }
}

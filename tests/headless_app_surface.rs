//! App-surface acceptance tests through the single headless Rune seam: screen transitions clear
//! overlays, reading mode and notices; overlay commands are mutually exclusive and screen-gated;
//! and a revoked folder authorization returns the surface to the gate cleanly.

mod common;

use common::*;

use amarkdown::State;
use amarkdown::root::{FolderState, NotesRoot};
use amarkdown::strings;
use rune::Runtime;

fn revoke_and_sync(rt: &mut Runtime<State>, control: &TestBackendControl) {
    control.set_state(FolderState::Revoked);
    rt.window_focus(false);
    rt.window_focus(true);
    advance(rt, 0.3);
}

fn grant_and_sync(rt: &mut Runtime<State>, control: &TestBackendControl) {
    control.set_state(FolderState::Ready);
    rt.window_focus(false);
    rt.window_focus(true);
    advance(rt, 0.3);
}

#[test]
fn palette_closes_on_preview_library_open_note_and_enter_edit_transitions() {
    let root = TempRoot::new("surface-palette");
    root.file("a.md", "# 甲文档\n\n甲正文。\n");
    root.file("b.md", "# 乙文档\n\n乙正文。\n");
    let mut rt = launch_in(root.path());

    open_doc(&mut rt, "a.md");
    tap_button(&mut rt, strings::SOURCE);
    tap_button(&mut rt, strings::PALETTE_OPEN);
    assert!(
        rt.find_by_role("dialog", strings::PALETTE_TITLE).is_ok(),
        "slash palette opens over the editor"
    );

    // Edit -> Preview -> Edit: the palette must not leak into preview or come back on return.
    rt.update(|s, _| s.show_preview());
    pump(&mut rt);
    assert!(
        rt.find_by_role("button", strings::SOURCE).is_ok(),
        "preview chrome is showing"
    );
    assert!(
        rt.find_by_role("dialog", strings::PALETTE_TITLE).is_err(),
        "preview transition closes the palette"
    );
    rt.update(|s, tx| s.enter_edit(tx));
    pump(&mut rt);
    assert!(
        rt.find_by_role("button", strings::PALETTE_OPEN).is_ok(),
        "edit chrome is showing"
    );
    assert!(
        rt.find_by_role("dialog", strings::PALETTE_TITLE).is_err(),
        "returning to edit does not resurrect the palette"
    );

    // Edit -> Library: palette cleared before returning to the library.
    tap_button(&mut rt, strings::PALETTE_OPEN);
    assert!(rt.find_by_role("dialog", strings::PALETTE_TITLE).is_ok());
    rt.update(|s, tx| s.back_to_library(tx));
    pump(&mut rt);
    assert!(rt.find_by_role("heading", strings::LIB_TITLE).is_ok());
    assert!(
        rt.find_by_role("dialog", strings::PALETTE_TITLE).is_err(),
        "back to library closes the palette"
    );

    // Edit -> open another note -> enter edit: palette cleared across both transitions.
    open_card(&mut rt, "a.md");
    tap_button(&mut rt, strings::SOURCE);
    tap_button(&mut rt, strings::PALETTE_OPEN);
    assert!(rt.find_by_role("dialog", strings::PALETTE_TITLE).is_ok());
    rt.update(|s, _| assert!(s.open_note("b.md")));
    pump(&mut rt);
    assert!(has_text_containing(&rt.elements(), "乙正文。"));
    assert!(
        rt.find_by_role("dialog", strings::PALETTE_TITLE).is_err(),
        "opening another note closes the palette"
    );
    rt.update(|s, tx| s.enter_edit(tx));
    pump(&mut rt);
    assert!(
        rt.find_by_role("dialog", strings::PALETTE_TITLE).is_err(),
        "entering edit after opening a note keeps the palette closed"
    );
}

#[test]
fn entering_reading_closes_share_sheet_and_exit_does_not_restore_it() {
    let root = TempRoot::new("surface-reading-share");
    root.file("note.md", "# 标题\n\n正文。\n");
    let mut rt = launch_in(root.path());

    open_doc(&mut rt, "note.md");
    tap_button(&mut rt, strings::SHARE);
    assert!(
        rt.find_by_role("dialog", strings::SHARE_SHEET_TITLE)
            .is_ok(),
        "share sheet opens before reading mode"
    );

    // The modal blocks the background 阅读 button; invoke the public surface transition directly.
    rt.update(|s, _| s.surface.enter_reading());
    pump(&mut rt);
    assert!(
        rt.find_by_role("button", strings::READING_EXIT).is_ok(),
        "reading mode becomes active"
    );
    assert!(
        rt.find_by_role("dialog", strings::SHARE_SHEET_TITLE)
            .is_err(),
        "entering reading closes the share sheet"
    );
    assert!(
        !has_text_containing(&rt.elements(), strings::SHARE_SHEET_TITLE),
        "share sheet title absent in reading mode"
    );
    assert!(
        rt.find_by_role("button", strings::COPY_MARKDOWN).is_err(),
        "share actions absent in reading mode"
    );

    tap_button(&mut rt, strings::READING_EXIT);
    advance(&mut rt, 0.25);
    assert!(
        rt.find_by_role("dialog", strings::SHARE_SHEET_TITLE)
            .is_err(),
        "exiting reading does not restore the share sheet"
    );
    assert!(
        rt.find_by_role("button", strings::SHARE).is_ok(),
        "normal preview chrome returns after exiting reading"
    );
}

#[test]
fn overlays_are_mutually_exclusive_and_screen_gated() {
    let root = TempRoot::new("surface-overlays");
    root.file("note.md", "# 标题\n\n正文。\n");
    let mut rt = launch_in(root.path());

    // Library: document overlays are illegal no-ops; settings is the only legal overlay.
    rt.update(|s, _| {
        s.surface.open_outline();
        s.surface.open_share_sheet();
        s.surface.open_palette();
    });
    pump(&mut rt);
    assert!(rt.find_by_role("dialog", strings::OUTLINE).is_err());
    assert!(
        rt.find_by_role("dialog", strings::SHARE_SHEET_TITLE)
            .is_err()
    );
    assert!(rt.find_by_role("dialog", strings::PALETTE_TITLE).is_err());
    tap_button(&mut rt, strings::SETTINGS);
    assert!(rt.find_by_role("dialog", strings::SETTINGS).is_ok());
    rt.update(|s, _| s.surface.close_settings());
    pump(&mut rt);
    assert!(rt.find_by_role("dialog", strings::SETTINGS).is_err());

    // Preview: illegal settings/palette calls leave the open outline untouched; share and outline
    // are mutually exclusive.
    open_doc(&mut rt, "note.md");
    tap_button(&mut rt, strings::OUTLINE);
    assert!(rt.find_by_role("dialog", strings::OUTLINE).is_ok());
    rt.update(|s, _| {
        s.surface.open_settings();
        s.surface.open_palette();
    });
    pump(&mut rt);
    assert!(
        rt.find_by_role("dialog", strings::SETTINGS).is_err(),
        "settings is illegal on preview"
    );
    assert!(
        rt.find_by_role("dialog", strings::PALETTE_TITLE).is_err(),
        "palette is illegal on preview"
    );
    assert!(
        rt.find_by_role("dialog", strings::OUTLINE).is_ok(),
        "illegal calls are no-ops and keep the legal outline open"
    );
    rt.update(|s, _| s.surface.open_share_sheet());
    pump(&mut rt);
    assert!(
        rt.find_by_role("dialog", strings::SHARE_SHEET_TITLE)
            .is_ok()
    );
    assert!(
        rt.find_by_role("dialog", strings::OUTLINE).is_err(),
        "opening share closes outline"
    );
    rt.update(|s, _| s.surface.open_outline());
    pump(&mut rt);
    assert!(rt.find_by_role("dialog", strings::OUTLINE).is_ok());
    assert!(
        rt.find_by_role("dialog", strings::SHARE_SHEET_TITLE)
            .is_err(),
        "opening outline closes share"
    );
    rt.update(|s, _| s.surface.close_outline());
    pump(&mut rt);
    assert!(rt.find_by_role("dialog", strings::OUTLINE).is_err());

    // Reading mode: every overlay command is a no-op.
    tap_button(&mut rt, strings::READING);
    assert!(rt.find_by_role("button", strings::READING_EXIT).is_ok());
    rt.update(|s, _| {
        s.surface.open_outline();
        s.surface.open_share_sheet();
        s.surface.open_settings();
        s.surface.open_palette();
    });
    pump(&mut rt);
    assert!(rt.find_by_role("button", strings::READING_EXIT).is_ok());
    assert!(rt.find_by_role("dialog", strings::OUTLINE).is_err());
    assert!(
        rt.find_by_role("dialog", strings::SHARE_SHEET_TITLE)
            .is_err()
    );
    assert!(rt.find_by_role("dialog", strings::SETTINGS).is_err());
    assert!(rt.find_by_role("dialog", strings::PALETTE_TITLE).is_err());
    tap_button(&mut rt, strings::READING_EXIT);
    advance(&mut rt, 0.25);

    // Edit: palette, outline and share are mutually exclusive.
    tap_button(&mut rt, strings::SOURCE);
    tap_button(&mut rt, strings::PALETTE_OPEN);
    assert!(rt.find_by_role("dialog", strings::PALETTE_TITLE).is_ok());
    rt.update(|s, _| s.surface.open_share_sheet());
    pump(&mut rt);
    assert!(
        rt.find_by_role("dialog", strings::SHARE_SHEET_TITLE)
            .is_ok()
    );
    assert!(
        rt.find_by_role("dialog", strings::PALETTE_TITLE).is_err(),
        "opening share closes palette"
    );
    rt.update(|s, _| s.surface.open_outline());
    pump(&mut rt);
    assert!(rt.find_by_role("dialog", strings::OUTLINE).is_ok());
    assert!(
        rt.find_by_role("dialog", strings::SHARE_SHEET_TITLE)
            .is_err(),
        "opening outline closes share on edit"
    );
    rt.update(|s, _| s.surface.open_palette());
    pump(&mut rt);
    assert!(rt.find_by_role("dialog", strings::PALETTE_TITLE).is_ok());
    assert!(
        rt.find_by_role("dialog", strings::OUTLINE).is_err(),
        "opening palette closes outline"
    );
}

#[test]
fn revoked_authorization_gate_clears_reading_overlays_and_notice() {
    let root = TempRoot::new("surface-revoke");
    root.file("note.md", "# 标题\n\n正文。\n");
    let (backend, control) = TestBackend::new(root.path(), FolderState::Ready);
    let state = State::with_root(NotesRoot::new(backend));
    let (mut rt, _clipboard) = launch_state_with_clipboard(state, false, WINDOW);

    // Reading mode is cleared as soon as authorization is revoked.
    open_card(&mut rt, "note.md");
    tap_button(&mut rt, strings::READING);
    assert!(rt.find_by_role("button", strings::READING_EXIT).is_ok());
    revoke_and_sync(&mut rt, &control);
    assert!(has_text(&rt.elements(), strings::REVOKED_TITLE));
    assert!(rt.find_by_role("button", strings::READING_EXIT).is_err());
    assert!(rt.find_by_role("dialog", strings::SETTINGS).is_err());
    grant_and_sync(&mut rt, &control);
    assert!(rt.find_by_role("heading", strings::LIB_TITLE).is_ok());
    assert!(rt.find_by_role("button", strings::READING_EXIT).is_err());

    // Settings dialog is cleared before reauthorization returns to the library.
    tap_button(&mut rt, strings::SETTINGS);
    assert!(rt.find_by_role("dialog", strings::SETTINGS).is_ok());
    revoke_and_sync(&mut rt, &control);
    assert!(has_text(&rt.elements(), strings::REVOKED_TITLE));
    assert!(rt.find_by_role("dialog", strings::SETTINGS).is_err());
    grant_and_sync(&mut rt, &control);
    assert!(rt.find_by_role("heading", strings::LIB_TITLE).is_ok());
    assert!(rt.find_by_role("dialog", strings::SETTINGS).is_err());

    // Share sheet and a copy notice are cleared by revocation.
    open_card(&mut rt, "note.md");
    tap_button(&mut rt, strings::SHARE);
    tap_button(&mut rt, strings::COPY_MARKDOWN);
    advance(&mut rt, 0.05);
    assert!(rt.find_by_role("status", strings::COPIED_MARKDOWN).is_ok());
    tap_button(&mut rt, strings::SHARE);
    assert!(
        rt.find_by_role("dialog", strings::SHARE_SHEET_TITLE)
            .is_ok()
    );
    revoke_and_sync(&mut rt, &control);
    assert!(has_text(&rt.elements(), strings::REVOKED_TITLE));
    assert!(
        rt.find_by_role("dialog", strings::SHARE_SHEET_TITLE)
            .is_err()
    );
    grant_and_sync(&mut rt, &control);
    assert!(rt.find_by_role("heading", strings::LIB_TITLE).is_ok());
    assert!(
        rt.find_by_role("dialog", strings::SHARE_SHEET_TITLE)
            .is_err()
    );
    assert!(rt.find_by_role("status", strings::COPIED_MARKDOWN).is_err());

    // Palette open in edit is cleared by revocation and does not leak back into edit.
    open_card(&mut rt, "note.md");
    assert!(
        rt.find_by_role("status", strings::COPIED_MARKDOWN).is_err(),
        "revoked gate cleared the copy notice before reopening the document"
    );
    tap_button(&mut rt, strings::SOURCE);
    tap_button(&mut rt, strings::PALETTE_OPEN);
    assert!(rt.find_by_role("dialog", strings::PALETTE_TITLE).is_ok());
    revoke_and_sync(&mut rt, &control);
    assert!(has_text(&rt.elements(), strings::REVOKED_TITLE));
    assert!(rt.find_by_role("dialog", strings::PALETTE_TITLE).is_err());
    grant_and_sync(&mut rt, &control);
    assert!(rt.find_by_role("heading", strings::LIB_TITLE).is_ok());
    open_card(&mut rt, "note.md");
    tap_button(&mut rt, strings::SOURCE);
    assert!(
        rt.find_by_role("dialog", strings::PALETTE_TITLE).is_err(),
        "revoked gate cleared the palette before returning to edit"
    );
}

//! Autosave preference acceptance through the single headless app seam: off by default, explicit
//! settings switch, and unsaved-exit prompt when leaving a dirty document.

mod common;

use common::*;

use amarkdown::State;
use amarkdown::root::{FolderState, NotesRoot};
use amarkdown::settings::{KEY_AUTOSAVE, MemorySettings, SettingsStore};
use amarkdown::strings;

fn states_has(rt: &Runtime<State>, role: &str, name: &str, state: &str) -> bool {
    a11y_states_for(rt, role, name)
        .unwrap_or_else(|| panic!("missing a11y node role={role} name={name:?}"))
        .iter()
        .any(|s| s == state)
}

fn scroll_settings_to_autosave(rt: &mut Runtime<State>) {
    for _ in 0..24 {
        let dialog = rt
            .find_by_role("dialog", strings::SETTINGS)
            .expect("settings dialog for scroll")
            .rect;
        let switch = rt
            .find_by_role("switch", strings::AUTOSAVE_LABEL)
            .expect("autosave switch for scroll");
        if switch.visible[3] >= switch.rect[3] - 0.5 && switch.visible[2] >= switch.rect[2] - 0.5 {
            return;
        }
        let x = dialog[0] + dialog[2] / 2.0;
        let below = switch.rect[1] + switch.rect[3] / 2.0 > dialog[1] + dialog[3] / 2.0;
        let (from, to) = if below {
            (
                (x, dialog[1] + dialog[3] - 80.0),
                (x, dialog[1] + dialog[3] - 170.0),
            )
        } else {
            ((x, dialog[1] + 80.0), (x, dialog[1] + 170.0))
        };
        swipe(rt, from, to);
    }
    panic!("could not scroll the autosave switch into view");
}

#[test]
fn autosave_is_off_by_default_and_edits_stay_in_memory() {
    let root = TempRoot::new("autosave-default-off");
    let original = "# 原文\n";
    root.file("note.md", original);
    let mut rt = launch_in_with_autosave(root.path(), false);
    open_doc(&mut rt, "note.md");
    tap_button(&mut rt, strings::SOURCE);
    ensure_editor_focused(&mut rt);
    type_text(&mut rt, "未保存草稿");
    let edited = textbox_text(&rt);
    assert_ne!(edited, original);

    advance(&mut rt, 0.8);
    assert_eq!(
        root.bytes("note.md"),
        original.as_bytes(),
        "autosave off must not write after the debounce"
    );
    assert!(has_text(&rt.elements(), strings::UNSAVED));

    tap_button(&mut rt, strings::SAVE);
    assert_eq!(root.bytes("note.md"), edited.as_bytes());
    assert!(has_text(&rt.elements(), strings::SAVED));
}

#[test]
fn settings_autosave_switch_enables_debounced_save() {
    let root = TempRoot::new("autosave-switch");
    root.file("note.md", "# 原文\n");
    let mut rt = launch_in_with_autosave(root.path(), false);
    tap_button(&mut rt, strings::SETTINGS);
    scroll_settings_to_autosave(&mut rt);
    assert!(
        rt.find_by_role("switch", strings::AUTOSAVE_LABEL).is_ok(),
        "autosave switch present"
    );
    assert!(states_has(
        &rt,
        "switch",
        strings::AUTOSAVE_LABEL,
        "unchecked"
    ));
    tap_role(&mut rt, "switch", strings::AUTOSAVE_LABEL);
    assert!(states_has(
        &rt,
        "switch",
        strings::AUTOSAVE_LABEL,
        "checked"
    ));
    tap_button(&mut rt, strings::CLOSE);

    open_doc(&mut rt, "note.md");
    tap_button(&mut rt, strings::SOURCE);
    ensure_editor_focused(&mut rt);
    type_text(&mut rt, "自动保存");
    let edited = textbox_text(&rt);
    advance(&mut rt, 0.8);
    assert_eq!(root.bytes("note.md"), edited.as_bytes());
    assert!(has_text(&rt.elements(), strings::SAVED));
}

#[test]
fn leaving_dirty_document_with_autosave_off_prompts_cancel_discard_and_save() {
    let root = TempRoot::new("autosave-exit-prompt");
    let original = "# 原文\n";
    root.file("note.md", original);
    let mut rt = launch_in_with_autosave(root.path(), false);
    open_doc(&mut rt, "note.md");
    tap_button(&mut rt, strings::SOURCE);
    ensure_editor_focused(&mut rt);
    type_text(&mut rt, "退出草稿");
    let edited = textbox_text(&rt);

    // Cancel keeps the document open and does not write.
    tap_button(&mut rt, strings::BACK);
    assert!(rt.find_by_role("dialog", strings::UNSAVED_TITLE).is_ok());
    assert_eq!(root.bytes("note.md"), original.as_bytes());
    tap_button(&mut rt, strings::CANCEL);
    assert!(rt.find_by_role("dialog", strings::UNSAVED_TITLE).is_err());
    assert_eq!(textbox_text(&rt), edited);
    assert_eq!(root.bytes("note.md"), original.as_bytes());

    // Discard leaves without writing.
    tap_button(&mut rt, strings::BACK);
    tap_button(&mut rt, strings::DISCARD);
    assert_eq!(root.bytes("note.md"), original.as_bytes());
    assert!(rt.find_by_role("heading", strings::LIB_TITLE).is_ok());

    // Re-open, edit and choose Save: writes then returns to library.
    open_doc(&mut rt, "note.md");
    tap_button(&mut rt, strings::SOURCE);
    ensure_editor_focused(&mut rt);
    type_text(&mut rt, "保存退出");
    let saved = textbox_text(&rt);
    tap_button(&mut rt, strings::BACK);
    tap_button(&mut rt, strings::SAVE);
    assert_eq!(root.bytes("note.md"), saved.as_bytes());
    assert!(rt.find_by_role("heading", strings::LIB_TITLE).is_ok());
}

#[test]
fn autosave_preference_persists_in_settings_store() {
    let root = TempRoot::new("autosave-persist");
    root.file("note.md", "# 原文\n");
    let store = MemorySettings::new();
    let shared = store.clone();
    let (backend, _control) = TestBackend::new(root.path(), FolderState::Ready);
    let state = State::with_settings(NotesRoot::new(backend), store);
    let mut rt = launch_state_raw(state, false);
    tap_button(&mut rt, strings::SETTINGS);
    scroll_settings_to_autosave(&mut rt);
    assert!(
        states_has(&rt, "switch", strings::AUTOSAVE_LABEL, "unchecked"),
        "default off"
    );
    tap_role(&mut rt, "switch", strings::AUTOSAVE_LABEL);
    assert_eq!(
        shared.get(KEY_AUTOSAVE).as_deref(),
        Some("true"),
        "switch persists to the settings store"
    );
}

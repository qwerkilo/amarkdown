//! Shared integration-test harness: temp notes roots, headless app launchers, element-tree and
//! PNG queries, and deterministic polling helpers. Kept in one place so every headless suite
//! asserts the same external behavior through the same seam.

#![allow(dead_code)]

pub use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
pub use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use amarkdown::external::{ExternalDocuments, ExternalOpenState};
pub use amarkdown::files::{Entry, FileError, FileProvider, LocalDir};
pub use amarkdown::root::{FolderState, NotesRoot, RootBackend};
#[allow(unused_imports)]
pub use amarkdown::settings::{
    AppearanceMode, FontSize, KEY_AUTOSAVE, KEY_CUSTOM_THEMES, MemorySettings, SettingsStore,
};
use amarkdown::share::{ShareError, Sharer};
use amarkdown::theme_file::{ThemeFileIo, ThemeFileOpenOutcome, ThemeFileSaveOutcome};
pub use amarkdown::{State, app_with_state, strings, theme};
pub use rune::{ElementInfo, Env, Key, KeyEvent, Mods, Runtime, TouchPhase};
pub use rune_json::Value as Json;
pub use rune_kit::syntax::Syntax;

mod theme_helpers;
#[allow(unused_imports)]
pub use theme_helpers::*;

pub const WINDOW: (f32, f32) = (390.0, 844.0);

// ---------------------------------------------------------------------------------------------
// Virtual clock and deterministic polling.
// ---------------------------------------------------------------------------------------------

pub fn advance(rt: &mut Runtime<State>, seconds: f64) {
    let step: f64 = 1.0 / 60.0;
    let mut remaining = seconds;
    while remaining > 1e-9 {
        let dt = step.min(remaining);
        rt.frame(dt);
        remaining -= dt;
    }
}

pub fn pump(rt: &mut Runtime<State>) {
    rt.frame(0.0);
    advance(rt, 0.7);
}

/// Pumps the runtime (frame 0) while a real background worker runs, sleeping briefly on the host
/// thread until `done` observes the result; then advances a short virtual step to settle UI.
pub fn pump_until(rt: &mut Runtime<State>, what: &str, done: impl Fn(&State) -> bool) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    loop {
        rt.frame(0.0);
        if done(&rt.state) {
            advance(rt, 0.1);
            return;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "timed out waiting for {what}"
        );
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
}

/// Pumps headlessly (frame 0) until `done` observes the live element tree, yielding host time for
/// real background workers (such as the Rune math typesetter) instead of using a wall-clock
/// deadline. After readiness, advances a short virtual step so layout settles.
pub fn pump_until_elements(
    rt: &mut Runtime<State>,
    what: &str,
    done: impl Fn(&[ElementInfo]) -> bool,
) -> Vec<ElementInfo> {
    for _ in 0..100_000 {
        rt.frame(0.0);
        let elements = rt.elements();
        if done(&elements) {
            advance(rt, 0.1);
            return rt.elements();
        }
        std::thread::yield_now();
    }
    panic!("timed out pumping frames for {what}");
}

// ---------------------------------------------------------------------------------------------
// Headless app launchers.
// ---------------------------------------------------------------------------------------------

pub fn launch_in(root: &Path) -> Runtime<State> {
    let mut rt =
        app_with_state(autosave_on_state(root)).headless_runtime(WINDOW, Env::new(false, 2.0));
    pump(&mut rt);
    rt
}

/// Launches with an explicit autosave preference; `false` is the production default.
pub fn launch_in_with_autosave(root: &Path, autosave: bool) -> Runtime<State> {
    let mut rt = app_with_state(state_with_autosave(root, autosave))
        .headless_runtime(WINDOW, Env::new(false, 2.0));
    pump(&mut rt);
    rt
}

pub fn autosave_on_state(root: &Path) -> State {
    legacy_autosave_state(State::new(root))
}

pub fn state_with_autosave(root: &Path, autosave: bool) -> State {
    let store = MemorySettings::new();
    let _ = store.set(KEY_AUTOSAVE, if autosave { "true" } else { "false" });
    State::with_settings(NotesRoot::local(LocalDir::new(root)), store)
}

pub fn launch_with_local(root: &Path) -> (Runtime<State>, LocalDir) {
    let dir = LocalDir::new(root);
    let handle = dir.clone();
    let state = State::with_settings(NotesRoot::local(dir), {
        let store = MemorySettings::new();
        let _ = store.set(KEY_AUTOSAVE, "true");
        store
    });
    let mut rt = app_with_state(state).headless_runtime(WINDOW, Env::new(false, 2.0));
    pump(&mut rt);
    (rt, handle)
}

pub fn launch_state(state: State, dark: bool) -> Runtime<State> {
    launch_state_in(state, dark, WINDOW)
}

pub fn launch_state_in(state: State, dark: bool, size: (f32, f32)) -> Runtime<State> {
    let mut rt =
        app_with_state(legacy_autosave_state(state)).headless_runtime(size, Env::new(dark, 2.0));
    pump(&mut rt);
    rt
}

/// Launches without forcing the legacy debounce-autosave behavior (for default-off tests).
pub fn launch_state_raw(state: State, dark: bool) -> Runtime<State> {
    let mut rt = app_with_state(state).headless_runtime(WINDOW, Env::new(dark, 2.0));
    pump(&mut rt);
    rt
}

pub fn legacy_autosave_state(mut state: State) -> State {
    state.settings.autosave = true;
    state.session.set_autosave_enabled(true, 0.0);
    state
}

pub fn launch_state_with_clipboard(
    state: State,
    dark: bool,
    size: (f32, f32),
) -> (Runtime<State>, rune::clipboard::MemoryClipboard) {
    let mut rt =
        app_with_state(legacy_autosave_state(state)).headless_runtime(size, Env::new(dark, 2.0));
    let clipboard = rune::clipboard::memory();
    rt.use_clipboard(&clipboard);
    pump(&mut rt);
    (rt, clipboard)
}

pub fn launch_local(root: &Path, dark: bool) -> Runtime<State> {
    launch_state(autosave_on_state(root), dark)
}

pub fn launch_theme(root: &Path, dark: bool) -> Runtime<State> {
    launch_state(autosave_on_state(root), dark)
}

/// Launches a local-notes app with an injected external file-manager seam.
pub fn launch_in_with_external(root: &Path, docs: FakeExternalDocuments) -> Runtime<State> {
    launch_state(autosave_on_state(root).with_external_documents(docs), false)
}

pub fn launch_default() -> Runtime<State> {
    let mut rt = app_with_state(State::default()).headless_runtime(WINDOW, Env::new(false, 2.0));
    pump(&mut rt);
    rt
}

// ---------------------------------------------------------------------------------------------
// Temp notes roots and fixture paths.
// ---------------------------------------------------------------------------------------------

pub fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

pub fn fixture_path(name: &str) -> PathBuf {
    fixtures_dir().join(name)
}

pub fn fixture_text(name: &str) -> String {
    std::fs::read_to_string(fixture_path(name)).expect("fixture readable")
}

pub struct TempRoot {
    path: PathBuf,
}

impl TempRoot {
    pub fn new(tag: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "amarkdown-test-{tag}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("create temp notes root");
        Self { path }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn file(&self, rel: &str, content: &str) {
        self.write_bytes(rel, content.as_bytes());
    }

    pub fn write(&self, rel: &str, content: &str) {
        self.file(rel, content);
    }

    pub fn write_bytes(&self, rel: &str, content: &[u8]) {
        let path = self.path.join(rel);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("create parent dir");
        }
        std::fs::write(path, content).expect("write temp file");
    }

    pub fn bytes_file(&self, rel: &str, content: &[u8]) -> PathBuf {
        let path = self.path.join(rel);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("create parent dir");
        }
        std::fs::write(&path, content).expect("write temp bytes file");
        path
    }

    pub fn dir(&self, rel: &str) {
        std::fs::create_dir_all(self.path.join(rel)).expect("create fixture dir");
    }

    pub fn copy_fixture(&self, name: &str) {
        std::fs::copy(fixtures_dir().join(name), self.path.join(name))
            .expect("copy fixture into temp root");
    }

    pub fn bytes(&self, rel: &str) -> Vec<u8> {
        std::fs::read(self.path.join(rel)).expect("read temp bytes")
    }

    pub fn read_text(&self, rel: &str) -> String {
        std::fs::read_to_string(self.path.join(rel)).expect("read temp text")
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

// ---------------------------------------------------------------------------------------------
// Shared scriptable backend wrapper (state, per-directory list errors, revoke-on-create).
// ---------------------------------------------------------------------------------------------

#[derive(Clone)]
pub struct TestBackendControl {
    state: Arc<Mutex<FolderState>>,
    denied_lists: Arc<Mutex<HashSet<String>>>,
    revoke_on_create: Arc<AtomicBool>,
    read_errors: Arc<Mutex<HashMap<String, FileError>>>,
    write_error: Arc<Mutex<Option<FileError>>>,
    rename_calls: Arc<AtomicUsize>,
    delete_calls: Arc<AtomicUsize>,
}

impl TestBackendControl {
    fn new(state: FolderState) -> Self {
        Self {
            state: Arc::new(Mutex::new(state)),
            denied_lists: Arc::new(Mutex::new(HashSet::new())),
            revoke_on_create: Arc::new(AtomicBool::new(false)),
            read_errors: Arc::new(Mutex::new(HashMap::new())),
            write_error: Arc::new(Mutex::new(None)),
            rename_calls: Arc::new(AtomicUsize::new(0)),
            delete_calls: Arc::new(AtomicUsize::new(0)),
        }
    }

    /// Number of provider `rename` calls attempted (including rejected revoked-access calls).
    pub fn rename_calls(&self) -> usize {
        self.rename_calls.load(Ordering::SeqCst)
    }

    /// Number of provider `delete` calls attempted (including rejected revoked-access calls).
    pub fn delete_calls(&self) -> usize {
        self.delete_calls.load(Ordering::SeqCst)
    }

    pub fn set_state(&self, state: FolderState) {
        *self.state.lock().unwrap() = state;
    }

    pub fn deny_list(&self, dir: &str, denied: bool) {
        let mut lists = denied_lists(&self.denied_lists);
        if denied {
            lists.insert(dir.to_owned());
        } else {
            lists.remove(dir);
        }
    }

    pub fn revoke_on_create(&self, enabled: bool) {
        self.revoke_on_create.store(enabled, Ordering::SeqCst);
    }

    /// Scripts `read`/`read_text` for one root-relative path to fail with `error`.
    pub fn fail_read(&self, name: &str, error: Option<FileError>) {
        let mut errors = self.read_errors.lock().unwrap();
        match error {
            Some(error) => {
                errors.insert(name.to_owned(), error);
            }
            None => {
                errors.remove(name);
            }
        }
    }

    /// Scripts the next `write` calls to fail with `error`; `None` restores normal writes.
    pub fn fail_write(&self, error: Option<FileError>) {
        *self.write_error.lock().unwrap() = error;
    }

    fn read_error(&self, name: &str) -> Option<FileError> {
        self.read_errors.lock().unwrap().get(name).copied()
    }
}

fn denied_lists(lists: &Mutex<HashSet<String>>) -> std::sync::MutexGuard<'_, HashSet<String>> {
    lists.lock().unwrap()
}

/// Local-directory backend with scripted authorization state, per-directory list failures and an
/// optional revoke-on-create behavior; keeps all forwarding boilerplate in one place.
pub struct TestBackend {
    dir: LocalDir,
    control: TestBackendControl,
}

impl TestBackend {
    pub fn new(root: &Path, state: FolderState) -> (Self, TestBackendControl) {
        let control = TestBackendControl::new(state);
        (
            Self {
                dir: LocalDir::new(root),
                control: control.clone(),
            },
            control,
        )
    }

    fn ready(&self) -> bool {
        *self.control.state.lock().unwrap() == FolderState::Ready
    }

    fn check_ready(&self) -> Result<(), FileError> {
        if self.ready() {
            Ok(())
        } else {
            Err(FileError::PermissionLost)
        }
    }
}

impl FileProvider for TestBackend {
    fn list_dir(&self, dir: &str) -> Result<Vec<Entry>, FileError> {
        self.check_ready()?;
        if denied_lists(&self.control.denied_lists).contains(dir) {
            return Err(FileError::Unreadable);
        }
        FileProvider::list_dir(&self.dir, dir)
    }

    fn read(&self, name: &str) -> Result<Vec<u8>, FileError> {
        self.check_ready()?;
        if let Some(error) = self.control.read_error(name) {
            return Err(error);
        }
        FileProvider::read(&self.dir, name)
    }

    fn write(&self, name: &str, bytes: &[u8]) -> Result<(), FileError> {
        self.check_ready()?;
        if let Some(error) = *self.control.write_error.lock().unwrap() {
            return Err(error);
        }
        FileProvider::write(&self.dir, name, bytes)
    }

    fn create_file(&self, name: &str, bytes: &[u8]) -> Result<(), FileError> {
        self.check_ready()?;
        if self.control.revoke_on_create.load(Ordering::SeqCst) {
            self.control.set_state(FolderState::Revoked);
            return Err(FileError::PermissionLost);
        }
        FileProvider::create_file(&self.dir, name, bytes)
    }

    fn create_dir(&self, name: &str) -> Result<(), FileError> {
        self.check_ready()?;
        FileProvider::create_dir(&self.dir, name)
    }

    fn rename(&self, from: &str, to: &str) -> Result<(), FileError> {
        self.control.rename_calls.fetch_add(1, Ordering::SeqCst);
        self.check_ready()?;
        FileProvider::rename(&self.dir, from, to)
    }

    fn delete(&self, name: &str) -> Result<(), FileError> {
        self.control.delete_calls.fetch_add(1, Ordering::SeqCst);
        self.check_ready()?;
        FileProvider::delete(&self.dir, name)
    }

    fn read_text(&self, name: &str) -> Result<String, FileError> {
        self.check_ready()?;
        if let Some(error) = self.control.read_error(name) {
            return Err(error);
        }
        FileProvider::read_text(&self.dir, name)
    }
}

impl RootBackend for TestBackend {
    fn root_state(&self) -> FolderState {
        *self.control.state.lock().unwrap()
    }

    fn local_path(&self) -> Option<&Path> {
        Some(self.dir.root())
    }
}

// ---------------------------------------------------------------------------------------------
// Element-tree queries (live elements only).
// ---------------------------------------------------------------------------------------------

pub fn color(hex_color: &str) -> rune::Color {
    rune::color::hex(hex_color).expect("valid test hex colour")
}

pub fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.05
}

pub fn by_key<'a>(elements: &'a [ElementInfo], key: &str) -> &'a ElementInfo {
    elements
        .iter()
        .find(|element| !element.exiting && element.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("no live element with key {key:?}"))
}

pub fn text_exact<'a>(elements: &'a [ElementInfo], exact: &str) -> &'a ElementInfo {
    elements
        .iter()
        .find(|element| !element.exiting && element.text.as_deref() == Some(exact))
        .unwrap_or_else(|| panic!("no live text element equal to {exact:?}"))
}

pub fn text_containing<'a>(elements: &'a [ElementInfo], needle: &str) -> &'a ElementInfo {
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

pub fn has_text(elements: &[ElementInfo], exact: &str) -> bool {
    elements
        .iter()
        .any(|element| !element.exiting && element.text.as_deref() == Some(exact))
}

pub fn has_text_containing(elements: &[ElementInfo], needle: &str) -> bool {
    elements.iter().any(|element| {
        !element.exiting
            && element
                .text
                .as_deref()
                .is_some_and(|text| text.contains(needle))
    })
}

pub fn text_count(elements: &[ElementInfo], exact: &str) -> usize {
    elements
        .iter()
        .filter(|element| !element.exiting && element.text.as_deref() == Some(exact))
        .count()
}

// ---------------------------------------------------------------------------------------------
// Scripted input.
// ---------------------------------------------------------------------------------------------

pub fn type_text(rt: &mut Runtime<State>, text: &str) {
    for ch in text.chars() {
        rt.key(KeyEvent::from(Key::Text(ch.to_string())));
        rt.frame(0.0);
    }
}

pub fn press_key(rt: &mut Runtime<State>, key: Key) {
    rt.key(KeyEvent::from(key));
    rt.frame(0.0);
}

pub fn ensure_editor_focused(rt: &mut Runtime<State>) {
    let focused = rt
        .find_by_role("textbox", strings::EDITOR_LABEL)
        .map(|element| element.focused)
        .unwrap_or(false);
    if !focused {
        rt.focus_by_role("textbox", strings::EDITOR_LABEL);
        rt.frame(0.0);
        advance(rt, 0.1);
    }
}

pub fn textbox_text(rt: &Runtime<State>) -> String {
    rt.find_by_role("textbox", strings::EDITOR_LABEL)
        .ok()
        .and_then(|element| element.text)
        .unwrap_or_default()
}

pub fn tap(rt: &mut Runtime<State>, key: &str) {
    rt.click(key);
    advance(rt, 0.2);
}

/// Clicks a control by its authored key and waits for the resulting layout. Used by legacy
/// suites; new acceptance tests click by accessible role/name instead.
pub fn tap_key(rt: &mut Runtime<State>, key: &str) {
    rt.click(key);
    advance(rt, 0.3);
}

/// Clicks the single live accessible element with `role` and accessible name `name`.
pub fn tap_role(rt: &mut Runtime<State>, role: &str, name: &str) {
    rt.click_by_role(role, name);
    advance(rt, 0.3);
}

/// Clicks the single live accessible button with accessible name `name`.
pub fn tap_button(rt: &mut Runtime<State>, name: &str) {
    rt.click_by_role("button", name);
    advance(rt, 0.3);
}

/// Clicks the `nth` (0-based, tree order) live accessible element with `role` and `name`
/// through its accessible tree path, so duplicate labels (for example repeated headings) can
/// be targeted without authored keys.
pub fn click_role_nth(rt: &mut Runtime<State>, role: &str, name: &str, nth: usize) {
    let matches = rt.find_all_by_role(role, name);
    assert!(
        nth < matches.len(),
        "wanted {nth}th live {role} named {name:?}, found {}",
        matches.len()
    );
    rt.click(&matches[nth].path);
    advance(rt, 0.3);
}

/// Focuses a labelled text field through the platform focus query.
pub fn focus_textbox(rt: &mut Runtime<State>, label: &str) {
    rt.focus_by_role("textbox", label);
    advance(rt, 0.05);
}

/// Visible text of a labelled text field.
pub fn input_text(rt: &Runtime<State>, label: &str) -> String {
    rt.find_by_role("textbox", label)
        .unwrap_or_else(|err| panic!("textbox {label}: {err}"))
        .text
        .unwrap_or_default()
}

/// Outer laid-out wrapper rect of a labelled text area (long document text may report a taller
/// inner text box rect than the scrollable field box).
pub fn textbox_wrapper_rect(rt: &Runtime<State>, label: &str) -> [f32; 4] {
    let elements = rt.elements();
    let mut index = elements
        .iter()
        .position(|element| {
            !element.exiting
                && element.role == "textbox"
                && element.accessible_name.as_deref() == Some(label)
        })
        .unwrap_or_else(|| panic!("no labelled textbox {label:?}"));
    let inner = elements[index].rect;
    while let Some(parent) = elements[index].parent {
        index = parent;
        if elements[index].role == "textbox" {
            return elements[index].rect;
        }
    }
    inner
}

/// Sends one key with explicit modifiers and renders a frame.
pub fn press_key_mods(rt: &mut Runtime<State>, key: Key, mods: Mods) {
    rt.key(KeyEvent { key, mods });
    rt.frame(0.0);
}

/// Selects all text in the focused text field with the platform primary shortcut.
pub fn select_all(rt: &mut Runtime<State>) {
    press_key_mods(rt, Key::Command('a'), Mods::CMD);
}

/// Replaces the whole content of a labelled text field through keyboard selection + typing.
pub fn replace_text_input(rt: &mut Runtime<State>, label: &str, text: &str) {
    focus_textbox(rt, label);
    select_all(rt);
    type_text(rt, text);
    advance(rt, 0.1);
}

/// Taps the modal scrim near the top-left corner and waits for the dismiss animation.
pub fn tap_scrim(rt: &mut Runtime<State>) {
    rt.pointer_down(5.0, 5.0);
    rt.pointer_up(5.0, 5.0);
    advance(rt, 0.35);
}

/// Presses Escape and waits for the resulting dismiss/focus transition.
pub fn press_escape(rt: &mut Runtime<State>) {
    press_key(rt, Key::Escape);
    advance(rt, 0.35);
}

/// Whether `rect` lies inside the viewport `(width, height)` within a small tolerance.
pub fn assert_rect_inside_viewport(rect: [f32; 4], viewport: (f32, f32), what: &str) {
    assert!(
        rect[0] >= -0.5
            && rect[1] >= -0.5
            && rect[0] + rect[2] <= viewport.0 + 0.5
            && rect[1] + rect[3] <= viewport.1 + 0.5,
        "{what}: rect {rect:?} outside viewport {viewport:?}"
    );
}

/// True when a live element with `role` and accessible name/label `name` exists.
pub fn has_role_name(rt: &Runtime<State>, role: &str, name: &str) -> bool {
    rt.find_by_role(role, name).is_ok()
}

/// Presses `key` `count` times with `mods` in the focused field (arrow navigation/selection).
pub fn press_repeat(rt: &mut Runtime<State>, key: Key, mods: Mods, count: usize) {
    for _ in 0..count {
        press_key_mods(rt, key.clone(), mods);
    }
    advance(rt, 0.05);
}

/// Drags one finger across the screen (used for real touch scrolling in headless tests).
pub fn swipe(rt: &mut Runtime<State>, from: (f32, f32), to: (f32, f32)) {
    let mut t = 10.0;
    let steps = 8;
    rt.touch(1, TouchPhase::Started, from.0, from.1, t);
    rt.frame(1.0 / 60.0);
    for step in 1..=steps {
        let f = step as f32 / steps as f32;
        let x = from.0 + (to.0 - from.0) * f;
        let y = from.1 + (to.1 - from.1) * f;
        t += 0.02;
        rt.touch(1, TouchPhase::Moved, x, y, t);
        rt.frame(1.0 / 60.0);
    }
    t += 0.02;
    rt.touch(1, TouchPhase::Ended, to.0, to.1, t);
    rt.frame(1.0 / 60.0);
    advance(rt, 0.25);
}

/// Opens a note card from the library and switches to the full-page Source editor through the
/// preview top bar's 「源码」 button.
pub fn open_edit(rt: &mut Runtime<State>, name: &str) {
    open_card(rt, name);
    tap_button(rt, strings::SOURCE);
    assert_eq!(rt.state.surface.screen(), amarkdown::app::Screen::Edit);
}

/// Launches the app at an explicit viewport size for layout geometry checks.
pub fn launch_in_viewport(root: &Path, size: (f32, f32)) -> Runtime<State> {
    let mut rt =
        app_with_state(autosave_on_state(root)).headless_runtime(size, Env::new(false, 2.0));
    pump(&mut rt);
    rt
}

pub fn open_doc(rt: &mut Runtime<State>, name: &str) {
    rt.click_by_role("button", name);
    advance(rt, 0.2);
}

pub fn open_card(rt: &mut Runtime<State>, name: &str) {
    // The library header is taller with 48dp touch targets; scroll a virtualized card into view
    // before clicking when it is just below/above the visible scrollport.
    for _ in 0..24 {
        let elements = rt.elements();
        let Some(card) = elements.iter().find(|element| {
            !element.exiting
                && element.role == "button"
                && element.accessible_name.as_deref() == Some(name)
        }) else {
            break;
        };
        let Some(scroller) = elements
            .iter()
            .find(|element| !element.exiting && element.key.as_deref() == Some("library-scroll"))
        else {
            break;
        };
        let visible_top = scroller.rect[1];
        let visible_bottom = scroller.rect[1] + scroller.rect[3];
        if card.rect[1] >= visible_top && card.rect[1] + card.rect[3] <= visible_bottom {
            break;
        }
        let delta = if card.rect[1] < visible_top {
            240.0
        } else {
            -240.0
        };
        rt.wheel(
            scroller.rect[0] + scroller.rect[2] / 2.0,
            scroller.rect[1] + scroller.rect[3] / 2.0,
            delta,
        );
        rt.frame(1.0 / 60.0);
        advance(rt, 0.08);
    }
    rt.click_by_role("button", name);
    pump(rt);
}

// ---------------------------------------------------------------------------------------------
// Headless CLI + PNG/JSON helpers.
// ---------------------------------------------------------------------------------------------

pub struct CliRun {
    pub dir: PathBuf,
    pub png: PathBuf,
    pub tree: Json,
}

impl Drop for CliRun {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

pub fn run_cli(tag: &str, args: &[&str], envs: &[(&str, &str)], script: Option<&str>) -> CliRun {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "amarkdown-cli-{tag}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp dir for headless CLI");
    let png = dir.join("snap.png");
    let tree_path = dir.join("tree.json");

    let mut command = Command::new(env!("CARGO_BIN_EXE_amarkdown"));
    command
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("AMARKDOWN_ROOT")
        .env_remove("AMARKDOWN_OPEN")
        .env_remove(amarkdown::app::THEME_PRESET_ENV);
    command
        .arg("--snap")
        .arg(&png)
        .arg("--tree")
        .arg(&tree_path);
    if let Some(script) = script {
        let script_path = dir.join("script.json");
        std::fs::write(&script_path, script).expect("write snapshot script");
        command.arg("--script").arg(&script_path);
    }
    command.args(args);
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
    let tree_text = std::fs::read_to_string(&tree_path).expect("--tree writes tree.json");
    let tree = rune_json::parse_owned(&tree_text).expect("tree.json is valid JSON");
    CliRun { dir, png, tree }
}

pub fn png_rgba(path: &Path) -> (u32, u32, Vec<u8>) {
    let bytes = std::fs::read(path).expect("PNG file readable");
    assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n", "PNG signature");
    let cache = rune::ImageCache::new(Arc::new(|| {}));
    let image = cache.load(bytes);
    let [width, height] = match image.wait() {
        Ok(size) => size,
        Err(_) => panic!("Rune's image decoder rejected PNG"),
    };
    let (decoded_w, decoded_h, rgba) = image
        .pixels()
        .to_rgba()
        .expect("decoded PNG pixels readable as RGBA");
    assert_eq!((decoded_w, decoded_h), (width, height));
    assert_eq!(rgba.len(), (width as usize) * (height as usize) * 4);
    (width, height, rgba)
}

pub fn tree_elements(tree: &Json) -> &[Json] {
    tree.get("elements")
        .and_then(Json::as_array)
        .expect("tree elements array")
}

pub fn j_str<'a>(element: &'a Json, field: &str) -> Option<&'a str> {
    element.get(field).and_then(Json::as_str)
}

pub fn j_rect(element: &Json) -> [f64; 4] {
    let rect = element
        .get("rect")
        .and_then(Json::as_array)
        .expect("tree element rect");
    let mut out = [0.0; 4];
    for (slot, value) in out.iter_mut().zip(rect) {
        *slot = match value {
            Json::Int(n) => *n as f64,
            Json::Uint(n) => *n as f64,
            Json::Float(n) => *n,
            _ => panic!("rect component is numeric"),
        };
    }
    out
}

pub fn j_by_key<'a>(elements: &'a [Json], key: &str) -> &'a Json {
    elements
        .iter()
        .find(|element| j_str(element, "key") == Some(key))
        .unwrap_or_else(|| panic!("no tree element with key {key:?}"))
}

pub fn j_by_key_prefix<'a>(elements: &'a [Json], prefix: &str) -> &'a Json {
    elements
        .iter()
        .find(|element| j_str(element, "key").is_some_and(|key| key.starts_with(prefix)))
        .unwrap_or_else(|| panic!("no tree element with key prefix {prefix:?}"))
}

pub fn j_text<'a>(elements: &'a [Json], exact: &str) -> &'a Json {
    elements
        .iter()
        .find(|element| j_str(element, "text") == Some(exact))
        .unwrap_or_else(|| panic!("no tree text element equal to {exact:?}"))
}

/// Recursively lists files under `dir` with the given extension, sorted for determinism.
pub fn files_with_ext(dir: &Path, ext: &str) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(current) = stack.pop() {
        let mut entries: Vec<PathBuf> = std::fs::read_dir(&current)
            .unwrap_or_else(|err| panic!("read dir {}: {err}", current.display()))
            .map(|entry| entry.expect("dir entry").path())
            .collect();
        entries.sort();
        for path in entries {
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().and_then(|e| e.to_str()) == Some(ext) {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}

// ---------------------------------------------------------------------------------------------
// Injectable share-sheet fake and accessibility state query helpers.
// ---------------------------------------------------------------------------------------------

/// Test double for the platform [`Sharer`] seam: records every call and returns a configured
/// outcome.
#[derive(Clone)]
pub struct FakeSharer {
    calls: Arc<Mutex<Vec<(String, String)>>>,
    outcome: Arc<Mutex<Result<(), ShareError>>>,
}

impl FakeSharer {
    pub fn returning(outcome: Result<(), ShareError>) -> Self {
        Self {
            calls: Arc::new(Mutex::new(Vec::new())),
            outcome: Arc::new(Mutex::new(outcome)),
        }
    }

    pub fn ok() -> Self {
        Self::returning(Ok(()))
    }

    pub fn calls(&self) -> Vec<(String, String)> {
        self.calls.lock().unwrap().clone()
    }
}

impl Sharer for FakeSharer {
    fn share(&self, subject: &str, markdown: &str) -> Result<(), ShareError> {
        self.calls
            .lock()
            .unwrap()
            .push((subject.to_owned(), markdown.to_owned()));
        *self.outcome.lock().unwrap()
    }
}

// ---------------------------------------------------------------------------------------------
// Injectable theme-file fake (open/save cancellation, bytes, errors, pending results).
// ---------------------------------------------------------------------------------------------

#[derive(Clone)]
enum FakeOpenStep {
    Immediate(ThemeFileOpenOutcome),
    Pending(ThemeFileOpenOutcome),
    Deferred,
}

#[derive(Clone)]
enum FakeSaveStep {
    Immediate(ThemeFileSaveOutcome),
    Pending(ThemeFileSaveOutcome),
    Deferred,
}

#[derive(Default)]
struct FakeThemeFileState {
    open_steps: VecDeque<FakeOpenStep>,
    save_steps: VecDeque<FakeSaveStep>,
    pending_open: Option<ThemeFileOpenOutcome>,
    pending_save: Option<ThemeFileSaveOutcome>,
    open_calls: usize,
    save_calls: Vec<(String, Vec<u8>)>,
}

/// Test double for the platform [`ThemeFileIo`] seam: queues open/save outcomes (including
/// Android-style pending results completed later) and records saved suggested names and bytes.
#[derive(Clone, Default)]
pub struct FakeThemeFileIo {
    state: Arc<Mutex<FakeThemeFileState>>,
}

impl FakeThemeFileIo {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn queue_open(&self, outcome: ThemeFileOpenOutcome) {
        self.state
            .lock()
            .unwrap()
            .open_steps
            .push_back(FakeOpenStep::Immediate(outcome));
    }

    pub fn queue_open_pending(&self, outcome: ThemeFileOpenOutcome) {
        self.state
            .lock()
            .unwrap()
            .open_steps
            .push_back(FakeOpenStep::Pending(outcome));
    }

    pub fn queue_open_deferred(&self) {
        self.state
            .lock()
            .unwrap()
            .open_steps
            .push_back(FakeOpenStep::Deferred);
    }

    pub fn complete_open(&self, outcome: ThemeFileOpenOutcome) {
        self.state.lock().unwrap().pending_open = Some(outcome);
    }

    pub fn queue_save(&self, outcome: ThemeFileSaveOutcome) {
        self.state
            .lock()
            .unwrap()
            .save_steps
            .push_back(FakeSaveStep::Immediate(outcome));
    }

    pub fn queue_save_pending(&self, outcome: ThemeFileSaveOutcome) {
        self.state
            .lock()
            .unwrap()
            .save_steps
            .push_back(FakeSaveStep::Pending(outcome));
    }

    pub fn queue_save_deferred(&self) {
        self.state
            .lock()
            .unwrap()
            .save_steps
            .push_back(FakeSaveStep::Deferred);
    }

    pub fn complete_save(&self, outcome: ThemeFileSaveOutcome) {
        self.state.lock().unwrap().pending_save = Some(outcome);
    }

    pub fn open_calls(&self) -> usize {
        self.state.lock().unwrap().open_calls
    }

    pub fn save_calls(&self) -> Vec<(String, Vec<u8>)> {
        self.state.lock().unwrap().save_calls.clone()
    }
}

impl ThemeFileIo for FakeThemeFileIo {
    fn open(&mut self) -> ThemeFileOpenOutcome {
        let mut state = self.state.lock().unwrap();
        state.open_calls += 1;
        match state.open_steps.pop_front() {
            Some(FakeOpenStep::Immediate(outcome)) => outcome,
            Some(FakeOpenStep::Pending(outcome)) => {
                state.pending_open = Some(outcome);
                ThemeFileOpenOutcome::Pending
            }
            Some(FakeOpenStep::Deferred) => ThemeFileOpenOutcome::Pending,
            None => ThemeFileOpenOutcome::Cancelled,
        }
    }

    fn save(&mut self, suggested_name: &str, bytes: &[u8]) -> ThemeFileSaveOutcome {
        let mut state = self.state.lock().unwrap();
        state
            .save_calls
            .push((suggested_name.to_owned(), bytes.to_vec()));
        match state.save_steps.pop_front() {
            Some(FakeSaveStep::Immediate(outcome)) => outcome,
            Some(FakeSaveStep::Pending(outcome)) => {
                state.pending_save = Some(outcome);
                ThemeFileSaveOutcome::Pending
            }
            Some(FakeSaveStep::Deferred) => ThemeFileSaveOutcome::Pending,
            None => ThemeFileSaveOutcome::Cancelled,
        }
    }

    fn take_open_result(&mut self) -> Option<ThemeFileOpenOutcome> {
        self.state.lock().unwrap().pending_open.take()
    }

    fn take_save_result(&mut self) -> Option<ThemeFileSaveOutcome> {
        self.state.lock().unwrap().pending_save.take()
    }
}

// ---------------------------------------------------------------------------------------------
// Injectable external file-manager fake (pending open, active write-back, clear/discard).
// ---------------------------------------------------------------------------------------------

#[derive(Default)]
struct FakeExternalState {
    status: FakeExternalStatus,
    name: Option<String>,
    bytes: Option<Vec<u8>>,
    pending_accept: bool,
    active: bool,
    write_failure: Option<FileError>,
    writes: Vec<Vec<u8>>,
    accepted: usize,
    cleared: usize,
    discarded: usize,
}

#[derive(Default, Clone, Copy)]
enum FakeExternalStatus {
    #[default]
    None,
    Pending,
    Picked,
    ReadError,
    TooLarge,
    Unsupported,
}

impl From<FakeExternalStatus> for ExternalOpenState {
    fn from(status: FakeExternalStatus) -> Self {
        match status {
            FakeExternalStatus::None => ExternalOpenState::None,
            FakeExternalStatus::Pending => ExternalOpenState::Pending,
            FakeExternalStatus::Picked => ExternalOpenState::Picked,
            FakeExternalStatus::ReadError => ExternalOpenState::ReadError,
            FakeExternalStatus::TooLarge => ExternalOpenState::TooLarge,
            FakeExternalStatus::Unsupported => ExternalOpenState::Unsupported,
        }
    }
}

/// Test double for the Android `ExternalFileBridge` seam: scripts one pending open result,
/// records attempted write-back bytes and active-target clears/discards, and can inject write
/// failures that later recover for retry tests.
#[derive(Clone, Default)]
pub struct FakeExternalDocuments {
    state: Arc<Mutex<FakeExternalState>>,
}

impl FakeExternalDocuments {
    pub fn new() -> Self {
        Self::default()
    }

    /// Queues a ready external Markdown document (latest pending open wins).
    pub fn deliver_open(&self, name: &str, content: &str) {
        self.deliver_open_bytes(Some(name), content.as_bytes().to_vec());
    }

    /// Queues a ready external document without a provider display name (Rust fallback name).
    pub fn deliver_open_nameless(&self, content: &str) {
        self.deliver_open_bytes(None, content.as_bytes().to_vec());
    }

    pub fn deliver_open_bytes(&self, name: Option<&str>, bytes: Vec<u8>) {
        let mut state = self.state.lock().unwrap();
        state.status = FakeExternalStatus::Picked;
        state.name = name.map(str::to_owned);
        state.bytes = Some(bytes);
        state.pending_accept = true;
    }

    /// Marks a pending background read that has not completed yet.
    pub fn queue_pending(&self) {
        let mut state = self.state.lock().unwrap();
        state.status = FakeExternalStatus::Pending;
        state.name = None;
        state.bytes = None;
        state.pending_accept = false;
    }

    /// Completes a previously queued pending read.
    pub fn complete_pending(&self, name: &str, content: &str) {
        let mut state = self.state.lock().unwrap();
        state.status = FakeExternalStatus::Picked;
        state.name = Some(name.to_owned());
        state.bytes = Some(content.as_bytes().to_vec());
        state.pending_accept = true;
    }

    pub fn fail_open(&self, error: ExternalOpenError) {
        let mut state = self.state.lock().unwrap();
        state.status = match error {
            ExternalOpenError::ReadError => FakeExternalStatus::ReadError,
            ExternalOpenError::TooLarge => FakeExternalStatus::TooLarge,
            ExternalOpenError::Unsupported => FakeExternalStatus::Unsupported,
        };
        state.name = None;
        state.bytes = None;
        state.pending_accept = false;
    }

    /// Sets or clears the active write-back failure (`None` recovers for retry).
    pub fn fail_writes(&self, error: Option<FileError>) {
        self.state.lock().unwrap().write_failure = error;
    }

    /// All write-back attempts (including failed ones), oldest first.
    pub fn writes(&self) -> Vec<Vec<u8>> {
        self.state.lock().unwrap().writes.clone()
    }

    pub fn accepted(&self) -> usize {
        self.state.lock().unwrap().accepted
    }

    pub fn cleared(&self) -> usize {
        self.state.lock().unwrap().cleared
    }

    pub fn discarded(&self) -> usize {
        self.state.lock().unwrap().discarded
    }
}

/// Error category for scripted external open failures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExternalOpenError {
    ReadError,
    TooLarge,
    Unsupported,
}

impl ExternalDocuments for FakeExternalDocuments {
    fn open_state(&self) -> ExternalOpenState {
        let mut state = self.state.lock().unwrap();
        let status = state.status;
        if matches!(
            status,
            FakeExternalStatus::ReadError
                | FakeExternalStatus::TooLarge
                | FakeExternalStatus::Unsupported
        ) {
            state.status = FakeExternalStatus::None;
            state.name = None;
            state.bytes = None;
            state.pending_accept = false;
        }
        status.into()
    }

    fn pending_name(&self) -> Option<String> {
        self.state.lock().unwrap().name.clone()
    }

    fn take_pending_bytes(&self) -> Option<Vec<u8>> {
        let mut state = self.state.lock().unwrap();
        if !matches!(state.status, FakeExternalStatus::Picked) {
            return None;
        }
        let bytes = state.bytes.take();
        state.status = FakeExternalStatus::None;
        state.name = None;
        if bytes.is_none() {
            state.pending_accept = false;
        }
        bytes
    }

    fn accept_pending(&self) -> bool {
        let mut state = self.state.lock().unwrap();
        if !state.pending_accept {
            return false;
        }
        state.pending_accept = false;
        state.active = true;
        state.accepted += 1;
        true
    }

    fn discard_pending(&self) {
        let mut state = self.state.lock().unwrap();
        state.status = FakeExternalStatus::None;
        state.name = None;
        state.bytes = None;
        state.pending_accept = false;
        state.discarded += 1;
    }

    fn write_active(&self, bytes: &[u8]) -> Result<(), FileError> {
        let mut state = self.state.lock().unwrap();
        state.writes.push(bytes.to_vec());
        if !state.active {
            return Err(FileError::Unwritable);
        }
        match state.write_failure {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }

    fn clear_active(&self) {
        let mut state = self.state.lock().unwrap();
        state.active = false;
        state.cleared += 1;
    }
}

fn find_a11y_by_role_name<'a>(node: &'a Json, role: &str, name: &str) -> Option<&'a Json> {
    if node.get("role").and_then(Json::as_str) == Some(role)
        && node.get("name").and_then(Json::as_str) == Some(name)
    {
        return Some(node);
    }
    node.get("children")
        .and_then(Json::as_array)?
        .iter()
        .find_map(|child| find_a11y_by_role_name(child, role, name))
}

/// Accessibility states of the first node with `role` and accessible `name`; `None` when absent.
pub fn a11y_states_for(rt: &Runtime<State>, role: &str, name: &str) -> Option<Vec<String>> {
    let tree = rt.accessibility_json();
    let node = find_a11y_by_role_name(&tree, role, name)?;
    Some(
        node.get("states")
            .and_then(Json::as_array)
            .map(|states| {
                states
                    .iter()
                    .filter_map(Json::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default(),
    )
}

/// Accessible name/label of an element, preferring a non-empty `accessible_name`.
pub fn accessible_name_of(element: &ElementInfo) -> Option<&str> {
    element
        .accessible_name
        .as_deref()
        .filter(|name| !name.trim().is_empty())
        .or_else(|| {
            element
                .label
                .as_deref()
                .filter(|label| !label.trim().is_empty())
        })
}

/// Audits the live element tree against the accessibility rules the ticket requires:
/// - every interactive control has an appropriate role, a non-empty accessible name and focus;
/// - every heading has a readable name and an outline level;
/// - every landmark, tab strip, tab panel, dialog, alert and status is named;
/// - every content image has alt text (diagram primitives inside a named figure are exempt).
pub fn assert_a11y_clean(rt: &Runtime<State>, scene: &str) {
    let elements = rt.elements();
    let mut issues: Vec<String> = Vec::new();
    let inside_named_figure = |idx: usize| -> bool {
        let mut current = Some(idx);
        while let Some(i) = current {
            let element = &elements[i];
            if element.role == "figure" && accessible_name_of(element).is_some() {
                return true;
            }
            current = element.parent;
        }
        false
    };
    for (idx, element) in elements.iter().enumerate() {
        if element.exiting {
            continue;
        }
        let role = element.role;
        let ident = element
            .key
            .clone()
            .or_else(|| element.text.clone())
            .unwrap_or_else(|| format!("path={}", element.path));
        let named = accessible_name_of(element).is_some();
        let interactive = matches!(
            role,
            "button"
                | "tab"
                | "link"
                | "checkbox"
                | "radio"
                | "switch"
                | "slider"
                | "spinbutton"
                | "combobox"
                | "listbox"
                | "option"
                | "menuitem"
                | "menuitemcheckbox"
                | "menuitemradio"
                | "treeitem"
        );
        if interactive && !named {
            issues.push(format!(
                "{scene}: interactive role={role} {ident} has no accessible name"
            ));
        }
        // Inert (modal background) and disabled controls are exempt only from the focusability
        // requirement; their role and accessible name are still audited above.
        if matches!(role, "button" | "tab")
            && !element.focusable
            && !element.disabled
            && !element.inert
        {
            issues.push(format!(
                "{scene}: role={role} {ident} is not keyboard focusable"
            ));
        }
        if element.focusable && !element.inert && !named {
            issues.push(format!(
                "{scene}: focusable role={role} {ident} has no accessible name"
            ));
        }
        if role == "heading" {
            if !named {
                issues.push(format!("{scene}: heading {ident} has no accessible name"));
            }
            if element.level.is_none() {
                issues.push(format!("{scene}: heading {ident} has no outline level"));
            }
        }
        if matches!(
            role,
            "navigation"
                | "main"
                | "region"
                | "dialog"
                | "tablist"
                | "tabpanel"
                | "alert"
                | "status"
        ) && !named
        {
            issues.push(format!(
                "{scene}: role={role} {ident} has no accessible name"
            ));
        }
        if role == "image" && !inside_named_figure(idx) && !named {
            issues.push(format!(
                "{scene}: image {ident} has no alt text / accessible name"
            ));
        }
    }
    assert!(
        issues.is_empty(),
        "accessibility audit failed for {scene} ({} issue(s)):\n{}",
        issues.len(),
        issues.join("\n")
    );
    let json = rt.accessibility_json();
    assert!(
        json.to_string().len() > 2,
        "{scene}: accessibility tree is not empty"
    );
}

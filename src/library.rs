//! The full-screen 「我的笔记」 library: a virtualized recursive folder-tree card list with live
//! search, menus and form dialogs, derived from the notes root through the [`FileProvider`] seam
//! plus its empty, error and banner states.

use rune::{
    Color, Cx, El, GrowthSpec, Icon, KeyEvent, ScrollPos, ScrollSpec, TextStyle, Tx, col, icon,
    row, text,
};
use rune_kit::TextInput;
use rune_kit::search::Fold;

use crate::app::State;
use crate::files::{Entry, FileError, FileProvider, valid_entry_name};
use crate::frame::{
    LIB_HEADER_GAP, LIB_HEADER_PT, LIB_HEADER_PX, LIB_PATH_ROW_HEIGHT, LIB_ROUND_BUTTON_SIZE,
    LIB_SEARCH_ROW_HEIGHT, LIB_TITLE_ROW_HEIGHT, ScreenFrame,
};
use crate::library_session::{self, LibraryDialog, MenuAction, MenuKind};
use crate::root::{FolderState, RootInfo};
use crate::settings::{AppearanceMode, FontSize, ThemeMotionIntensity};
use crate::strings;
use crate::theme::{
    self, StudyPalette, StudyTheme, ThemeCategory, ThemePreset, ThemeSyntaxPalette,
};
use crate::view as app_view;

/// 1.8px line icon: folder.
static ICON_FOLDER: Icon = Icon {
    name: "am-folder",
    view: 24.0,
    body: r#"<path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

/// 1.8px line icon: document.
static ICON_FILE: Icon = Icon {
    name: "am-file",
    view: 24.0,
    body: r#"<path d="M7 3h7l5 5v11a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/><path d="M14 3v5h5" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

/// 1.8px line icon: check mark (current file dot).
static ICON_CHECK: Icon = Icon {
    name: "am-check",
    view: 24.0,
    body: r#"<path d="M5 12.5l4.5 4.5L19 7.5" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

/// 1.8px line icon: warning triangle (error banner / state).
static ICON_WARNING: Icon = Icon {
    name: "am-warning",
    view: 24.0,
    body: r#"<path d="M12 4.5 21 19.5H3z" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/><path d="M12 10v4.2" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/><circle cx="12" cy="17" r="1" fill="currentColor"/>"#,
};

/// A note file shown in the library.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    /// Display file name (e.g. `周末露营清单.md`).
    pub name: String,
    /// `/`-separated path relative to the notes root.
    pub rel_path: String,
    pub size: u64,
    /// Seconds since the Unix epoch, when the provider reports it.
    pub modified: Option<u64>,
}

/// One folder in the recursive library tree: its loaded direct notes and subfolders.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Folder {
    /// Display name (the folder name, or `根目录` for the root node).
    pub name: String,
    /// `/`-separated directory relative to the root; empty for the root node.
    pub rel_dir: String,
    pub files: Vec<Note>,
    pub children: Vec<Folder>,
    /// True once this directory's direct entries have been listed or a load failed.
    pub loaded: bool,
    /// Set when this directory could not be listed.
    pub error: Option<FileError>,
}

impl Default for Folder {
    fn default() -> Self {
        Self {
            name: strings::ROOT_GROUP.to_owned(),
            rel_dir: String::new(),
            files: Vec::new(),
            children: Vec::new(),
            loaded: true,
            error: None,
        }
    }
}

impl Folder {
    fn child_index(&self, rel_dir: &str) -> Option<usize> {
        self.children
            .iter()
            .position(|child| is_same_or_within(rel_dir, &child.rel_dir))
    }

    /// Finds a folder by its `/`-separated root-relative path (`""` is the root node).
    pub fn find(&self, rel_dir: &str) -> Option<&Folder> {
        if rel_dir.is_empty() {
            return Some(self);
        }
        let child = &self.children[self.child_index(rel_dir)?];
        if child.rel_dir == rel_dir {
            Some(child)
        } else {
            child.find(rel_dir)
        }
    }

    /// Mutable variant of [`Folder::find`].
    pub fn find_mut(&mut self, rel_dir: &str) -> Option<&mut Folder> {
        if rel_dir.is_empty() {
            return Some(self);
        }
        let index = self.child_index(rel_dir)?;
        let child = &mut self.children[index];
        if child.rel_dir == rel_dir {
            Some(child)
        } else {
            child.find_mut(rel_dir)
        }
    }
}

/// The recursive tree of notes under the root node, plus the root listing error.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Library {
    /// Root node: its `files` are root-level notes (shown last as the virtual `根目录` group) and
    /// its `children` are the top-level folders.
    pub root: Folder,
    /// Set when the notes root itself could not be listed.
    pub error: Option<FileError>,
}

/// One tree row of the flattened, virtualized library list (search results render separately).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LibraryRow {
    Folder { rel_dir: String, depth: usize },
    Note { rel_path: String, depth: usize },
    FolderEmpty { rel_dir: String, depth: usize },
    FolderError { rel_dir: String, depth: usize },
}

fn is_markdown(name: &str) -> bool {
    std::path::Path::new(name)
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
}

fn is_hidden(name: &str) -> bool {
    name.starts_with('.')
}

pub fn join_rel(dir: &str, name: &str) -> String {
    if dir.is_empty() {
        name.to_owned()
    } else {
        format!("{dir}/{name}")
    }
}

/// Parent directory part of a `/`-separated relative path (`""` at the root).
pub fn parent_dir(rel_path: &str) -> &str {
    match rel_path.rsplit_once('/') {
        Some((dir, _)) if !dir.is_empty() => dir,
        _ => "",
    }
}

/// Whether `path` lies directly inside `dir` (respecting `/` segment boundaries); returns the
/// remainder after `dir/` (`""` at the root yields the whole non-empty path).
pub fn child_under<'a>(path: &'a str, dir: &str) -> Option<&'a str> {
    if dir.is_empty() {
        return (!path.is_empty()).then_some(path);
    }
    path.strip_prefix(dir)?.strip_prefix('/')
}

/// Whether `path` is `dir` itself or a descendant under a `/` boundary.
pub fn is_same_or_within(path: &str, dir: &str) -> bool {
    path == dir || child_under(path, dir).is_some()
}

fn note_in(dir: &str, entry: Entry) -> Note {
    let rel_path = join_rel(dir, &entry.name);
    Note {
        name: entry.name,
        rel_path,
        size: entry.size,
        modified: entry.modified,
    }
}

/// Split a directory listing into sorted visible subfolder names and markdown file entries.
fn visible_entries(entries: Vec<Entry>) -> (Vec<String>, Vec<Entry>) {
    let mut dirs = Vec::new();
    let mut files = Vec::new();
    for entry in entries {
        if is_hidden(&entry.name) {
            continue;
        }
        if entry.is_dir {
            dirs.push(entry.name);
        } else if is_markdown(&entry.name) {
            files.push(entry);
        }
    }
    dirs.sort();
    dirs.dedup();
    files.sort_by(|a, b| a.name.cmp(&b.name));
    (dirs, files)
}

fn populate_folder(folder: &mut Folder, entries: Vec<Entry>) {
    let dir = folder.rel_dir.clone();
    let (dirs, files) = visible_entries(entries);
    folder.files = files
        .into_iter()
        .map(|entry| note_in(&dir, entry))
        .collect();
    folder.children = dirs
        .into_iter()
        .map(|name| {
            let rel_dir = join_rel(&dir, &name);
            Folder {
                name,
                rel_dir,
                files: Vec::new(),
                children: Vec::new(),
                loaded: false,
                error: None,
            }
        })
        .collect();
    folder.loaded = true;
    folder.error = None;
}

/// Lists `folder.rel_dir` into `folder`, recording load errors on the folder itself.
fn load_into(folder: &mut Folder, provider: &impl FileProvider) -> Option<FileError> {
    match provider.list_dir(&folder.rel_dir) {
        Ok(entries) => {
            populate_folder(folder, entries);
            None
        }
        Err(error) => {
            folder.loaded = true;
            folder.files.clear();
            folder.children.clear();
            folder.error = Some(error);
            Some(error)
        }
    }
}

fn load_top_folder(provider: &impl FileProvider, name: String) -> Folder {
    let rel_dir = name.clone();
    let mut folder = Folder {
        name,
        rel_dir,
        files: Vec::new(),
        children: Vec::new(),
        loaded: false,
        error: None,
    };
    let _ = load_into(&mut folder, provider);
    folder
}

impl Folder {
    fn load_missing(&mut self, provider: &impl FileProvider) -> Option<FileError> {
        if !self.loaded
            && let Some(error) = load_into(self, provider)
            && error == FileError::PermissionLost
        {
            return Some(error);
        }
        let mut permission = None;
        for child in self.children.iter_mut() {
            if let Some(error) = child.load_missing(provider)
                && error == FileError::PermissionLost
            {
                permission = Some(error);
            }
        }
        permission
    }

    fn collect_notes(&self, out: &mut Vec<Note>) {
        out.extend(self.files.iter().cloned());
        for child in &self.children {
            child.collect_notes(out);
        }
    }
}

impl Library {
    /// Reads the notes root and eagerly lists each top-level folder one level deep through
    /// `provider`. Deeper folders stay unloaded until expanded or searched; root-level files
    /// live on the root node and are shown last as the `根目录` group.
    pub fn load(provider: &impl FileProvider) -> Self {
        let entries = match provider.list_dir("") {
            Ok(entries) => entries,
            Err(error) => {
                return Self {
                    root: Folder::default(),
                    error: Some(error),
                };
            }
        };
        let (dirs, root_entries) = visible_entries(entries);
        let mut children: Vec<Folder> = dirs
            .into_iter()
            .map(|dir| load_top_folder(provider, dir))
            .collect();
        children.sort_by(|a, b| a.name.cmp(&b.name));
        let root = Folder {
            files: root_entries
                .into_iter()
                .map(|entry| note_in("", entry))
                .collect(),
            children,
            ..Folder::default()
        };
        Self { root, error: None }
    }

    /// Loads a folder on demand if it has not been loaded yet. Returns the load error (if any)
    /// so a lost permission can be reconciled with the folder gate.
    pub fn ensure_loaded(
        &mut self,
        provider: &impl FileProvider,
        rel_dir: &str,
    ) -> Option<FileError> {
        let folder = self.root.find_mut(rel_dir)?;
        if folder.loaded {
            return None;
        }
        load_into(folder, provider)
    }

    /// Forces a reload of a folder after a load error.
    pub fn retry_load(&mut self, provider: &impl FileProvider, rel_dir: &str) -> Option<FileError> {
        let folder = self.root.find_mut(rel_dir)?;
        folder.loaded = false;
        folder.error = None;
        folder.files.clear();
        folder.children.clear();
        load_into(folder, provider)
    }

    /// Recursively loads every not-yet-loaded directory (used by search). Per-directory errors
    /// are recorded on that folder and skipped; a lost permission is returned for sync.
    pub fn ensure_all_loaded(&mut self, provider: &impl FileProvider) -> Option<FileError> {
        self.root.load_missing(provider)
    }

    /// Loads all folders in `expanded` (and their ancestors' paths) after a tree refresh.
    pub fn ensure_expanded_loaded(
        &mut self,
        provider: &impl FileProvider,
        expanded: &std::collections::HashSet<String>,
    ) -> Option<FileError> {
        let mut paths: Vec<String> = expanded.iter().cloned().collect();
        paths.sort_by_key(|path| path.matches('/').count());
        let mut permission = None;
        for path in paths {
            if let Some(error) = self.ensure_loaded(provider, &path)
                && error == FileError::PermissionLost
            {
                permission = Some(error);
            }
        }
        permission
    }

    /// True when the root was read successfully but holds no Markdown files or folders at all.
    pub fn is_empty(&self) -> bool {
        self.error.is_none() && self.root.children.is_empty() && self.root.files.is_empty()
    }

    /// Looks up a note by its root-relative path.
    pub fn note(&self, rel_path: &str) -> Option<&Note> {
        let (dir, name) = match rel_path.rsplit_once('/') {
            Some((dir, name)) => (dir, name),
            None => ("", rel_path),
        };
        let folder = self.root.find(dir)?;
        folder.files.iter().find(|note| note.name == name)
    }

    /// Flattens the recursive tree into virtual rows using the expanded-folder set. Root-level
    /// files appear last under the virtual `根目录` group row (`rel_dir == ""`).
    pub fn rows(&self, expanded: &std::collections::HashSet<String>) -> Vec<LibraryRow> {
        let mut rows = Vec::new();
        if self.error.is_some() {
            return rows;
        }
        for child in &self.root.children {
            flatten_folder(child, 0, expanded, &mut rows);
        }
        if !self.root.files.is_empty() {
            rows.push(LibraryRow::Folder {
                rel_dir: String::new(),
                depth: 0,
            });
            for note in &self.root.files {
                rows.push(LibraryRow::Note {
                    rel_path: note.rel_path.clone(),
                    depth: 1,
                });
            }
        }
        rows
    }

    /// All loaded notes whose filename or `/` relative path matches `query` using Unicode
    /// case folding (Chinese characters match exactly).
    pub fn search(&self, fold: Fold, query: &str) -> Vec<Note> {
        let mut notes = Vec::new();
        self.root.collect_notes(&mut notes);
        notes
            .into_iter()
            .filter(|note| matches_search(fold, note, query))
            .collect()
    }
}

fn flatten_folder(
    folder: &Folder,
    depth: usize,
    expanded: &std::collections::HashSet<String>,
    rows: &mut Vec<LibraryRow>,
) {
    rows.push(LibraryRow::Folder {
        rel_dir: folder.rel_dir.clone(),
        depth,
    });
    if !expanded.contains(&folder.rel_dir) {
        return;
    }
    if folder.error.is_some() {
        rows.push(LibraryRow::FolderError {
            rel_dir: folder.rel_dir.clone(),
            depth: depth + 1,
        });
        return;
    }
    if folder.files.is_empty() && folder.children.is_empty() {
        rows.push(LibraryRow::FolderEmpty {
            rel_dir: folder.rel_dir.clone(),
            depth: depth + 1,
        });
        return;
    }
    for child in &folder.children {
        flatten_folder(child, depth + 1, expanded, rows);
    }
    for note in &folder.files {
        rows.push(LibraryRow::Note {
            rel_path: note.rel_path.clone(),
            depth: depth + 1,
        });
    }
}

// ---------------------------------------------------------------------------------------------
// Pure name and search helpers shared by the session and the library view.
// ---------------------------------------------------------------------------------------------

/// Why a typed note/folder name is not acceptable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameError {
    Empty,
    Invalid,
}

/// Trims and validates a typed name: non-empty, not `.`/`..`, no leading `.`, and no `/`, `\\`
/// or control characters.
pub fn validate_name(raw: &str) -> Result<String, NameError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(NameError::Empty);
    }
    if trimmed.starts_with('.') || !valid_entry_name(trimmed) {
        return Err(NameError::Invalid);
    }
    Ok(trimmed.to_owned())
}

/// Appends `.md` to a note name unless it already ends case-insensitively with `.md`.
pub fn note_file_name(trimmed: &str) -> String {
    if trimmed.to_ascii_lowercase().ends_with(".md") {
        trimmed.to_owned()
    } else {
        format!("{trimmed}.md")
    }
}

/// Case/width/accent-fold aware full-string comparison used for duplicate checks and unique
/// defaults, sharing Rune kit's Unicode `Fold` with library search (so `Straße` and `STRASSE`
/// conflict in the UI). The provider's `AlreadyExists` remains authoritative for OS-specific
/// name collisions.
pub fn same_name(a: &str, b: &str) -> bool {
    if a == b {
        return true;
    }
    let fold = Fold::for_language(strings::LANG);
    let full = |text: &str, query: &str| {
        fold.find(text, query)
            .iter()
            .any(|range| range.start == 0 && range.end == text.len())
    };
    full(a, b) && full(b, a)
}

/// Whether `dir` already has a direct markdown note named `file_name` (case-insensitive),
/// optionally excluding the note being renamed.
pub fn dir_has_note(
    library: &Library,
    dir: &str,
    file_name: &str,
    exclude_rel: Option<&str>,
) -> bool {
    let Some(folder) = library.root.find(dir) else {
        return false;
    };
    folder.files.iter().any(|note| {
        same_name(&note.name, file_name)
            && exclude_rel.is_none_or(|exclude| note.rel_path != exclude)
    })
}

/// Whether `dir` already has a direct subfolder named `name` (case-insensitive), optionally
/// excluding the folder being renamed.
pub fn dir_has_child_dir(
    library: &Library,
    dir: &str,
    name: &str,
    exclude_rel: Option<&str>,
) -> bool {
    let Some(folder) = library.root.find(dir) else {
        return false;
    };
    folder.children.iter().any(|child| {
        same_name(&child.name, name) && exclude_rel.is_none_or(|exclude| child.rel_dir != exclude)
    })
}

/// Whether a note's file name or `/` relative path matches `query` under `fold`.
pub fn matches_search(fold: Fold, note: &Note, query: &str) -> bool {
    !query.is_empty() && (fold.contains(&note.name, query) || fold.contains(&note.rel_path, query))
}

/// File name part of a `/`-separated relative path.
pub fn file_name(rel_path: &str) -> &str {
    rel_path.rsplit('/').next().unwrap_or(rel_path)
}

/// Library folder/group display name for a document path: the containing subfolder, or the
/// root group label (`根目录`) for files directly in the notes root.
pub fn folder_group(rel_path: &str) -> String {
    match rel_path.rsplit_once('/') {
        Some((dir, _)) if !dir.is_empty() => dir.to_owned(),
        _ => strings::ROOT_GROUP.to_owned(),
    }
}

/// `YYYY-MM-DD` (UTC) for seconds since the Unix epoch.
pub fn format_date(seconds: u64) -> String {
    let days = (seconds / 86_400) as i64;
    let z = days + 719_468;
    let era = z / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let mut year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    if month <= 2 {
        year += 1;
    }
    format!("{year:04}-{month:02}-{day:02}")
}

// ---------------------------------------------------------------------------------------------
// View
// ---------------------------------------------------------------------------------------------

/// 1.8px line icon: plus (the library's primary 「新建」 button).
static ICON_PLUS: Icon = Icon {
    name: "am-plus",
    view: 24.0,
    body: r#"<path d="M12 5v14M5 12h14" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>"#,
};

/// Path pill shared by the library and folder-gate headers; also an accessible button that
/// opens the directory manager.
fn library_path_pill(theme: &StudyTheme) -> El {
    let p = theme.palette;
    row()
        .key("library-path-pill")
        .role("button")
        .label(strings::LIB_PATH)
        .help(strings::DIRECTORY_HELP)
        .focusable(true)
        .press_on_return()
        .h(LIB_ROUND_BUTTON_SIZE)
        .items_center()
        .radius(999.0)
        .fill(p.accent_surface)
        .px(12.0)
        .child(
            text(strings::LIB_PATH)
                .font(TextStyle::new(11.5, 600.0).lh(16.0))
                .color(p.accent),
        )
        .on_press(|s: &mut State| s.open_directory_manager())
}

/// The library's primary round accent button (header 「新建」).
fn primary_round_button(
    theme: &StudyTheme,
    key: &'static str,
    label: &'static str,
    glyph: &'static Icon,
) -> El {
    let p = theme.palette;
    row()
        .key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .press_on_return()
        .size(LIB_ROUND_BUTTON_SIZE, LIB_ROUND_BUTTON_SIZE)
        .center()
        .radius(999.0)
        .fill(p.accent)
        .child(icon(glyph, 18.0).color(p.on_accent))
}

pub(crate) fn library_search_field(s: &State, theme: &StudyTheme) -> El {
    let p = theme.palette;
    let query_nonempty = !s.library.search_query_text().is_empty();
    let mut builder = TextInput::new(s.library.search_edit())
        .label(strings::SEARCH_NOTES)
        .placeholder(strings::SEARCH_NOTES)
        .input_mode(rune::InputMode::Search)
        .plain()
        .width(None)
        .leading_icon(&app_view::ICON_SEARCH)
        .leading_icon_size(14.0)
        .on_edit(|s: &mut State| s.library.search_mut())
        .on_change(|s: &mut State, _tx: &mut Tx| s.on_library_search_change());
    if query_nonempty {
        let clear = row()
            .key("library-search-clear")
            .role("button")
            .label(strings::CLEAR_SEARCH)
            .focusable(true)
            .press_on_return()
            .size(LIB_ROUND_BUTTON_SIZE, LIB_ROUND_BUTTON_SIZE)
            .center()
            .radius(999.0)
            .fill(p.accent_surface)
            .child(icon(&app_view::ICON_CLOSE, 14.0).color(p.accent))
            .on_press(|s: &mut State, tx: &mut Tx| s.clear_library_search(tx));
        builder = builder.trailing(clear);
    }
    let input = builder
        .build(&theme.kit)
        .key("library-search")
        .h(40.0)
        .grow(1.0)
        .min_w(0.0);
    row()
        .key("library-search-field")
        .w_full()
        .h(LIB_SEARCH_ROW_HEIGHT)
        .items_center()
        .radius(14.0)
        .fill(p.paper)
        .border(1.0, p.border)
        .child(input)
}

/// Header shared by the library and folder-gate surfaces: big title plus a path-pill row. The
/// authorized library variant adds the primary 「新建」 button and search bar. Normal autosave
/// status belongs to document surfaces, not the library homepage; only a failed dirty draft shows
/// the failure status + retry affordance on the library so recovery is never hidden.
fn library_header(s: &State, theme: &StudyTheme, show_new: bool) -> El {
    let p = theme.palette;
    let mut title_row = row()
        .w_full()
        .h(LIB_TITLE_ROW_HEIGHT)
        .items_center()
        .justify_between()
        .child(
            text(strings::LIB_TITLE)
                .key("library-title")
                .role("heading")
                .level(1)
                .font(TextStyle::new(26.0, 800.0).lh(32.0))
                .color(p.ink),
        );
    if show_new {
        title_row = title_row.child(
            primary_round_button(theme, "library-new", strings::NEW, &ICON_PLUS)
                .on_press(|s: &mut State| s.open_library_new_menu()),
        );
    }
    let mut path_row = row()
        .key("library-path-row")
        .w_full()
        .h(LIB_PATH_ROW_HEIGHT)
        .items_center()
        .gap(10.0)
        .child(library_path_pill(theme));
    if show_new && s.session.status() == crate::session::SaveStatus::Failed && s.session.is_dirty()
    {
        path_row = path_row
            .justify_between()
            .child(app_view::save_status(s, theme));
    }
    let mut header = col()
        .key("library-header")
        .role("navigation")
        .label(strings::LIB_NAV)
        .w_full()
        .px(LIB_HEADER_PX)
        .pt(LIB_HEADER_PT)
        .pb(LIB_HEADER_GAP)
        .gap(LIB_HEADER_GAP)
        .child(title_row)
        .child(path_row);
    if show_new {
        // Reserve the slot under the path row; the persistent search field layer paints here so
        // its TextInput stays mounted across screen changes.
        header = header.child(
            row()
                .key("library-search-spacer")
                .w_full()
                .h(LIB_SEARCH_ROW_HEIGHT),
        );
    }
    header
}

/// Header shared by the library and folder-gate surfaces: big title plus a path-pill row. The
/// extras (error banner, action button) appended below.
#[allow(clippy::too_many_arguments)]
fn state_panel(
    theme: &StudyTheme,
    key: &'static str,
    role: &'static str,
    label: &'static str,
    glyph: &'static Icon,
    title: &'static str,
    title_is_heading: bool,
    body: &'static str,
    pt: f32,
    extras: Vec<El>,
) -> El {
    let p = theme.palette;
    let title_el = if title_is_heading {
        text(title)
            .role("heading")
            .level(2)
            .font(TextStyle::new(17.0, 700.0).lh(24.0))
            .color(p.ink)
    } else {
        text(title)
            .font(TextStyle::new(17.0, 700.0).lh(24.0))
            .color(p.ink)
    };
    let mut panel = col()
        .key(key)
        .role(role)
        .label(label)
        .w_full()
        .items_center()
        .px(16.0)
        .pt(pt)
        .gap(12.0)
        .child(
            row()
                .size(52.0, 52.0)
                .center()
                .radius(16.0)
                .fill(p.accent_surface)
                .child(icon(glyph, 24.0).color(p.accent)),
        )
        .child(title_el)
        .child(
            text(body)
                .font(TextStyle::new(13.5, 400.0).lh(21.0))
                .color(p.muted)
                .wrap()
                .align(rune::Align::Center),
        );
    for extra in extras {
        panel = panel.child(extra);
    }
    panel
}

/// The folder gate shown when the notes folder is not authorized: 书房 header plus the first-run
/// onboarding or revoked-folder prompt. The action button asks the platform to open its folder
/// picker.
pub(crate) fn folder_gate(s: &State, cx: &mut Cx<State>, theme: &StudyTheme) -> El {
    let p = theme.palette;
    let frame = ScreenFrame::read(cx);
    let [top, right, _, left] = frame.safe_area;
    let bottom_inset = frame.bottom_inset;
    let revoked = s.library.folder_state() == FolderState::Revoked;
    let (key, role, glyph, title, body, action) = if revoked {
        (
            "folder-revoked",
            "alert",
            &ICON_WARNING,
            strings::REVOKED_TITLE,
            strings::REVOKED_BODY,
            strings::RESELECT_FOLDER,
        )
    } else {
        (
            "folder-onboarding",
            "status",
            &ICON_FOLDER,
            strings::ONBOARD_TITLE,
            strings::ONBOARD_BODY,
            strings::PICK_FOLDER,
        )
    };

    let header = library_header(s, theme, false);

    let action_button = row()
        .key("pick-folder")
        .role("button")
        .label(action)
        .focusable(true)
        .press_on_return()
        .radius(999.0)
        .fill(p.accent)
        .px(18.0)
        .py(9.0)
        .child(
            text(action)
                .font(TextStyle::new(13.0, 700.0).lh(18.0))
                .color(p.on_accent),
        )
        .on_press(|s: &mut State| {
            s.pick_folder();
        });

    let mut extras = Vec::new();
    if let Some(error) = s.library.folder_error() {
        let message = strings::folder_pick_error(error);
        extras.push(
            row()
                .key("folder-gate-error")
                .role("alert")
                .label(message)
                .w_full()
                .px(12.0)
                .py(9.0)
                .radius(12.0)
                .fill(p.accent_surface)
                .border(1.0, p.accent)
                .child(
                    text(message)
                        .font(TextStyle::new(12.0, 600.0).lh(17.0))
                        .color(p.ink)
                        .wrap(),
                ),
        );
    }
    extras.push(action_button);
    let panel = state_panel(
        theme, key, role, title, glyph, title, true, body, 52.0, extras,
    );

    let scroller = col()
        .key("folder-gate-scroll")
        .role("main")
        .label(strings::GATE_MAIN)
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec::default())
        .child(panel);

    let body = col()
        .key("app")
        .lang(strings::LANG)
        .w_full()
        .h_full()
        .fill(p.canvas)
        .pt(top)
        .pr(right)
        .pb(bottom_inset)
        .pl(left)
        .child(header)
        .child(scroller);

    crate::sheet::app_root(s, theme, cx, body, |layer, cx| {
        settings_dialog(s, theme, cx, layer);
        directory_manager_dialog(s, theme, cx, layer);
        theme_overlays(s, theme, cx, layer);
    })
}

pub fn view(s: &State, cx: &mut Cx<State>, theme: &StudyTheme) -> El {
    let p = theme.palette;
    let frame = ScreenFrame::read(cx);
    let [top, right, _, left] = frame.safe_area;
    let bottom_inset = frame.bottom_inset;

    let header = library_header(s, theme, true);

    let mut scroller = col()
        .key("library-scroll")
        .role("main")
        .label(strings::LIB_MAIN)
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec::default())
        .px(16.0)
        .pt(4.0)
        .pb(30.0)
        .on_scroll_offset_state(|s: &mut State, pos: ScrollPos, tx: &mut Tx| {
            s.library.set_scroll(pos.offset[1]);
            tx.live_only();
        });

    if let Some(error) = s.library.listing().error {
        scroller = scroller.child(error_state(theme, error));
    } else if s.library.search_active() {
        let count = s.library.search_results().len();
        if count == 0 {
            scroller = scroller.child(search_status(
                theme,
                "library-search-empty",
                strings::NO_SEARCH_MATCHES.to_owned(),
            ));
        } else {
            scroller = scroller.child(search_status(
                theme,
                "library-search-status",
                strings::search_match_count(count),
            ));
            let row_theme = theme.clone();
            scroller = scroller.child(
                col()
                    .key("library-search-results")
                    .w_full()
                    .growth(GrowthSpec::default())
                    .virtual_overscan(0.75, 0.5)
                    .virtual_rows(
                        count,
                        62.0,
                        |s: &State, i| {
                            format!("search-row-{}", s.library.search_results()[i].rel_path).into()
                        },
                        move |s: &State, i| search_row_view(s, i, &row_theme),
                    ),
            );
        }
    } else if s.library.listing().is_empty() {
        scroller = scroller.child(empty_state(theme));
    } else {
        let row_theme = theme.clone();
        scroller = scroller.child(
            col()
                .key("library-list")
                .w_full()
                .growth(GrowthSpec::default())
                .virtual_overscan(0.75, 0.5)
                .virtual_rows(
                    s.library.rows().len(),
                    62.0,
                    |s: &State, i| s.library.rows()[i].row_key().into(),
                    move |s: &State, i| row_view(s, i, &row_theme),
                ),
        );
    }

    let mut body = col()
        .key("app")
        .lang(strings::LANG)
        .w_full()
        .h_full()
        .fill(p.canvas)
        .pt(top)
        .pr(right)
        .pb(bottom_inset)
        .pl(left)
        .child(header);
    // The open-error banner sits above the scroll viewport so it stays visible at any depth.
    if s.library.open_error().is_some() {
        body = body.child(error_banner(s, theme));
    }
    let body = body.child(scroller);

    crate::sheet::app_root(s, theme, cx, body, |layer, cx| {
        library_dialog(s, theme, cx, layer);
        settings_dialog(s, theme, cx, layer);
        directory_manager_dialog(s, theme, cx, layer);
        theme_overlays(s, theme, cx, layer);
    })
}

fn search_status(theme: &StudyTheme, key: &'static str, message: String) -> El {
    let p = theme.palette;
    row()
        .key(key)
        .role("status")
        .label(message.clone())
        .w_full()
        .px(4.0)
        .pt(8.0)
        .pb(8.0)
        .child(
            text(message)
                .font(TextStyle::new(12.5, 600.0).lh(18.0))
                .color(p.muted),
        )
}

impl LibraryRow {
    fn row_key(&self) -> String {
        match self {
            LibraryRow::Folder { rel_dir, .. } if rel_dir.is_empty() => "root-group-row".to_owned(),
            LibraryRow::Folder { rel_dir, .. } => format!("folder-row-{rel_dir}"),
            LibraryRow::Note { rel_path, .. } => format!("note-row-{rel_path}"),
            LibraryRow::FolderEmpty { rel_dir, .. } => format!("folder-empty-row-{rel_dir}"),
            LibraryRow::FolderError { rel_dir, .. } => format!("folder-error-row-{rel_dir}"),
        }
    }
}

fn folder_header_key(rel_dir: &str) -> String {
    if rel_dir.is_empty() {
        "root-group-header".to_owned()
    } else {
        format!("folder-header-{rel_dir}")
    }
}

fn row_view(s: &State, index: usize, theme: &StudyTheme) -> El {
    let row = s.library.rows()[index].clone();
    match row {
        LibraryRow::Folder { rel_dir, depth } => {
            if rel_dir.is_empty() {
                root_group_row(s, theme)
            } else {
                folder_row(s, &rel_dir, depth, theme)
            }
        }
        LibraryRow::Note { rel_path, depth } => match s.library.listing().note(&rel_path) {
            Some(note) => file_row(s, note, depth, false, theme),
            None => col().w_full(),
        },
        LibraryRow::FolderEmpty { rel_dir, depth } => folder_empty_row(&rel_dir, depth, theme),
        LibraryRow::FolderError { rel_dir, depth } => folder_error_row(s, &rel_dir, depth, theme),
    }
}

fn search_row_view(s: &State, index: usize, theme: &StudyTheme) -> El {
    match s.library.search_results().get(index) {
        Some(note) => file_row(s, note, 0, true, theme),
        None => col().w_full(),
    }
}

fn toggle_button(theme: &StudyTheme, rel_dir: &str, name: &str, expanded: bool) -> El {
    let p = theme.palette;
    let (label, glyph) = if expanded {
        (
            strings::collapse_folder_in(rel_dir, name),
            &app_view::ICON_CHEVRON_DOWN,
        )
    } else {
        (
            strings::expand_folder_in(rel_dir, name),
            &app_view::ICON_CHEVRON_RIGHT,
        )
    };
    let rel = rel_dir.to_owned();
    row()
        .key(format!("folder-toggle-{rel_dir}"))
        .role("button")
        .label(label)
        .focusable(true)
        .press_on_return()
        .size(LIB_ROUND_BUTTON_SIZE, LIB_ROUND_BUTTON_SIZE)
        .center()
        .radius(999.0)
        .fill(p.paper)
        .border(1.0, p.border)
        .child(icon(glyph, 14.0).color(p.ink))
        .on_press(move |s: &mut State| s.toggle_library_folder(&rel))
}

fn row_action_button(
    theme: &StudyTheme,
    key: String,
    label: String,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    let p = theme.palette;
    row()
        .key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .press_on_return()
        .size(LIB_ROUND_BUTTON_SIZE, LIB_ROUND_BUTTON_SIZE)
        .center()
        .radius(999.0)
        .fill(p.paper)
        .border(1.0, p.border)
        .child(icon(&app_view::ICON_MORE, 15.0).color(p.ink))
        .on_press(move |s: &mut State| on_press(s))
}

fn folder_row(s: &State, rel_dir: &str, depth: usize, theme: &StudyTheme) -> El {
    let p = theme.palette;
    let Some(folder) = s.library.listing().root.find(rel_dir) else {
        return col().w_full();
    };
    let name = folder.name.clone();
    let expanded = s.library.is_expanded(rel_dir);
    let count = if folder.loaded && folder.error.is_none() {
        Some(strings::folder_count(folder.files.len()))
    } else {
        None
    };
    let heading_label = strings::folder_heading_label(&name, rel_dir);
    let mut heading = row()
        .key(folder_header_key(rel_dir))
        .role("heading")
        .level(2)
        .label(heading_label.clone())
        .grow(1.0)
        .min_w(0.0)
        .items_center()
        .gap(8.0)
        .child(icon(&ICON_FOLDER, 17.0).color(p.accent))
        .child(
            text(name.clone())
                .font(TextStyle::new(13.0, 700.0).lh(18.0))
                .color(p.ink)
                .truncate(),
        );
    if let Some(count) = count {
        heading = heading.child(
            text(count)
                .font(TextStyle::new(11.5, 500.0).lh(16.0))
                .color(p.muted)
                .nowrap(),
        );
    }
    let rel_for_action = rel_dir.to_owned();
    let action = row_action_button(
        theme,
        library_session::folder_action_key(rel_dir),
        strings::folder_action_label(&name, rel_dir),
        move |s: &mut State| s.open_library_folder_menu(&rel_for_action),
    );
    let outer = row()
        .w_full()
        .items_center()
        .gap(8.0)
        .child(toggle_button(theme, rel_dir, &name, expanded))
        .child(heading)
        .child(action);
    col()
        .w_full()
        .pl(16.0 * depth as f32)
        .pt(4.0)
        .pb(4.0)
        .child(outer)
}

fn root_group_row(s: &State, theme: &StudyTheme) -> El {
    let p = theme.palette;
    let folder = &s.library.listing().root;
    let name = strings::ROOT_GROUP.to_owned();
    let heading = row()
        .key(folder_header_key(""))
        .role("heading")
        .level(2)
        .label(name.clone())
        .grow(1.0)
        .min_w(0.0)
        .items_center()
        .gap(8.0)
        .child(icon(&ICON_FOLDER, 17.0).color(p.accent))
        .child(
            text(name.clone())
                .font(TextStyle::new(13.0, 700.0).lh(18.0))
                .color(p.ink)
                .truncate(),
        )
        .child(
            text(strings::folder_count(folder.files.len()))
                .font(TextStyle::new(11.5, 500.0).lh(16.0))
                .color(p.muted)
                .nowrap(),
        );
    let action = row_action_button(
        theme,
        library_session::folder_action_key(""),
        strings::action_label(&name),
        |s: &mut State| s.open_library_folder_menu(""),
    );
    let outer = row()
        .w_full()
        .h(LIB_ROUND_BUTTON_SIZE)
        .items_center()
        .gap(8.0)
        .child(row().w(28.0))
        .child(heading)
        .child(action);
    col().w_full().pt(4.0).pb(4.0).child(outer)
}

fn file_row(s: &State, note: &Note, depth: usize, is_search: bool, theme: &StudyTheme) -> El {
    let p = theme.palette;
    let current = s
        .session
        .doc()
        .is_some_and(|doc| doc.rel_path == note.rel_path);
    let date = note.modified.map(format_date);
    let meta = if is_search {
        let folder = folder_group(&note.rel_path);
        let status = current.then(|| s.session.status().label());
        strings::search_file_meta(&folder, note.size, date.as_deref(), status)
    } else if current {
        strings::current_file_meta(note.size, date.as_deref(), s.session.status().label())
    } else {
        strings::file_meta(note.size, date.as_deref())
    };
    let rel_path = note.rel_path.clone();
    let open_path = note.rel_path.clone();

    let mut card = row()
        .key(format!("file-card-{}", note.rel_path))
        .role("button")
        .label(note.name.clone())
        .checked(current)
        .focusable(true)
        .press_on_return()
        .grow(1.0)
        .min_w(0.0)
        .items_center()
        .gap(12.0)
        .px(12.0)
        .py(10.0)
        .fill(p.paper)
        .radius(14.0)
        .border(1.0, if current { p.accent } else { p.border })
        .child(
            row()
                .size(34.0, 34.0)
                .center()
                .radius(10.0)
                .fill(p.accent_surface)
                .child(icon(&ICON_FILE, 17.0).color(p.accent)),
        )
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(2.0)
                .child(
                    text(note.name.clone())
                        .font(TextStyle::new(14.0, 600.0).lh(18.0))
                        .color(p.ink)
                        .truncate(),
                )
                .child(
                    text(meta)
                        .font(TextStyle::new(11.5, 400.0).lh(15.0))
                        .color(p.muted)
                        .truncate(),
                ),
        );

    if current {
        card = card.child(
            row()
                .key(format!("file-check-{}", note.rel_path))
                .role("image")
                .label(strings::CURRENT_FILE)
                .size(22.0, 22.0)
                .center()
                .radius(999.0)
                .fill(p.accent)
                .child(icon(&ICON_CHECK, 13.0).color(p.on_accent)),
        );
    }

    let label_name = note.name.clone();
    let action = row_action_button(
        theme,
        library_session::note_action_key(&rel_path),
        strings::action_label(&label_name),
        move |s: &mut State| s.open_library_note_menu(&rel_path),
    );

    col()
        .w_full()
        .pl(if is_search { 0.0 } else { 16.0 * depth as f32 })
        .pb(8.0)
        .child(
            row()
                .w_full()
                .items_center()
                .gap(8.0)
                .child(card.on_press(move |s: &mut State| {
                    s.open_note(&open_path);
                }))
                .child(action),
        )
}

fn folder_empty_row(rel_dir: &str, depth: usize, theme: &StudyTheme) -> El {
    let p = theme.palette;
    row().w_full().pl(16.0 * depth as f32).pb(8.0).child(
        row()
            .key(format!("folder-empty-{rel_dir}"))
            .role("status")
            .label(strings::FOLDER_EMPTY)
            .w_full()
            .px(14.0)
            .py(12.0)
            .fill(p.paper)
            .radius(14.0)
            .border(1.0, p.border)
            .child(
                text(strings::FOLDER_EMPTY)
                    .font(TextStyle::new(12.5, 400.0).lh(18.0))
                    .color(p.muted)
                    .wrap(),
            ),
    )
}

fn folder_error_row(s: &State, rel_dir: &str, depth: usize, theme: &StudyTheme) -> El {
    let p = theme.palette;
    let error = s
        .library
        .listing()
        .root
        .find(rel_dir)
        .and_then(|folder| folder.error)
        .unwrap_or(FileError::Unreadable);
    let message = strings::folder_error(error);
    let rel = rel_dir.to_owned();
    row().w_full().pl(16.0 * depth as f32).pb(8.0).child(
        row()
            .key(format!("folder-error-{rel_dir}"))
            .role("alert")
            .label(message.clone())
            .w_full()
            .items_center()
            .gap(8.0)
            .px(12.0)
            .py(8.0)
            .fill(p.paper)
            .radius(14.0)
            .border(1.0, p.accent)
            .child(icon(&ICON_WARNING, 16.0).color(p.accent))
            .child(
                text(message)
                    .grow(1.0)
                    .min_w(0.0)
                    .font(TextStyle::new(12.0, 400.0).lh(17.0))
                    .color(p.ink)
                    .wrap(),
            )
            .child(
                row()
                    .key(format!("folder-retry-{rel_dir}"))
                    .role("button")
                    .label(strings::RETRY)
                    .focusable(true)
                    .press_on_return()
                    .radius(999.0)
                    .fill(p.accent_surface)
                    .px(11.0)
                    .py(6.0)
                    .child(
                        text(strings::RETRY)
                            .font(TextStyle::new(11.5, 600.0).lh(16.0))
                            .color(p.accent),
                    )
                    .on_press(move |s: &mut State| s.retry_library_folder(&rel)),
            ),
    )
}

fn empty_state(theme: &StudyTheme) -> El {
    let p = theme.palette;
    let new_note = row()
        .key("library-empty-new")
        .role("button")
        .label(strings::TITLE_NEW_NOTE)
        .focusable(true)
        .press_on_return()
        .h(LIB_ROUND_BUTTON_SIZE)
        .items_center()
        .radius(999.0)
        .fill(p.accent)
        .px(18.0)
        .child(
            text(strings::TITLE_NEW_NOTE)
                .font(TextStyle::new(13.0, 700.0).lh(18.0))
                .color(p.on_accent),
        )
        .on_press(|s: &mut State| s.open_library_new_note());
    state_panel(
        theme,
        "library-empty",
        "status",
        strings::LIB_EMPTY_TITLE,
        &ICON_FOLDER,
        strings::LIB_EMPTY_TITLE,
        false,
        strings::LIB_EMPTY_BODY,
        56.0,
        vec![new_note],
    )
}

fn error_state(theme: &StudyTheme, error: FileError) -> El {
    let p = theme.palette;
    let message = strings::library_error(error);
    let retry = row()
        .key("library-retry")
        .role("button")
        .label(strings::RETRY)
        .focusable(true)
        .press_on_return()
        .radius(999.0)
        .fill(p.accent)
        .px(18.0)
        .py(9.0)
        .child(
            text(strings::RETRY)
                .font(TextStyle::new(13.0, 700.0).lh(18.0))
                .color(p.on_accent),
        )
        .on_press(|s: &mut State| {
            s.reload_library();
        });
    state_panel(
        theme,
        "library-error-state",
        "alert",
        strings::LIB_ERROR_TITLE,
        &ICON_WARNING,
        strings::LIB_ERROR_TITLE,
        false,
        message,
        48.0,
        vec![retry],
    )
}

fn error_banner(s: &State, theme: &StudyTheme) -> El {
    let p = theme.palette;
    let Some(open_error) = s.library.open_error() else {
        return col().key("library-error-slot");
    };
    let message = strings::open_error(&open_error.name, open_error.error);
    row()
        .key("library-error-slot")
        .w_full()
        .px(16.0)
        .pb(10.0)
        .child(
            row()
                .key("library-error")
                .role("alert")
                .label(message.clone())
                .w_full()
                .items_center()
                .gap(10.0)
                .px(12.0)
                .py(10.0)
                .fill(p.paper)
                .radius(14.0)
                .border(1.0, p.accent)
                .child(icon(&ICON_WARNING, 18.0).color(p.accent))
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(2.0)
                        .child(
                            text(strings::OPEN_ERROR_TITLE)
                                .font(TextStyle::new(13.0, 700.0).lh(18.0))
                                .color(p.ink),
                        )
                        .child(
                            text(message)
                                .font(TextStyle::new(12.0, 400.0).lh(17.0))
                                .color(p.muted)
                                .wrap(),
                        ),
                )
                .child(
                    row()
                        .key("library-error-dismiss")
                        .role("button")
                        .label(strings::DISMISS)
                        .focusable(true)
                        .press_on_return()
                        .radius(999.0)
                        .fill(p.accent_surface)
                        .px(10.0)
                        .py(5.0)
                        .child(
                            text(strings::DISMISS)
                                .font(TextStyle::new(11.5, 600.0).lh(16.0))
                                .color(p.accent),
                        )
                        .on_press(|s: &mut State| s.library.dismiss_open_error()),
                ),
        )
}

// ---------------------------------------------------------------------------------------------
// Menus and form dialogs
// ---------------------------------------------------------------------------------------------

fn menu_options(kind: &MenuKind) -> Vec<(String, MenuAction)> {
    match kind {
        MenuKind::NewHeader => vec![
            (
                strings::MENU_NEW_NOTE.to_owned(),
                MenuAction::NewNoteIn(String::new()),
            ),
            (
                strings::MENU_NEW_FOLDER.to_owned(),
                MenuAction::NewFolderIn(String::new()),
            ),
        ],
        MenuKind::RowRoot => vec![
            (
                strings::MENU_NEW_NOTE_HERE.to_owned(),
                MenuAction::NewNoteIn(String::new()),
            ),
            (
                strings::MENU_NEW_FOLDER_HERE.to_owned(),
                MenuAction::NewFolderIn(String::new()),
            ),
        ],
        MenuKind::RowFolder(dir) => vec![
            (
                strings::MENU_NEW_NOTE_HERE.to_owned(),
                MenuAction::NewNoteIn(dir.clone()),
            ),
            (
                strings::MENU_NEW_FOLDER_HERE.to_owned(),
                MenuAction::NewFolderIn(dir.clone()),
            ),
            (
                strings::MENU_RENAME.to_owned(),
                MenuAction::RenameFolder(dir.clone()),
            ),
            (
                strings::MENU_DELETE.to_owned(),
                MenuAction::DeleteFolder(dir.clone()),
            ),
        ],
        MenuKind::RowNote(rel_path) => vec![
            (
                strings::MENU_RENAME.to_owned(),
                MenuAction::RenameNote(rel_path.clone()),
            ),
            (
                strings::MENU_DELETE.to_owned(),
                MenuAction::DeleteNote(rel_path.clone()),
            ),
        ],
    }
}

fn dialog_button(
    theme: &StudyTheme,
    key: &'static str,
    label: String,
    primary: bool,
    on_press: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    let p = theme.palette;
    let (fill, ink) = if primary {
        (p.accent, p.on_accent)
    } else {
        (p.paper, p.ink)
    };
    let mut button = row()
        .key(key)
        .role("button")
        .label(label.clone())
        .focusable(true)
        .press_on_return()
        .h(40.0)
        .px(18.0)
        .center()
        .radius(999.0)
        .fill(fill)
        .child(
            text(label)
                .font(TextStyle::new(13.0, 700.0).lh(18.0))
                .color(ink),
        )
        .on_press(move |s: &mut State, tx: &mut Tx| on_press(s, tx));
    if !primary {
        button = button.border(1.0, p.border);
    }
    button
}

fn menu_option_button(
    theme: &StudyTheme,
    index: usize,
    label: String,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    let p = theme.palette;
    row()
        .key(format!("library-menu-option-{index}"))
        .role("button")
        .label(label.clone())
        .focusable(true)
        .press_on_return()
        .w_full()
        .items_center()
        .px(14.0)
        .py(11.0)
        .radius(12.0)
        .fill(p.paper)
        .border(1.0, p.border)
        .child(
            text(label)
                .font(TextStyle::new(13.5, 600.0).lh(19.0))
                .color(p.ink),
        )
        .on_press(move |s: &mut State| on_press(s))
}

fn dialog_error_banner(theme: &StudyTheme, error: &str) -> El {
    let p = theme.palette;
    row()
        .key("library-dialog-error")
        .role("alert")
        .label(error.to_owned())
        .w_full()
        .px(12.0)
        .py(9.0)
        .radius(12.0)
        .fill(p.accent_surface)
        .border(1.0, p.accent)
        .child(
            text(error.to_owned())
                .font(TextStyle::new(12.5, 600.0).lh(17.0))
                .color(p.ink)
                .wrap(),
        )
}

fn dialog_buttons(theme: &StudyTheme, confirm_label: &str) -> El {
    row()
        .key("library-dialog-buttons")
        .w_full()
        .items_center()
        .justify_end()
        .gap(8.0)
        .child(dialog_button(
            theme,
            "library-dialog-cancel",
            strings::CANCEL.to_owned(),
            false,
            |s, _tx| {
                s.cancel_library_dialog();
            },
        ))
        .child(dialog_button(
            theme,
            "library-dialog-confirm",
            confirm_label.to_owned(),
            true,
            |s, tx| s.confirm_library_dialog(tx),
        ))
}

fn settings_section_heading(theme: &StudyTheme, title: &'static str) -> El {
    let p = theme.palette;
    text(title)
        .role("heading")
        .level(3)
        .font(TextStyle::new(12.5, 700.0).lh(18.0))
        .color(p.muted)
}

fn settings_radio_row(
    theme: &StudyTheme,
    key: &'static str,
    label: &'static str,
    selected: bool,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    let p = theme.palette;
    let mut indicator = row()
        .size(18.0, 18.0)
        .center()
        .radius(999.0)
        .border(1.5, if selected { p.accent } else { p.border });
    if selected {
        indicator = indicator.child(row().size(8.0, 8.0).radius(999.0).fill(p.accent));
    }
    row()
        .key(key)
        .role("radio")
        .label(label)
        .checked(selected)
        .focusable(true)
        .press_on_return()
        .w_full()
        .items_center()
        .gap(10.0)
        .px(12.0)
        .py(9.0)
        .radius(12.0)
        .fill(if selected { p.accent_surface } else { p.paper })
        .border(1.0, if selected { p.accent } else { p.border })
        .child(indicator)
        .child(
            text(label)
                .font(TextStyle::new(13.0, if selected { 600.0 } else { 500.0 }).lh(18.0))
                .color(if selected { p.accent } else { p.ink }),
        )
        .on_press(move |s: &mut State| on_press(s))
}

fn settings_row_group(rows: impl IntoIterator<Item = El>) -> El {
    let mut group = col().w_full().gap(6.0);
    for row in rows {
        group = group.child(row);
    }
    group
}

fn settings_switch_track(theme: &StudyTheme, on: bool) -> El {
    let p = theme.palette;
    let mut track = row()
        .size(44.0, 26.0)
        .radius(999.0)
        .fill(if on { p.accent } else { p.border })
        .items_center()
        .px(3.0);
    if on {
        track = track.justify_end();
    }
    track.child(
        row()
            .size(20.0, 20.0)
            .radius(999.0)
            .fill(if on { p.on_accent } else { p.paper })
            .border(1.0, if on { p.accent } else { p.border }),
    )
}

fn settings_switch_row(
    theme: &StudyTheme,
    key: &'static str,
    label: &'static str,
    help: &'static str,
    on: bool,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    let p = theme.palette;
    row()
        .key(key)
        .role("switch")
        .label(label)
        .help(help)
        .checked(on)
        .focusable(true)
        .press_on_return()
        .w_full()
        .items_center()
        .justify_between()
        .gap(10.0)
        .px(12.0)
        .py(10.0)
        .radius(12.0)
        .fill(p.paper)
        .border(1.0, p.border)
        .child(
            text(label)
                .grow(1.0)
                .min_w(0.0)
                .font(TextStyle::new(13.0, 600.0).lh(18.0))
                .color(p.ink),
        )
        .child(settings_switch_track(theme, on))
        .on_press(move |s: &mut State| on_press(s))
}

fn settings_wrap_row(theme: &StudyTheme, on: bool) -> El {
    let p = theme.palette;
    row()
        .key("settings-wrap-code")
        .role("switch")
        .label(strings::WRAP_CODE_LABEL)
        .checked(on)
        .focusable(true)
        .press_on_return()
        .w_full()
        .items_center()
        .justify_between()
        .gap(10.0)
        .px(12.0)
        .py(10.0)
        .radius(12.0)
        .fill(p.paper)
        .border(1.0, p.border)
        .child(
            text(strings::WRAP_CODE_LABEL)
                .grow(1.0)
                .min_w(0.0)
                .font(TextStyle::new(13.0, 600.0).lh(18.0))
                .color(p.ink),
        )
        .child(settings_switch_track(theme, on))
        .on_press(|s: &mut State| s.set_wrap_code(!s.settings.wrap_code))
}

fn settings_autosave_row(theme: &StudyTheme, on: bool) -> El {
    let p = theme.palette;
    row()
        .key("settings-autosave")
        .role("switch")
        .label(strings::AUTOSAVE_LABEL)
        .help(strings::AUTOSAVE_HELP)
        .checked(on)
        .focusable(true)
        .press_on_return()
        .w_full()
        .items_center()
        .justify_between()
        .gap(10.0)
        .px(12.0)
        .py(10.0)
        .radius(12.0)
        .fill(p.paper)
        .border(1.0, p.border)
        .child(
            text(strings::AUTOSAVE_LABEL)
                .grow(1.0)
                .min_w(0.0)
                .font(TextStyle::new(13.0, 600.0).lh(18.0))
                .color(p.ink),
        )
        .child(settings_switch_track(theme, on))
        .on_press(|s: &mut State, tx: &mut Tx| {
            s.set_autosave(!s.settings.autosave, tx);
        })
}

fn settings_entry_button(
    theme: &StudyTheme,
    key: &'static str,
    label: &'static str,
    help: &'static str,
    grow: bool,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    let p = theme.palette;
    let mut entry = row()
        .key(key)
        .role("button")
        .label(label)
        .help(help)
        .focusable(true)
        .press_on_return()
        .items_center()
        .justify_between()
        .gap(10.0)
        .px(12.0)
        .py(11.0)
        .radius(12.0)
        .fill(p.paper)
        .border(1.0, p.border)
        .child(
            text(label)
                .font(TextStyle::new(13.0, 600.0).lh(18.0))
                .color(p.ink),
        )
        .child(
            text(strings::THEME_ENTRY_GLYPH)
                .font(TextStyle::new(15.0, 600.0).lh(18.0))
                .color(p.muted),
        );
    entry = if grow {
        entry.grow(1.0).min_w(0.0)
    } else {
        entry.w_full()
    };
    entry.on_press(move |s: &mut State| on_press(s))
}

fn settings_theme_row(theme: &StudyTheme) -> El {
    settings_entry_button(
        theme,
        "settings-theme",
        strings::THEME,
        strings::SETTINGS_THEME_HELP,
        false,
        |s| s.surface.open_theme_selector(),
    )
}

fn settings_entry_row(s: &State, theme: &StudyTheme) -> El {
    let show_directory =
        s.library.folder_state() == FolderState::Ready || !s.library.roots().is_empty();
    if show_directory {
        row()
            .key("settings-entry-row")
            .w_full()
            .gap(8.0)
            .child(settings_entry_button(
                theme,
                "settings-theme",
                strings::THEME,
                strings::SETTINGS_THEME_HELP,
                true,
                |s| s.surface.open_theme_selector(),
            ))
            .child(settings_entry_button(
                theme,
                "settings-directory",
                strings::DIRECTORY,
                strings::DIRECTORY_HELP,
                true,
                |s| s.open_directory_manager(),
            ))
    } else {
        settings_theme_row(theme)
    }
}

fn theme_card(theme: &StudyTheme, preset: &ThemePreset, checked: bool, key: String) -> El {
    let chrome = theme.palette;
    let palette = preset.palette;
    let mut swatches = row().items_center().gap(2.0);
    for token in palette.token_colors() {
        swatches = swatches.child(
            row()
                .size(12.0, 12.0)
                .radius(3.0)
                .fill(token)
                .border(0.5, palette.border),
        );
    }
    let id = preset.id.clone();
    let category = preset.category;
    let current_dark = theme.kit.dark;
    let mut card = row()
        .key(key)
        .role("radio")
        .label(preset.name.clone())
        .checked(checked)
        .focusable(true)
        .press_on_return()
        .w_full()
        .items_center()
        .gap(10.0)
        .px(12.0)
        .py(10.0)
        .radius(12.0)
        .fill(if checked {
            chrome.accent_surface
        } else {
            chrome.paper
        })
        .border(
            1.0,
            if checked {
                chrome.accent
            } else {
                chrome.border
            },
        )
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(6.0)
                .child(
                    text(preset.name.clone())
                        .font(TextStyle::new(13.0, if checked { 600.0 } else { 500.0 }).lh(18.0))
                        .color(if checked { chrome.accent } else { chrome.ink }),
                )
                .child(swatches),
        );
    if checked {
        card = card.child(
            text(strings::THEME_CHECK)
                .font(TextStyle::new(14.0, 700.0).lh(18.0))
                .color(chrome.accent),
        );
    }
    card.on_press(move |s: &mut State| {
        // Close the selector first so its transient cleanup cannot discard a fresh slot-write
        // failure notice shown in the settings dialog behind it.
        s.surface.close_theme_selector();
        s.select_theme_card(category, &id, current_dark);
    })
}

fn theme_action_button(
    theme: &StudyTheme,
    key: &'static str,
    accessible_label: String,
    visible: &'static str,
    help: Option<&'static str>,
    primary: bool,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    let p = theme.palette;
    let (fill, ink) = if primary {
        (p.accent, p.on_accent)
    } else {
        (p.paper, p.ink)
    };
    let mut button = row()
        .key(key)
        .role("button")
        .label(accessible_label)
        .focusable(true)
        .press_on_return()
        .h(38.0)
        .px(12.0)
        .grow(1.0)
        .items_center()
        .justify_center()
        .gap(6.0)
        .radius(999.0)
        .fill(fill)
        .child(
            text(visible)
                .font(TextStyle::new(12.5, 600.0).lh(17.0))
                .color(ink),
        );
    if !primary {
        button = button.border(1.0, p.border);
    }
    if let Some(help) = help {
        button = button.help(help);
    }
    button.on_press(move |s: &mut State| on_press(s))
}

fn theme_card_action_button(
    theme: &StudyTheme,
    key: String,
    accessible_label: String,
    visible: &'static str,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    let p = theme.palette;
    row()
        .key(key)
        .role("button")
        .label(accessible_label)
        .focusable(true)
        .press_on_return()
        .items_center()
        .justify_center()
        .px(10.0)
        .py(5.0)
        .radius(999.0)
        .fill(p.paper)
        .border(1.0, p.border)
        .child(
            text(visible)
                .font(TextStyle::new(11.5, 600.0).lh(16.0))
                .color(p.ink),
        )
        .on_press(move |s: &mut State| on_press(s))
}

fn theme_card_entry(theme: &StudyTheme, preset: &ThemePreset, checked: bool, key: String) -> El {
    let card = theme_card(theme, preset, checked, key);
    if theme::builtin_preset(&preset.id).is_some() {
        return card;
    }
    let edit_id = preset.id.clone();
    let export_id = preset.id.clone();
    let delete_id = preset.id.clone();
    let edit_label = strings::theme_edit_label(&preset.name);
    let export_label = strings::theme_export_label(&preset.name);
    let delete_label = strings::theme_delete_label(&preset.name);
    col().w_full().gap(4.0).child(card).child(
        row()
            .w_full()
            .items_center()
            .justify_end()
            .gap(6.0)
            .child(theme_card_action_button(
                theme,
                format!("theme-edit-{}", preset.id),
                edit_label,
                strings::EDIT,
                move |s: &mut State| s.open_theme_editor_edit(&edit_id),
            ))
            .child(theme_card_action_button(
                theme,
                format!("theme-export-{}", preset.id),
                export_label,
                strings::EXPORT,
                move |s: &mut State| s.export_theme_file(&export_id),
            ))
            .child(theme_card_action_button(
                theme,
                format!("theme-delete-{}", preset.id),
                delete_label,
                strings::DELETE,
                move |s: &mut State| s.open_theme_delete_confirm(&delete_id),
            )),
    )
}

fn theme_notice_row(s: &State, theme: &StudyTheme) -> Option<El> {
    let notice = s.theme_notice()?;
    let p = theme.palette;
    let message = notice.message.clone();
    Some(
        row()
            .key("theme-notice")
            .role(notice.kind.role())
            .label(message.clone())
            .w_full()
            .px(12.0)
            .py(9.0)
            .radius(12.0)
            .fill(p.accent_surface)
            .border(1.0, p.accent)
            .child(
                text(message)
                    .font(TextStyle::new(12.0, 600.0).lh(17.0))
                    .color(p.ink)
                    .wrap(),
            ),
    )
}

fn theme_category_radio(
    theme: &StudyTheme,
    key: &'static str,
    title: &'static str,
    selected: bool,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    let p = theme.palette;
    let accessible = strings::theme_category_label(title);
    let mut indicator = row()
        .size(18.0, 18.0)
        .center()
        .radius(999.0)
        .border(1.5, if selected { p.accent } else { p.border });
    if selected {
        indicator = indicator.child(row().size(8.0, 8.0).radius(999.0).fill(p.accent));
    }
    row()
        .key(key)
        .role("radio")
        .label(accessible)
        .checked(selected)
        .focusable(true)
        .press_on_return()
        .w_full()
        .items_center()
        .gap(10.0)
        .px(12.0)
        .py(9.0)
        .radius(12.0)
        .fill(if selected { p.accent_surface } else { p.paper })
        .border(1.0, if selected { p.accent } else { p.border })
        .child(indicator)
        .child(
            text(title)
                .font(TextStyle::new(13.0, if selected { 600.0 } else { 500.0 }).lh(18.0))
                .color(if selected { p.accent } else { p.ink }),
        )
        .on_press(move |s: &mut State| on_press(s))
}

/// Theme selector plus its editor/delete confirmation sheets, mounted by every screen whose top
/// bar or settings dialog can open the selector.
pub(crate) fn theme_overlays(
    s: &State,
    theme: &StudyTheme,
    cx: &mut Cx<State>,
    layer: &mut Vec<El>,
) {
    theme_selector_dialog(s, theme, cx, layer);
    theme_editor_dialog(s, theme, cx, layer);
    theme_delete_dialog(s, theme, cx, layer);
}

fn theme_selector_dialog(s: &State, theme: &StudyTheme, cx: &mut Cx<State>, layer: &mut Vec<El>) {
    if !s.surface.theme_selector_open() {
        return;
    }
    let p = theme.palette;
    let current_category = if theme.kit.dark {
        ThemeCategory::Dark
    } else {
        ThemeCategory::Light
    };
    let current_preset = theme::resolve_preset(
        current_category,
        s.settings.slot_id(current_category),
        &s.settings.custom_themes,
    );
    let header = row()
        .w_full()
        .items_center()
        .justify_between()
        .child(
            text(strings::THEME)
                .key("theme-selector-title")
                .role("heading")
                .level(2)
                .font(TextStyle::new(17.0, 700.0).lh(24.0))
                .color(p.ink),
        )
        .child(
            app_view::round_button(
                theme,
                "theme-selector-close",
                strings::CLOSE,
                &app_view::ICON_CLOSE,
                16.0,
            )
            .on_press(|s: &mut State| s.surface.close_theme_selector()),
        );
    let copy_source = current_preset.clone();
    let actions = col()
        .key("theme-selector-actions")
        .w_full()
        .gap(8.0)
        .child(
            row()
                .w_full()
                .gap(8.0)
                .child(theme_action_button(
                    theme,
                    "theme-copy-current",
                    strings::THEME_COPY_CURRENT.to_owned(),
                    strings::THEME_COPY_CURRENT,
                    Some(strings::THEME_COPY_CURRENT_HELP),
                    true,
                    move |s: &mut State| s.open_theme_editor_copy(&copy_source),
                ))
                .child(theme_action_button(
                    theme,
                    "theme-new-blank",
                    strings::THEME_NEW_BLANK.to_owned(),
                    strings::THEME_NEW_BLANK,
                    Some(strings::THEME_NEW_BLANK_HELP),
                    false,
                    move |s: &mut State| s.open_theme_editor_blank(current_category),
                )),
        )
        .child(theme_action_button(
            theme,
            "theme-import",
            strings::THEME_IMPORT.to_owned(),
            strings::THEME_IMPORT,
            Some(strings::THEME_IMPORT_HELP),
            false,
            |s: &mut State| s.import_theme_file(),
        ));
    let mut scroll = col()
        .key("theme-selector-scroll")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec::default())
        .gap(12.0);
    for category in [ThemeCategory::Light, ThemeCategory::Dark] {
        let title = match category {
            ThemeCategory::Light => strings::THEME_GROUP_LIGHT,
            ThemeCategory::Dark => strings::THEME_GROUP_DARK,
        };
        let selected = theme::resolve_preset(
            category,
            s.settings.slot_id(category),
            &s.settings.custom_themes,
        );
        let mut group = col().w_full().gap(6.0);
        for (index, preset) in theme::presets_for_category(category, &s.settings.custom_themes)
            .into_iter()
            .enumerate()
        {
            let checked = preset.id == selected.id;
            let key = format!("theme-card-{}-{index}", category.as_str());
            group = group.child(theme_card_entry(theme, &preset, checked, key));
        }
        scroll = scroll
            .child(settings_section_heading(theme, title))
            .child(group);
    }
    let mut body = col()
        .key("theme-selector-body")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .gap(12.0)
        .child(header)
        .child(actions);
    if let Some(notice) = theme_notice_row(s, theme) {
        body = body.child(notice);
    }
    let body = body.child(scroll);
    let trigger = if s.surface.settings_open() {
        "settings-theme"
    } else if s.surface.screen() == crate::app::Screen::Edit {
        "edit-theme"
    } else {
        "preview-theme"
    };
    crate::sheet::StudySheet::new("theme-selector", strings::THEME, trigger)
        .height(crate::sheet::SheetHeight::Max(500.0))
        .body(body)
        .on_close(|s: &mut State| s.surface.close_theme_selector())
        .show(theme, cx, layer);
}

fn theme_inline_error(theme: &StudyTheme, message: &str) -> El {
    let p = theme.palette;
    row()
        .role("alert")
        .label(message.to_owned())
        .w_full()
        .px(10.0)
        .py(7.0)
        .radius(10.0)
        .fill(p.accent_surface)
        .border(1.0, p.accent)
        .child(
            text(message.to_owned())
                .font(TextStyle::new(12.0, 600.0).lh(17.0))
                .color(p.ink)
                .wrap(),
        )
}

fn theme_labeled_field(
    theme: &StudyTheme,
    label: &'static str,
    label_width: f32,
    input: El,
    error: Option<String>,
) -> El {
    let p = theme.palette;
    let invalid = error.is_some();
    let frame = row()
        .w_full()
        .items_center()
        .gap(10.0)
        .child(
            text(label)
                .font(TextStyle::new(12.5, 600.0).lh(17.0))
                .color(p.ink)
                .w(label_width),
        )
        .child(
            row()
                .grow(1.0)
                .min_w(0.0)
                .items_center()
                .radius(10.0)
                .fill(p.paper)
                .border(
                    if invalid { 1.5 } else { 1.0 },
                    if invalid { p.accent } else { p.border },
                )
                .child(input),
        );
    let mut block = col().w_full().gap(3.0).child(frame);
    if let Some(message) = error {
        block = block.child(theme_inline_error(theme, &message));
    }
    block
}

fn sample_code_token(label: &'static str, color: Color) -> El {
    text(label)
        .font(TextStyle::new(10.5, 500.0).lh(15.0))
        .color(color)
}

fn theme_sample_card(palette: StudyPalette, syntax: ThemeSyntaxPalette) -> El {
    let code_line = |tokens: Vec<El>| {
        let mut line = row().items_center().gap(4.0);
        for token in tokens {
            line = line.child(token);
        }
        line
    };
    let highlighted = row()
        .items_center()
        .gap(4.0)
        .px(4.0)
        .py(2.0)
        .radius(4.0)
        .fill(palette.code_highlight)
        .child(sample_code_token(
            strings::THEME_SAMPLE_CODE_KEYWORD,
            syntax.keyword,
        ))
        .child(sample_code_token(
            strings::THEME_SAMPLE_CODE_FUNCTION,
            syntax.function,
        ))
        .child(sample_code_token(
            strings::THEME_SAMPLE_CODE_PUNCTUATION,
            syntax.punctuation,
        ));
    let code_block = col()
        .w_full()
        .gap(4.0)
        .px(10.0)
        .py(8.0)
        .radius(10.0)
        .fill(palette.code_bg)
        .border(1.0, palette.code_highlight)
        .child(
            row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(8.0)
                .child(
                    text(strings::THEME_SAMPLE_CODE_HEADER)
                        .font(TextStyle::new(11.0, 600.0).lh(15.0))
                        .color(palette.code_ink),
                )
                .child(
                    text(strings::THEME_SAMPLE_CODE_MUTED)
                        .font(TextStyle::new(10.0, 400.0).lh(14.0))
                        .color(palette.code_muted),
                ),
        )
        .child(highlighted)
        .child(code_line(vec![
            sample_code_token(strings::THEME_SAMPLE_CODE_PARAMETER, syntax.parameter),
            sample_code_token(strings::THEME_SAMPLE_CODE_TYPE, syntax.type_),
            sample_code_token(strings::THEME_SAMPLE_CODE_VARIABLE, syntax.variable),
            sample_code_token(strings::THEME_SAMPLE_CODE_OPERATOR, syntax.operator),
        ]))
        .child(code_line(vec![
            sample_code_token(strings::THEME_SAMPLE_CODE_STRING, syntax.string),
            sample_code_token(strings::THEME_SAMPLE_CODE_NUMBER, syntax.number),
            sample_code_token(strings::THEME_SAMPLE_CODE_PROPERTY, syntax.property),
            sample_code_token(strings::THEME_SAMPLE_CODE_ATTRIBUTE, syntax.attribute),
            sample_code_token(strings::THEME_SAMPLE_CODE_REGEX, syntax.regex),
        ]))
        .child(code_line(vec![
            sample_code_token(strings::THEME_SAMPLE_CODE_COMMENT, syntax.comment),
            sample_code_token(strings::THEME_SAMPLE_CODE_HEADING, syntax.heading),
            sample_code_token(strings::THEME_SAMPLE_CODE_LINK, syntax.link),
            sample_code_token(strings::THEME_SAMPLE_CODE_INSERTED, syntax.inserted),
            sample_code_token(strings::THEME_SAMPLE_CODE_DELETED, syntax.deleted),
        ]))
        .child(
            row()
                .w_full()
                .px(4.0)
                .py(2.0)
                .radius(4.0)
                .fill(palette.diff_removed)
                .child(
                    text(strings::THEME_SAMPLE_DIFF)
                        .font(TextStyle::new(10.5, 500.0).lh(15.0))
                        .color(palette.code_ink),
                ),
        );
    let card = col()
        .key("theme-preview-card")
        .role("region")
        .label(strings::THEME_EDITOR_PREVIEW_LABEL)
        .w_full()
        .gap(8.0)
        .px(12.0)
        .py(12.0)
        .radius(14.0)
        .fill(palette.paper)
        .border(1.0, palette.border)
        .child(
            text(strings::THEME_SAMPLE_HEADING)
                .font(TextStyle::new(17.0, 700.0).lh(23.0))
                .color(palette.ink),
        )
        .child(
            text(strings::THEME_SAMPLE_BODY)
                .font(TextStyle::new(12.5, 400.0).lh(19.0))
                .color(palette.ink)
                .wrap(),
        )
        .child(
            text(strings::THEME_SAMPLE_MUTED)
                .font(TextStyle::new(11.5, 400.0).lh(17.0))
                .color(palette.muted)
                .wrap(),
        )
        .child(
            row()
                .w_full()
                .items_center()
                .gap(8.0)
                .child(
                    row()
                        .items_center()
                        .justify_center()
                        .px(12.0)
                        .py(6.0)
                        .radius(999.0)
                        .fill(palette.accent)
                        .child(
                            text(strings::THEME_SAMPLE_ACCENT_BUTTON)
                                .font(TextStyle::new(12.0, 700.0).lh(17.0))
                                .color(palette.on_accent),
                        ),
                )
                .child(
                    row()
                        .items_center()
                        .justify_center()
                        .px(8.0)
                        .py(4.0)
                        .radius(999.0)
                        .fill(palette.accent_surface)
                        .child(
                            text(strings::THEME_SAMPLE_BADGE)
                                .font(TextStyle::new(11.0, 600.0).lh(16.0))
                                .color(palette.accent),
                        ),
                )
                .child(
                    text(strings::THEME_SAMPLE_LINK)
                        .font(TextStyle::new(12.0, 600.0).lh(17.0))
                        .color(palette.accent),
                ),
        )
        .child(
            col()
                .w_full()
                .gap(2.0)
                .child(
                    text(strings::THEME_SAMPLE_LIST_1)
                        .font(TextStyle::new(12.0, 400.0).lh(18.0))
                        .color(palette.ink),
                )
                .child(
                    text(strings::THEME_SAMPLE_LIST_2)
                        .font(TextStyle::new(12.0, 400.0).lh(18.0))
                        .color(palette.ink),
                ),
        )
        .child(code_block);
    col()
        .key("theme-preview-canvas")
        .w_full()
        .px(10.0)
        .py(10.0)
        .radius(16.0)
        .fill(palette.canvas)
        .child(card)
}

fn theme_editor_dialog(s: &State, theme: &StudyTheme, cx: &mut Cx<State>, layer: &mut Vec<El>) {
    if !s.surface.theme_selector_open() {
        return;
    }
    let Some(draft) = s.theme_editor_draft() else {
        return;
    };
    let p = theme.palette;
    let errors = if draft.show_errors {
        draft.validate(&s.settings.custom_themes)
    } else {
        crate::theme_editor::ThemeEditorErrors::default()
    };
    let effective_palette = draft.effective_palette();
    let effective_syntax = draft.effective_syntax();
    let warnings = draft.contrast_warnings();
    let header = row()
        .w_full()
        .items_center()
        .justify_between()
        .child(
            text(strings::THEME_EDITOR_TITLE)
                .key("theme-editor-title")
                .role("heading")
                .level(2)
                .font(TextStyle::new(17.0, 700.0).lh(24.0))
                .color(p.ink),
        )
        .child(
            app_view::round_button(
                theme,
                "theme-editor-close",
                strings::CLOSE,
                &app_view::ICON_CLOSE,
                16.0,
            )
            .on_press(|s: &mut State| s.close_theme_editor()),
        );

    let mut scroll = col()
        .key("theme-editor-scroll")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec::default())
        .gap(12.0);
    if let Some(notice) = theme_notice_row(s, theme) {
        scroll = scroll.child(notice);
    }

    let name_error = errors.name.clone();
    let name_input = TextInput::new(draft.name_edit())
        .label(strings::NAME_LABEL)
        .autofocus()
        .plain()
        .width(None)
        .invalid(name_error.is_some())
        .on_edit(|s: &mut State| s.theme_editor_name_mut())
        .build(&theme.kit)
        .key("theme-editor-name")
        .grow(1.0)
        .min_w(0.0);
    scroll = scroll.child(theme_labeled_field(
        theme,
        strings::NAME_LABEL,
        52.0,
        name_input,
        name_error,
    ));

    let mut category_block = col().w_full().gap(6.0).child(settings_section_heading(
        theme,
        strings::THEME_EDITOR_CATEGORY,
    ));
    if draft.is_blank() {
        category_block = category_block
            .child(theme_category_radio(
                theme,
                "theme-category-light",
                strings::THEME_GROUP_LIGHT,
                draft.category == ThemeCategory::Light,
                |s: &mut State| {
                    s.select_theme_editor_blank_category(ThemeCategory::Light);
                },
            ))
            .child(theme_category_radio(
                theme,
                "theme-category-dark",
                strings::THEME_GROUP_DARK,
                draft.category == ThemeCategory::Dark,
                |s: &mut State| {
                    s.select_theme_editor_blank_category(ThemeCategory::Dark);
                },
            ));
    } else {
        let category = match draft.category {
            ThemeCategory::Light => strings::THEME_GROUP_LIGHT,
            ThemeCategory::Dark => strings::THEME_GROUP_DARK,
        };
        category_block = category_block.child(
            text(strings::theme_category_label(category))
                .font(TextStyle::new(13.0, 500.0).lh(19.0))
                .color(p.ink),
        );
    }
    scroll = scroll.child(category_block);

    scroll = scroll
        .child(settings_section_heading(
            theme,
            strings::THEME_EDITOR_PREVIEW,
        ))
        .child(theme_sample_card(effective_palette, effective_syntax));

    let mut contrast_block = col().w_full().gap(6.0).child(settings_section_heading(
        theme,
        strings::THEME_EDITOR_CONTRAST,
    ));
    if warnings.text {
        contrast_block = contrast_block.child(theme_inline_error(
            theme,
            strings::THEME_CONTRAST_TEXT_WARNING,
        ));
    }
    if warnings.border {
        contrast_block = contrast_block.child(theme_inline_error(
            theme,
            strings::THEME_CONTRAST_BORDER_WARNING,
        ));
    }
    if !warnings.any() {
        contrast_block = contrast_block.child(
            row()
                .role("status")
                .label(strings::THEME_CONTRAST_OK)
                .w_full()
                .px(10.0)
                .py(7.0)
                .radius(10.0)
                .fill(p.paper)
                .border(1.0, p.border)
                .child(
                    text(strings::THEME_CONTRAST_OK)
                        .font(TextStyle::new(12.0, 600.0).lh(17.0))
                        .color(p.ink),
                ),
        );
    }
    scroll = scroll.child(contrast_block);

    scroll = scroll.child(settings_section_heading(
        theme,
        strings::THEME_EDITOR_PALETTE,
    ));
    for (index, label) in strings::THEME_COLOR_LABELS.into_iter().enumerate() {
        let error = errors.palette[index].clone();
        let input = TextInput::new(draft.palette_edit(index))
            .label(label)
            .plain()
            .width(None)
            .invalid(error.is_some())
            .reveal_caret_on_focus(true)
            .on_edit(move |s: &mut State| s.theme_editor_palette_mut(index))
            .build(&theme.kit)
            .key(format!("theme-palette-{index}"))
            .grow(1.0)
            .min_w(0.0);
        scroll = scroll.child(theme_labeled_field(theme, label, 76.0, input, error));
    }

    scroll = scroll.child(settings_section_heading(
        theme,
        strings::THEME_EDITOR_SYNTAX,
    ));
    for (index, label) in strings::THEME_SYNTAX_LABELS.into_iter().enumerate() {
        let error = errors.syntax[index].clone();
        let input = TextInput::new(draft.syntax_edit(index))
            .label(label)
            .plain()
            .width(None)
            .invalid(error.is_some())
            .reveal_caret_on_focus(true)
            .on_edit(move |s: &mut State| s.theme_editor_syntax_mut(index))
            .build(&theme.kit)
            .key(format!("theme-syntax-{index}"))
            .grow(1.0)
            .min_w(0.0);
        scroll = scroll.child(theme_labeled_field(theme, label, 76.0, input, error));
    }

    let footer = row()
        .key("theme-editor-actions")
        .w_full()
        .items_center()
        .justify_end()
        .gap(8.0)
        .child(dialog_button(
            theme,
            "theme-editor-reset",
            strings::THEME_EDITOR_RESET.to_owned(),
            false,
            |s, _tx| s.reset_theme_editor_colors(),
        ))
        .child(dialog_button(
            theme,
            "theme-editor-cancel",
            strings::CANCEL.to_owned(),
            false,
            |s, _tx| s.close_theme_editor(),
        ))
        .child(dialog_button(
            theme,
            "theme-editor-save",
            strings::SAVE.to_owned(),
            true,
            |s, _tx| s.save_theme_editor(),
        ));
    let body = col()
        .key("theme-editor-body")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .gap(12.0)
        .child(header)
        .child(scroll)
        .child(footer);
    crate::sheet::StudySheet::new(
        "theme-editor",
        strings::THEME_EDITOR_TITLE,
        draft.trigger.clone(),
    )
    .height(crate::sheet::SheetHeight::Max(500.0))
    .body(body)
    .on_close(|s: &mut State| s.close_theme_editor())
    .show(theme, cx, layer);
}

fn theme_delete_dialog(s: &State, theme: &StudyTheme, cx: &mut Cx<State>, layer: &mut Vec<El>) {
    if !s.surface.theme_selector_open() {
        return;
    }
    let Some(id) = s.theme_editor_delete_confirm() else {
        return;
    };
    let Some(name) = s
        .settings
        .custom_themes
        .iter()
        .find(|theme| theme.id == id)
        .map(|theme| theme.name.clone())
    else {
        return;
    };
    let p = theme.palette;
    let body = col()
        .w_full()
        .gap(12.0)
        .child(
            text(strings::theme_delete_body(&name))
                .font(TextStyle::new(13.5, 400.0).lh(21.0))
                .color(p.ink)
                .wrap(),
        )
        .child(
            row()
                .w_full()
                .items_center()
                .justify_end()
                .gap(8.0)
                .child(dialog_button(
                    theme,
                    "theme-delete-cancel",
                    strings::CANCEL.to_owned(),
                    false,
                    |s, _tx| s.cancel_theme_delete(),
                ))
                .child(dialog_button(
                    theme,
                    "theme-delete-confirm",
                    strings::THEME_DELETE_CONFIRM.to_owned(),
                    true,
                    |s, tx| {
                        s.confirm_theme_delete();
                        tx.focus_when_shown("theme-copy-current", false);
                    },
                )),
        );
    crate::sheet::StudySheet::new(
        "theme-delete-dialog",
        strings::THEME_DELETE_TITLE,
        format!("theme-delete-{id}"),
    )
    .height(crate::sheet::SheetHeight::Fit)
    .with_title()
    .body(body)
    .on_close(|s: &mut State| s.cancel_theme_delete())
    .show(theme, cx, layer);
}

fn settings_dialog(s: &State, theme: &StudyTheme, cx: &mut Cx<State>, layer: &mut Vec<El>) {
    if !s.surface.settings_open() {
        return;
    }
    let p = theme.palette;
    let header = row()
        .w_full()
        .items_center()
        .justify_between()
        .child(
            text(strings::SETTINGS)
                .key("settings-title")
                .role("heading")
                .level(2)
                .font(TextStyle::new(17.0, 700.0).lh(24.0))
                .color(p.ink),
        )
        .child(
            app_view::round_button(
                theme,
                "settings-close",
                strings::CLOSE,
                &app_view::ICON_CLOSE,
                16.0,
            )
            .on_press(|s: &mut State| s.surface.close_settings()),
        );
    let appearance = settings_row_group([
        settings_radio_row(
            theme,
            "settings-appearance-system",
            strings::APPEARANCE_SYSTEM,
            s.settings.appearance == AppearanceMode::System,
            |s| s.set_appearance_mode(AppearanceMode::System),
        ),
        settings_radio_row(
            theme,
            "settings-appearance-light",
            strings::APPEARANCE_LIGHT,
            s.settings.appearance == AppearanceMode::Light,
            |s| s.set_appearance_mode(AppearanceMode::Light),
        ),
        settings_radio_row(
            theme,
            "settings-appearance-dark",
            strings::APPEARANCE_DARK,
            s.settings.appearance == AppearanceMode::Dark,
            |s| s.set_appearance_mode(AppearanceMode::Dark),
        ),
    ]);
    let fonts = settings_row_group([
        settings_radio_row(
            theme,
            "settings-font-standard",
            strings::FONT_STANDARD,
            s.settings.font_size == FontSize::Standard,
            |s| s.set_font_size(FontSize::Standard),
        ),
        settings_radio_row(
            theme,
            "settings-font-large",
            strings::FONT_LARGE,
            s.settings.font_size == FontSize::Large,
            |s| s.set_font_size(FontSize::Large),
        ),
        settings_radio_row(
            theme,
            "settings-font-extra-large",
            strings::FONT_EXTRA_LARGE,
            s.settings.font_size == FontSize::ExtraLarge,
            |s| s.set_font_size(FontSize::ExtraLarge),
        ),
    ]);
    let motion = s.settings.theme_motion;
    let motion_intensity = settings_row_group([
        settings_radio_row(
            theme,
            "settings-motion-gentle",
            strings::MOTION_GENTLE,
            motion.intensity == ThemeMotionIntensity::Gentle,
            |s| s.set_theme_motion_intensity(ThemeMotionIntensity::Gentle),
        ),
        settings_radio_row(
            theme,
            "settings-motion-full",
            strings::MOTION_FULL,
            motion.intensity == ThemeMotionIntensity::Full,
            |s| s.set_theme_motion_intensity(ThemeMotionIntensity::Full),
        ),
        settings_radio_row(
            theme,
            "settings-motion-off",
            strings::MOTION_OFF,
            motion.intensity == ThemeMotionIntensity::Off,
            |s| s.set_theme_motion_intensity(ThemeMotionIntensity::Off),
        ),
    ]);
    let motion_protections = settings_row_group([
        settings_switch_row(
            theme,
            "settings-motion-reduced",
            strings::MOTION_RESPECT_REDUCED,
            strings::MOTION_RESPECT_REDUCED_HELP,
            motion.respect_reduced_motion,
            |s| {
                s.set_theme_motion_respect_reduced_motion(
                    !s.settings.theme_motion.respect_reduced_motion,
                )
            },
        ),
        settings_switch_row(
            theme,
            "settings-motion-typing",
            strings::MOTION_PAUSE_TYPING,
            strings::MOTION_PAUSE_TYPING_HELP,
            motion.pause_while_typing,
            |s| s.set_theme_motion_pause_typing(!s.settings.theme_motion.pause_while_typing),
        ),
        settings_switch_row(
            theme,
            "settings-motion-background",
            strings::MOTION_PAUSE_BACKGROUND,
            strings::MOTION_PAUSE_BACKGROUND_HELP,
            motion.pause_in_background,
            |s| s.set_theme_motion_pause_background(!s.settings.theme_motion.pause_in_background),
        ),
        settings_switch_row(
            theme,
            "settings-motion-large",
            strings::MOTION_DISABLE_LARGE_FILES,
            strings::MOTION_DISABLE_LARGE_FILES_HELP,
            motion.disable_large_files,
            |s| {
                s.set_theme_motion_disable_large_files(!s.settings.theme_motion.disable_large_files)
            },
        ),
    ]);
    let mut scroll = col()
        .key("settings-scroll")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec::default())
        .gap(12.0);
    if let Some(notice) = theme_notice_row(s, theme) {
        scroll = scroll.child(notice);
    }
    let scroll = scroll
        .child(settings_entry_row(s, theme))
        .child(settings_section_heading(
            theme,
            strings::SETTINGS_APPEARANCE,
        ))
        .child(appearance)
        .child(settings_section_heading(
            theme,
            strings::SETTINGS_DOCUMENT_FONT,
        ))
        .child(fonts)
        .child(settings_section_heading(theme, strings::SETTINGS_WRAP))
        .child(settings_wrap_row(theme, s.settings.wrap_code))
        .child(settings_section_heading(theme, strings::SETTINGS_SAVE))
        .child(settings_autosave_row(theme, s.settings.autosave))
        .child(settings_section_heading(theme, strings::SETTINGS_MOTION))
        .child(
            text(strings::SETTINGS_MOTION_NOTE)
                .font(TextStyle::new(12.0, 400.0).lh(17.0))
                .color(p.muted)
                .wrap(),
        )
        .child(motion_intensity)
        .child(motion_protections);
    let body = col()
        .key("settings-body")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .gap(12.0)
        .child(header)
        .child(scroll);
    crate::sheet::StudySheet::new("settings-dialog", strings::SETTINGS, "library-settings")
        .height(crate::sheet::SheetHeight::Max(500.0))
        .body(body)
        .on_close(|s: &mut State| s.surface.close_settings())
        .show(theme, cx, layer);
}

fn directory_action_button(
    theme: &StudyTheme,
    key: String,
    accessible_label: String,
    visible: &'static str,
    help: &'static str,
    primary: bool,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    let p = theme.palette;
    let (fill, ink) = if primary {
        (p.accent, p.on_accent)
    } else {
        (p.paper, p.ink)
    };
    let mut button = row()
        .key(key)
        .role("button")
        .label(accessible_label)
        .help(help)
        .focusable(true)
        .press_on_return()
        .h(34.0)
        .px(14.0)
        .center()
        .radius(999.0)
        .fill(fill)
        .child(
            text(visible)
                .font(TextStyle::new(12.0, 600.0).lh(16.0))
                .color(ink),
        );
    if !primary {
        button = button.border(1.0, p.border);
    }
    button.on_press(move |s: &mut State| on_press(s))
}

fn directory_error_banner(theme: &StudyTheme, error: &str) -> El {
    let p = theme.palette;
    row()
        .key("directory-manager-error")
        .role("alert")
        .label(error.to_owned())
        .w_full()
        .px(12.0)
        .py(9.0)
        .radius(12.0)
        .fill(p.accent_surface)
        .border(1.0, p.accent)
        .child(
            text(error.to_owned())
                .font(TextStyle::new(12.5, 600.0).lh(17.0))
                .color(p.ink)
                .wrap(),
        )
}

fn directory_root_actions(theme: &StudyTheme, index: usize, root: &RootInfo) -> Option<El> {
    let switch_id = root.id.clone();
    let remove_id = root.id.clone();
    let mut actions = row().w_full().items_center().justify_end().gap(8.0);
    if !root.active {
        actions = actions.child(directory_action_button(
            theme,
            format!("directory-switch-{index}"),
            strings::directory_switch_label(&root.name),
            strings::DIRECTORY_SWITCH,
            strings::DIRECTORY_SWITCH_HELP,
            true,
            move |s| s.select_directory_root(&switch_id),
        ));
    }
    if root.removable {
        actions = actions.child(directory_action_button(
            theme,
            format!("directory-remove-{index}"),
            strings::directory_remove_label(&root.name),
            strings::DIRECTORY_REMOVE,
            strings::DIRECTORY_REMOVE_HELP,
            false,
            move |s| s.remove_directory_root(&remove_id),
        ));
    }
    (!root.active || root.removable).then_some(actions)
}

fn directory_root_card(theme: &StudyTheme, index: usize, root: &RootInfo) -> El {
    let p = theme.palette;
    let mut title_row = row().w_full().items_center().gap(8.0).child(
        text(root.name.clone())
            .grow(1.0)
            .min_w(0.0)
            .font(TextStyle::new(13.5, 600.0).lh(18.0))
            .color(p.ink)
            .truncate(),
    );
    if root.active {
        title_row = title_row.child(
            row()
                .key(format!("directory-active-{index}"))
                .role("status")
                .label(strings::DIRECTORY_ACTIVE)
                .radius(999.0)
                .fill(p.accent_surface)
                .px(8.0)
                .py(2.0)
                .child(
                    text(strings::DIRECTORY_ACTIVE)
                        .font(TextStyle::new(11.0, 600.0).lh(15.0))
                        .color(p.accent),
                ),
        );
    }
    let card = col()
        .key(format!("directory-root-{index}"))
        .w_full()
        .gap(8.0)
        .px(12.0)
        .py(10.0)
        .radius(12.0)
        .fill(p.paper)
        .border(1.0, if root.active { p.accent } else { p.border })
        .child(title_row);
    match directory_root_actions(theme, index, root) {
        Some(actions) => card.child(actions),
        None => card,
    }
}

fn directory_root_list(theme: &StudyTheme, roots: &[RootInfo]) -> El {
    let p = theme.palette;
    let mut list = col().w_full().gap(8.0);
    if roots.is_empty() {
        list = list.child(
            text(strings::DIRECTORY_EMPTY)
                .font(TextStyle::new(12.5, 400.0).lh(18.0))
                .color(p.muted)
                .wrap(),
        );
    }
    for (index, root) in roots.iter().enumerate() {
        list = list.child(directory_root_card(theme, index, root));
    }
    list
}

fn directory_add_button(theme: &StudyTheme) -> El {
    let p = theme.palette;
    row()
        .key("directory-add")
        .role("button")
        .label(strings::DIRECTORY_ADD)
        .help(strings::DIRECTORY_HELP)
        .focusable(true)
        .press_on_return()
        .w_full()
        .h(40.0)
        .center()
        .radius(999.0)
        .fill(p.accent)
        .child(
            text(strings::DIRECTORY_ADD)
                .font(TextStyle::new(13.0, 700.0).lh(18.0))
                .color(p.on_accent),
        )
        .on_press(|s: &mut State| s.pick_folder())
}

fn directory_manager_dialog(
    s: &State,
    theme: &StudyTheme,
    cx: &mut Cx<State>,
    layer: &mut Vec<El>,
) {
    if !s.surface.directory_manager_open() {
        return;
    }
    if s.library.folder_state() != FolderState::Ready && s.library.roots().is_empty() {
        return;
    }
    let p = theme.palette;
    let mut body = col()
        .key("directory-manager-body")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .gap(12.0);
    if let Some(error) = s.library.folder_error() {
        body = body.child(directory_error_banner(
            theme,
            strings::folder_pick_error(error),
        ));
    }
    let list = directory_root_list(theme, s.library.roots());
    body = body
        .child(
            text(strings::DIRECTORY_REMOVE_NOTE)
                .font(TextStyle::new(12.0, 400.0).lh(17.0))
                .color(p.muted)
                .wrap(),
        )
        .child(
            col()
                .key("directory-manager-scroll")
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .scroll(ScrollSpec::default())
                .child(list),
        )
        .child(directory_add_button(theme));
    crate::sheet::StudySheet::new("directory-manager", strings::DIRECTORY, "library-path-pill")
        .height(crate::sheet::SheetHeight::Max(500.0))
        .with_header()
        .body(body)
        .on_close(|s: &mut State| s.surface.close_directory_manager())
        .show(theme, cx, layer);
}

fn library_dialog(s: &State, theme: &StudyTheme, cx: &mut Cx<State>, layer: &mut Vec<El>) {
    let Some(dialog) = s.library.dialog.as_ref() else {
        return;
    };
    let p = theme.palette;
    let trigger = match dialog {
        LibraryDialog::Menu { trigger, .. }
        | LibraryDialog::Form { trigger, .. }
        | LibraryDialog::Confirm { trigger, .. } => trigger.clone(),
    };
    let (title, body) = match dialog {
        LibraryDialog::Menu { kind, title, .. } => {
            let mut body = col().w_full().gap(6.0);
            let options = menu_options(kind);
            let cancel_index = options.len();
            for (index, (label, action)) in options.into_iter().enumerate() {
                body = body.child(menu_option_button(theme, index, label, move |s| {
                    s.activate_library_menu(action.clone());
                }));
            }
            body = body.child(menu_option_button(
                theme,
                cancel_index,
                strings::CANCEL.to_owned(),
                |s| {
                    s.cancel_library_dialog();
                },
            ));
            (title.to_string(), body)
        }
        LibraryDialog::Form {
            kind, input, error, ..
        } => {
            let mut body = col().w_full().gap(12.0);
            let field = TextInput::new(input)
                .label(strings::NAME_LABEL)
                .autofocus()
                .plain()
                .width(None)
                .on_edit(|s: &mut State| {
                    s.library
                        .dialog_input_mut()
                        .expect("form dialog has a bound input")
                })
                .on_change(|s: &mut State, _tx: &mut Tx| s.on_library_dialog_input_change())
                .on_key_preview(|s: &mut State, ev: &KeyEvent, tx: &mut Tx| {
                    s.on_library_dialog_form_key(ev, tx)
                })
                .build(&theme.kit)
                .key("library-dialog-input")
                .w_full()
                .min_w(0.0);
            body = body.child(
                row()
                    .key("library-dialog-field")
                    .w_full()
                    .items_center()
                    .radius(12.0)
                    .fill(p.paper)
                    .border(1.0, p.border)
                    .child(field),
            );
            if let Some(error) = error {
                body = body.child(dialog_error_banner(theme, error));
            }
            body = body.child(dialog_buttons(theme, kind.confirm_label()));
            (kind.title().to_owned(), body)
        }
        LibraryDialog::Confirm { kind, error, .. } => {
            let mut body = col().w_full().gap(12.0);
            body = body.child(
                text(kind.body())
                    .font(TextStyle::new(13.5, 400.0).lh(21.0))
                    .color(p.ink)
                    .wrap()
                    .w_full(),
            );
            if let Some(error) = error {
                body = body.child(dialog_error_banner(theme, error));
            }
            body = body.child(dialog_buttons(theme, kind.confirm_label()));
            (kind.title().to_owned(), body)
        }
    };

    crate::sheet::StudySheet::new("library-dialog", title, trigger)
        .height(crate::sheet::SheetHeight::Fit)
        .with_title()
        .body(body)
        .on_close(|s: &mut State| {
            s.cancel_library_dialog();
        })
        .show(theme, cx, layer);
}

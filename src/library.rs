//! The full-screen 「我的笔记」 library: a virtualized, folder-grouped card list derived from
//! the notes root through the [`FileProvider`] seam, plus its empty, error and banner states.

use rune::{Cx, El, GrowthSpec, Icon, ScrollPos, ScrollSpec, TextStyle, Tx, col, icon, row, text};
use rune_kit::root;

use crate::app::State;
use crate::files::{Entry, FileError, FileProvider};
use crate::root::FolderState;
use crate::strings;
use crate::theme::StudyTheme;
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

/// One folder group: either a direct subfolder of the root or the root's own files (`根目录`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Folder {
    /// Display name (the subfolder name, or `根目录`).
    pub name: String,
    /// `/`-separated directory relative to the root; empty for the root group.
    pub rel_dir: String,
    pub files: Vec<Note>,
    /// Set when this subfolder could not be listed.
    pub error: Option<FileError>,
}

/// The grouped listing of the notes root.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Library {
    /// Subfolders sorted by name, then the root group (`根目录`) when it holds files.
    pub folders: Vec<Folder>,
    pub total_files: usize,
    /// Set when the notes root itself could not be listed.
    pub error: Option<FileError>,
}

/// One row of the flattened, virtualized library list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LibraryRow {
    Folder(usize),
    Note { folder: usize, file: usize },
    FolderEmpty(usize),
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

fn note_in(dir: &str, entry: Entry) -> Note {
    let rel_path = if dir.is_empty() {
        entry.name.clone()
    } else {
        format!("{dir}/{}", entry.name)
    };
    Note {
        name: entry.name,
        rel_path,
        size: entry.size,
        modified: entry.modified,
    }
}

impl Library {
    /// Reads the notes root and one level of subfolders through `provider` and groups the
    /// Markdown files by folder. Root-level files go into the `根目录` group, shown last.
    pub fn load(provider: &impl FileProvider) -> Self {
        let entries = match provider.list_dir("") {
            Ok(entries) => entries,
            Err(error) => {
                return Self {
                    folders: Vec::new(),
                    total_files: 0,
                    error: Some(error),
                };
            }
        };
        let mut dirs = Vec::new();
        let mut root_entries = Vec::new();
        for entry in entries {
            if is_hidden(&entry.name) {
                continue;
            }
            if entry.is_dir {
                dirs.push(entry.name);
            } else if is_markdown(&entry.name) {
                root_entries.push(entry);
            }
        }
        dirs.sort();
        dirs.dedup();

        let mut folders = Vec::with_capacity(dirs.len() + 1);
        for dir in dirs {
            let mut folder = Folder {
                name: dir.clone(),
                rel_dir: dir.clone(),
                files: Vec::new(),
                error: None,
            };
            match provider.list_dir(&dir) {
                Ok(entries) => {
                    folder.files = entries
                        .into_iter()
                        .filter(|entry| {
                            !entry.is_dir && !is_hidden(&entry.name) && is_markdown(&entry.name)
                        })
                        .map(|entry| note_in(&dir, entry))
                        .collect();
                    folder.files.sort_by(|a, b| a.name.cmp(&b.name));
                }
                Err(error) => folder.error = Some(error),
            }
            folders.push(folder);
        }

        if !root_entries.is_empty() {
            let mut files: Vec<Note> = root_entries
                .into_iter()
                .map(|entry| note_in("", entry))
                .collect();
            files.sort_by(|a, b| a.name.cmp(&b.name));
            folders.push(Folder {
                name: strings::ROOT_GROUP.to_owned(),
                rel_dir: String::new(),
                files,
                error: None,
            });
        }

        let total_files = folders.iter().map(|folder| folder.files.len()).sum();
        Self {
            folders,
            total_files,
            error: None,
        }
    }

    /// True when the root was read successfully but holds no Markdown files or folders at all.
    pub fn is_empty(&self) -> bool {
        self.error.is_none() && self.folders.is_empty()
    }

    /// Flattens the groups into the row sequence the virtualized list renders.
    pub fn rows(&self) -> Vec<LibraryRow> {
        let mut rows = Vec::new();
        for (folder_index, folder) in self.folders.iter().enumerate() {
            rows.push(LibraryRow::Folder(folder_index));
            if folder.files.is_empty() {
                rows.push(LibraryRow::FolderEmpty(folder_index));
            } else {
                for file_index in 0..folder.files.len() {
                    rows.push(LibraryRow::Note {
                        folder: folder_index,
                        file: file_index,
                    });
                }
            }
        }
        rows
    }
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

/// Path pill shared by the library and folder-gate headers.
fn library_path_pill(theme: &StudyTheme) -> El {
    let p = theme.palette;
    row()
        .key("library-path-pill")
        .radius(999.0)
        .fill(p.accent_surface)
        .px(10.0)
        .py(4.0)
        .child(
            text(strings::LIB_PATH)
                .font(TextStyle::new(11.5, 600.0).lh(16.0))
                .color(p.accent),
        )
}

/// Header shared by the library and folder-gate surfaces: big title plus a path-pill row. The
/// library variant adds the 「更多」 round button and autosave status next to the path pill.
fn library_header(s: &State, theme: &StudyTheme, show_more: bool, show_status: bool) -> El {
    let p = theme.palette;
    let mut title_row = row().w_full().items_center().justify_between().child(
        text(strings::LIB_TITLE)
            .key("library-title")
            .role("heading")
            .level(1)
            .font(TextStyle::new(26.0, 800.0).lh(32.0))
            .color(p.ink),
    );
    if show_more {
        title_row = title_row.child(app_view::round_button(
            theme,
            "library-more",
            strings::MORE,
            &app_view::ICON_MORE,
            18.0,
        ));
    }
    let mut path_row = row()
        .key("library-path-row")
        .w_full()
        .items_center()
        .gap(10.0)
        .child(library_path_pill(theme));
    if show_status {
        // Push the autosave status to the right edge, aligned with the path pill.
        path_row = path_row
            .justify_between()
            .child(app_view::save_status(s, theme));
    }
    col()
        .key("library-header")
        .role("navigation")
        .label(strings::LIB_NAV)
        .w_full()
        .px(18.0)
        .pt(18.0)
        .pb(8.0)
        .gap(8.0)
        .child(title_row)
        .child(path_row)
}

/// Shared state panel: tinted icon square + title + body over an optional heading role, with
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

/// The library screen: 书房 header (title, path pill, more) over the virtualized grouped cards.
/// First-run onboarding and revoked-folder prompt shown when the notes folder is not authorized.
/// The action button asks the platform to open its folder picker (SAF folder picker on Android).
pub(crate) fn folder_gate(s: &State, cx: &mut Cx<State>, theme: &StudyTheme) -> El {
    let p = theme.palette;
    let [top, right, bottom, left] = cx.safe_area();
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

    let header = library_header(s, theme, false, false);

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
        .pb(bottom)
        .pl(left)
        .child(header)
        .child(scroller);

    let layer: Vec<El> = Vec::new();
    root(body, layer)
}

pub fn view(s: &State, cx: &mut Cx<State>, theme: &StudyTheme) -> El {
    let p = theme.palette;
    let [top, right, bottom, left] = cx.safe_area();

    let header = library_header(s, theme, true, true);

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
        .pb(bottom)
        .pl(left)
        .child(header);
    // The open-error banner sits above the scroll viewport so it stays visible at any depth.
    if s.library.open_error().is_some() {
        body = body.child(error_banner(s, theme));
    }
    let body = body.child(scroller);

    let layer: Vec<El> = Vec::new();
    root(body, layer)
}

impl LibraryRow {
    fn row_key(&self) -> String {
        match self {
            LibraryRow::Folder(folder) => format!("folder-row-{folder}"),
            LibraryRow::Note { folder, file } => format!("note-row-{folder}-{file}"),
            LibraryRow::FolderEmpty(folder) => format!("folder-empty-row-{folder}"),
        }
    }
}

fn row_view(s: &State, index: usize, theme: &StudyTheme) -> El {
    let row = s.library.rows()[index];
    match row {
        LibraryRow::Folder(folder) => {
            folder_header_row(&s.library.listing().folders[folder], theme)
        }
        LibraryRow::Note { folder, file } => file_row(s, folder, file, theme),
        LibraryRow::FolderEmpty(folder) => {
            folder_empty_row(&s.library.listing().folders[folder], theme)
        }
    }
}

fn folder_header_row(folder: &Folder, theme: &StudyTheme) -> El {
    let p = theme.palette;
    let header = row()
        .key(format!("folder-header-{}", folder.name))
        .role("heading")
        .level(2)
        .label(folder.name.clone())
        .w_full()
        .items_center()
        .justify_between()
        .child(
            row()
                .items_center()
                .gap(8.0)
                .child(icon(&ICON_FOLDER, 17.0).color(p.accent))
                .child(
                    text(folder.name.clone())
                        .font(TextStyle::new(13.0, 700.0).lh(18.0))
                        .color(p.ink),
                ),
        )
        .child(
            text(strings::folder_count(folder.files.len()))
                .font(TextStyle::new(11.5, 500.0).lh(16.0))
                .color(p.muted),
        );
    col().w_full().pt(14.0).pb(8.0).child(header)
}

fn file_row(s: &State, folder_index: usize, file_index: usize, theme: &StudyTheme) -> El {
    let p = theme.palette;
    let note = &s.library.listing().folders[folder_index].files[file_index];
    let current = s
        .session
        .doc()
        .is_some_and(|doc| doc.rel_path == note.rel_path);
    let date = note.modified.map(format_date);
    let meta = if current {
        strings::current_file_meta(note.size, date.as_deref(), s.session.status().label())
    } else {
        strings::file_meta(note.size, date.as_deref())
    };
    let rel_path = note.rel_path.clone();

    let mut card = row()
        .key(format!("file-card-{folder_index}-{file_index}"))
        .role("button")
        .label(note.name.clone())
        .checked(current)
        .focusable(true)
        .press_on_return()
        .w_full()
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
                .key(format!("file-check-{folder_index}-{file_index}"))
                .role("image")
                .label(strings::CURRENT_FILE)
                .size(22.0, 22.0)
                .center()
                .radius(999.0)
                .fill(p.accent)
                .child(icon(&ICON_CHECK, 13.0).color(p.on_accent)),
        );
    }

    col()
        .w_full()
        .pb(8.0)
        .child(card.on_press(move |s: &mut State| {
            s.open_note(&rel_path);
        }))
}

fn folder_empty_row(folder: &Folder, theme: &StudyTheme) -> El {
    let p = theme.palette;
    let (message, is_error) = match folder.error {
        Some(error) => (strings::folder_error(error), true),
        None => (strings::FOLDER_EMPTY.to_owned(), false),
    };
    let row = row()
        .key(format!("folder-empty-{}", folder.rel_dir))
        .role(if is_error { "alert" } else { "status" })
        .label(message.clone())
        .w_full()
        .px(14.0)
        .py(12.0)
        .fill(p.paper)
        .radius(14.0)
        .border(1.0, p.border)
        .child(
            text(message)
                .font(TextStyle::new(12.5, 400.0).lh(18.0))
                .color(p.muted)
                .wrap(),
        );
    col().w_full().pb(8.0).child(row)
}

fn empty_state(theme: &StudyTheme) -> El {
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
        Vec::new(),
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
            s.library.reload();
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

//! Theme editor draft state, validation, live sample colours and contrast warnings for custom
//! themes. The UI lives in `library.rs`; this module keeps pure text buffers and rules testable
//! without Rune views.

use rune::{Color, TextEdit};

use crate::strings;
use crate::theme::{
    self, CustomTheme, StudyPalette, ThemeCategory, ThemeNameError, ThemePreset, ThemeSyntaxPalette,
};

pub(crate) const PALETTE_FIELDS: usize = 13;
pub(crate) const SYNTAX_FIELDS: usize = 17;

fn text_edit(text: String) -> TextEdit {
    let mut edit = TextEdit::default();
    edit.replace_text(text.clone());
    edit.set_caret(text.len());
    edit
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum EditorMode {
    Blank,
    Copy,
    Edit { id: String },
}

pub(crate) struct ThemeEditorDraft {
    pub(crate) trigger: String,
    mode: EditorMode,
    pub(crate) category: ThemeCategory,
    name: TextEdit,
    palette: [TextEdit; PALETTE_FIELDS],
    syntax: [TextEdit; SYNTAX_FIELDS],
    base_palette: StudyPalette,
    base_syntax: ThemeSyntaxPalette,
    /// Auto-generated blank name tracked for category switches; user edits stop automatic renaming.
    auto_name: Option<String>,
    pub(crate) show_errors: bool,
}

#[derive(Clone, Debug)]
pub(crate) struct ThemeEditorErrors {
    pub(crate) name: Option<String>,
    pub(crate) palette: [Option<String>; PALETTE_FIELDS],
    pub(crate) syntax: [Option<String>; SYNTAX_FIELDS],
}

impl Default for ThemeEditorErrors {
    fn default() -> Self {
        Self {
            name: None,
            palette: std::array::from_fn(|_| None),
            syntax: std::array::from_fn(|_| None),
        }
    }
}

impl ThemeEditorErrors {
    pub(crate) fn has_errors(&self) -> bool {
        self.name.is_some()
            || self.palette.iter().any(Option::is_some)
            || self.syntax.iter().any(Option::is_some)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct ContrastWarnings {
    pub(crate) text: bool,
    pub(crate) border: bool,
}

impl ContrastWarnings {
    pub(crate) fn any(self) -> bool {
        self.text || self.border
    }
}

fn palette_fields(palette: StudyPalette) -> [TextEdit; PALETTE_FIELDS] {
    let colors = palette.token_colors();
    std::array::from_fn(|index| text_edit(theme::opaque_hex(colors[index])))
}

fn syntax_fields(syntax: ThemeSyntaxPalette) -> [TextEdit; SYNTAX_FIELDS] {
    let colors = syntax.colors();
    std::array::from_fn(|index| text_edit(theme::opaque_hex(colors[index])))
}

fn replace_edit(edit: &mut TextEdit, text: String) {
    edit.replace_text(text.clone());
    edit.set_caret(text.len());
}

impl ThemeEditorDraft {
    pub(crate) fn new_blank(
        category: ThemeCategory,
        existing: &[CustomTheme],
        trigger: String,
    ) -> Self {
        let name = theme::unique_theme_name(strings::THEME_DEFAULT_NAME, category, existing);
        let base_palette = StudyPalette::for_theme(category == ThemeCategory::Dark);
        let base_syntax = ThemePreset::study(category).syntax;
        Self {
            trigger,
            mode: EditorMode::Blank,
            category,
            name: text_edit(name.clone()),
            palette: palette_fields(base_palette),
            syntax: syntax_fields(base_syntax),
            base_palette,
            base_syntax,
            auto_name: Some(name),
            show_errors: false,
        }
    }

    pub(crate) fn copy(source: &ThemePreset, existing: &[CustomTheme], trigger: String) -> Self {
        let name = theme::unique_theme_name(&source.name, source.category, existing);
        Self {
            trigger,
            mode: EditorMode::Copy,
            category: source.category,
            name: text_edit(name),
            palette: palette_fields(source.palette),
            syntax: syntax_fields(source.syntax),
            base_palette: source.palette,
            base_syntax: source.syntax,
            auto_name: None,
            show_errors: false,
        }
    }

    pub(crate) fn edit(theme: &CustomTheme, trigger: String) -> Self {
        Self {
            trigger,
            mode: EditorMode::Edit {
                id: theme.id.clone(),
            },
            category: theme.category,
            name: text_edit(theme.name.clone()),
            palette: palette_fields(theme.palette),
            syntax: syntax_fields(theme.syntax),
            base_palette: theme.palette,
            base_syntax: theme.syntax,
            auto_name: None,
            show_errors: false,
        }
    }

    pub(crate) fn is_blank(&self) -> bool {
        self.mode == EditorMode::Blank
    }

    pub(crate) fn editing_id(&self) -> Option<&str> {
        match &self.mode {
            EditorMode::Edit { id } => Some(id),
            EditorMode::Blank | EditorMode::Copy => None,
        }
    }

    pub(crate) fn name_edit(&self) -> &TextEdit {
        &self.name
    }

    pub(crate) fn name_mut(&mut self) -> &mut TextEdit {
        &mut self.name
    }

    pub(crate) fn name_text(&self) -> &str {
        &self.name.text
    }

    pub(crate) fn palette_edit(&self, index: usize) -> &TextEdit {
        &self.palette[index]
    }

    pub(crate) fn palette_text(&self, index: usize) -> &str {
        &self.palette[index].text
    }

    pub(crate) fn palette_mut(&mut self, index: usize) -> &mut TextEdit {
        &mut self.palette[index]
    }

    pub(crate) fn syntax_edit(&self, index: usize) -> &TextEdit {
        &self.syntax[index]
    }

    pub(crate) fn syntax_text(&self, index: usize) -> &str {
        &self.syntax[index].text
    }

    pub(crate) fn syntax_mut(&mut self, index: usize) -> &mut TextEdit {
        &mut self.syntax[index]
    }

    fn palette_color(&self, index: usize) -> Color {
        theme::parse_opaque_hex(self.palette_text(index))
            .unwrap_or_else(|| self.base_palette.token_colors()[index])
    }

    fn syntax_color(&self, index: usize) -> Color {
        theme::parse_opaque_hex(self.syntax_text(index))
            .unwrap_or_else(|| self.base_syntax.colors()[index])
    }

    pub(crate) fn effective_palette(&self) -> StudyPalette {
        let colors = std::array::from_fn(|index| self.palette_color(index));
        StudyPalette::from_token_colors(colors)
    }

    pub(crate) fn effective_syntax(&self) -> ThemeSyntaxPalette {
        let colors = std::array::from_fn(|index| self.syntax_color(index));
        ThemeSyntaxPalette::from_colors(colors)
    }

    pub(crate) fn set_blank_category(&mut self, category: ThemeCategory, existing: &[CustomTheme]) {
        if self.mode != EditorMode::Blank || self.category == category {
            return;
        }
        let was_auto = self.auto_name.as_deref() == Some(self.name_text());
        self.category = category;
        self.base_palette = StudyPalette::for_theme(category == ThemeCategory::Dark);
        self.base_syntax = ThemePreset::study(category).syntax;
        self.reset_colors();
        if was_auto {
            let name = theme::unique_theme_name(strings::THEME_DEFAULT_NAME, category, existing);
            replace_edit(&mut self.name, name.clone());
            self.auto_name = Some(name);
        }
    }

    pub(crate) fn reset_colors(&mut self) {
        for index in 0..PALETTE_FIELDS {
            let color = self.base_palette.token_colors()[index];
            replace_edit(&mut self.palette[index], theme::opaque_hex(color));
        }
        for index in 0..SYNTAX_FIELDS {
            let color = self.base_syntax.colors()[index];
            replace_edit(&mut self.syntax[index], theme::opaque_hex(color));
        }
    }

    fn name_error(&self, existing: &[CustomTheme]) -> Option<String> {
        match theme::validate_custom_theme_name(
            self.name_text(),
            self.category,
            existing,
            self.editing_id(),
        ) {
            Ok(()) => None,
            Err(ThemeNameError::Empty) => Some(strings::THEME_NAME_EMPTY.to_owned()),
            Err(ThemeNameError::Untrimmed) => Some(strings::THEME_NAME_UNTRIMMED.to_owned()),
            Err(ThemeNameError::Control) => Some(strings::THEME_NAME_CONTROL.to_owned()),
            Err(ThemeNameError::TooLong) => Some(strings::THEME_NAME_TOO_LONG.to_owned()),
            Err(ThemeNameError::Duplicate) => Some(strings::THEME_NAME_DUPLICATE.to_owned()),
        }
    }

    fn color_error(raw: &str, label: &str) -> Option<String> {
        if raw.trim().is_empty() {
            Some(strings::theme_color_required(label))
        } else if theme::parse_opaque_hex(raw).is_none() {
            Some(strings::theme_color_invalid(label))
        } else {
            None
        }
    }

    pub(crate) fn validate(&self, existing: &[CustomTheme]) -> ThemeEditorErrors {
        ThemeEditorErrors {
            name: self.name_error(existing),
            palette: std::array::from_fn(|index| {
                Self::color_error(self.palette_text(index), strings::THEME_COLOR_LABELS[index])
            }),
            syntax: std::array::from_fn(|index| {
                Self::color_error(self.syntax_text(index), strings::THEME_SYNTAX_LABELS[index])
            }),
        }
    }

    pub(crate) fn build_theme(&self, existing: &[CustomTheme]) -> Option<CustomTheme> {
        if self.validate(existing).has_errors() {
            return None;
        }
        let id = match &self.mode {
            EditorMode::Edit { id } => id.clone(),
            EditorMode::Blank | EditorMode::Copy => theme::next_custom_theme_id(existing),
        };
        Some(CustomTheme::new(
            id,
            self.name_text().to_owned(),
            self.category,
            self.effective_palette(),
            self.effective_syntax(),
        ))
    }

    pub(crate) fn contrast_warnings(&self) -> ContrastWarnings {
        let palette = self.effective_palette();
        let syntax = self.effective_syntax();
        let ratio = |foreground: Color, background: Color| {
            let (foreground_lum, background_lum) = (foreground.luminance(), background.luminance());
            (foreground_lum.max(background_lum) + 0.05)
                / (foreground_lum.min(background_lum) + 0.05)
        };
        let text_ok = |foreground: Color, background: Color, minimum: f32| {
            ratio(foreground, background) + 1e-4 >= minimum
        };
        let mut text = false;
        for (foreground, minimum) in [
            (palette.ink, 4.5),
            (palette.muted, 3.0),
            (palette.accent, 4.5),
        ] {
            for background in [palette.paper, palette.canvas, palette.accent_surface] {
                text |= !text_ok(foreground, background, minimum);
            }
        }
        text |= !text_ok(palette.on_accent, palette.accent, 4.5);
        for background in [
            palette.code_bg,
            palette.code_highlight,
            palette.diff_removed,
        ] {
            text |= !text_ok(palette.code_ink, background, 4.5);
        }
        text |= !text_ok(palette.code_muted, palette.code_bg, 3.0);
        for color in syntax.colors() {
            text |= !text_ok(color, palette.code_bg, 4.5);
        }
        let border = !text_ok(palette.border, palette.paper, 1.2);
        ContrastWarnings { text, border }
    }
}

#[derive(Default)]
pub(crate) struct ThemeEditorSession {
    draft: Option<ThemeEditorDraft>,
    delete_confirm: Option<String>,
}

impl std::fmt::Debug for ThemeEditorSession {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ThemeEditorSession")
            .field("has_draft", &self.draft.is_some())
            .field("delete_confirm", &self.delete_confirm)
            .finish()
    }
}

impl ThemeEditorSession {
    pub(crate) fn draft(&self) -> Option<&ThemeEditorDraft> {
        self.draft.as_ref()
    }

    pub(crate) fn draft_mut(&mut self) -> Option<&mut ThemeEditorDraft> {
        self.draft.as_mut()
    }

    pub(crate) fn open(&mut self, draft: ThemeEditorDraft) {
        self.delete_confirm = None;
        self.draft = Some(draft);
    }

    pub(crate) fn close_editor(&mut self) {
        self.draft = None;
    }

    pub(crate) fn open_delete_confirm(&mut self, id: String) {
        self.draft = None;
        self.delete_confirm = Some(id);
    }

    pub(crate) fn clear(&mut self) {
        self.draft = None;
        self.delete_confirm = None;
    }

    pub(crate) fn delete_confirm(&self) -> Option<&str> {
        self.delete_confirm.as_deref()
    }

    pub(crate) fn cancel_delete(&mut self) {
        self.delete_confirm = None;
    }

    pub(crate) fn take_delete_confirm(&mut self) -> Option<String> {
        self.delete_confirm.take()
    }
}

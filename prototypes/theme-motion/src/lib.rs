//! Disposable ticket-01 gate prototype: themed title decorations and document-edge
//! particle motion on Rune's native element/motion pipeline.
//!
//! This crate intentionally lives outside the production package and is not linked by
//! AMarkdown. It exists to obtain empirical evidence for:
//! - renderer-owned loop/keyframe pacing (`LoopSpec` / `Sequence`)
//! - SVG/WebP asset decoding and memory (`ImageCache` / `Pixels`)
//! - reduced-motion, typing (1.5 s resume), background and large-file gating
//! - real CPU/memory cost of representative scenes

use std::sync::Arc;

use rune::color::hex;
use rune::{
    App, AppSpec, Beat, Color, Cx, Easing, El, Image, ImageCache, Ime, Key, KeyEvent, LoopSpec,
    Pixels, Sequence, SurfaceFit, TextEdit, TextStyle, Tx, WakeKey, col, el, row, text,
};
use rune_kit::{Kit, TextArea};

pub const WINDOW: (f32, f32) = (390.0, 844.0);
pub const PAPER_W: f32 = 350.0;
pub const PAPER_H: f32 = 640.0;

/// Large-file gate thresholds from the spec.
pub const LARGE_FILE_BYTES: usize = 64 * 1024;
pub const LARGE_FILE_CHARS: usize = 30_000;
/// Pause-while-typing resume delay from the spec.
pub const TYPING_RESUME_SECS: f64 = 1.5;
const TYPING_WAKE: WakeKey = WakeKey::new(0x7468_656d_6501);

/// Prototype-only sampling rate. The bench binary overrides this to compare 30/60 Hz.
pub const DEFAULT_MOTION_FPS: f32 = 30.0;

pub const TITLE_PETALS: usize = 7;
pub const AIR_PETALS: usize = 24;
pub const TITLE_HAZE: usize = 2;
pub const AIR_HAZE: usize = 4;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MotionIntensity {
    Gentle,
    Full,
    Off,
}

impl MotionIntensity {
    pub fn as_str(self) -> &'static str {
        match self {
            MotionIntensity::Gentle => "gentle",
            MotionIntensity::Full => "full",
            MotionIntensity::Off => "off",
        }
    }
    pub fn from_stored(value: Option<&str>) -> Self {
        match value {
            Some("full") => MotionIntensity::Full,
            Some("off") => MotionIntensity::Off,
            Some("gentle") => MotionIntensity::Gentle,
            _ => MotionIntensity::Gentle,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MotionSettings {
    pub intensity: MotionIntensity,
    pub respect_reduced_motion: bool,
    pub pause_while_typing: bool,
    pub pause_in_background: bool,
    pub disable_large_files: bool,
}

impl Default for MotionSettings {
    fn default() -> Self {
        Self {
            intensity: MotionIntensity::Gentle,
            respect_reduced_motion: true,
            pause_while_typing: true,
            pause_in_background: true,
            disable_large_files: true,
        }
    }
}

impl MotionSettings {
    /// Missing or malformed stored values fall back to Gentle with all four protections on.
    pub fn from_stored(
        intensity: Option<&str>,
        respect_reduced_motion: Option<bool>,
        pause_while_typing: Option<bool>,
        pause_in_background: Option<bool>,
        disable_large_files: Option<bool>,
    ) -> Self {
        Self {
            intensity: MotionIntensity::from_stored(intensity),
            respect_reduced_motion: respect_reduced_motion.unwrap_or(true),
            pause_while_typing: pause_while_typing.unwrap_or(true),
            pause_in_background: pause_in_background.unwrap_or(true),
            disable_large_files: disable_large_files.unwrap_or(true),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Surface {
    Preview,
    SourceEditor,
    Settings,
}

/// What the motion layer should do for the current frame/state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MotionPlan {
    /// No animated elements mounted; static artwork only (Off / reduced motion / large file /
    /// non-rendered surface).
    Static,
    /// Animated elements stay mounted at their current phase, but the layer clock is frozen
    /// (`El::time_scale(0.0)`) while typing or in the background.
    Frozen { full: bool },
    /// Animated elements run.
    Active { full: bool },
}

impl MotionPlan {
    pub fn active(self) -> bool {
        matches!(self, MotionPlan::Active { .. })
    }
    pub fn mounted(self) -> bool {
        !matches!(self, MotionPlan::Static)
    }
}

pub fn is_large_document(bytes: usize, chars: usize) -> bool {
    bytes >= LARGE_FILE_BYTES || chars >= LARGE_FILE_CHARS
}

pub struct State {
    pub settings: MotionSettings,
    pub surface: Surface,
    pub doc_source: String,
    pub doc_bytes: usize,
    pub doc_chars: usize,
    pub editor: TextEdit,
    /// True from the first edit until the 1.5 s deadline passes.
    pub typing_paused: bool,
    pub typing_deadline: Option<f64>,
    pub visible: bool,
    pub focused: bool,
    /// Prototype-only scene/snapshot convenience; production tests drive `set_system_reduced_motion`.
    pub simulate_reduced_motion: bool,
    /// Bench-only overrides (None = use theme defaults).
    pub bench_air_particles: Option<usize>,
    pub bench_fps: Option<f32>,
    pub title_pixels: Option<Pixels>,
    _title_image: Option<Image>,
    pub kit: Kit,
}

impl Default for State {
    fn default() -> Self {
        let cache = ImageCache::new(Arc::new(|| {}));
        let image = cache.load(include_bytes!("../assets/title-branch.svg").to_vec());
        let decoded = image.wait().is_ok();
        let title_pixels = decoded.then(|| image.pixels().clone());
        let mut editor = TextEdit::default();
        editor.text = "Type in this draft to pause the decoration.".to_owned();
        editor.anchor = editor.text.len();
        editor.focus = editor.text.len();
        let mut state = Self {
            settings: MotionSettings::default(),
            surface: Surface::Preview,
            doc_source: String::new(),
            doc_bytes: 0,
            doc_chars: 0,
            editor,
            typing_paused: false,
            typing_deadline: None,
            visible: true,
            focused: true,
            simulate_reduced_motion: false,
            bench_air_particles: None,
            bench_fps: None,
            title_pixels: title_pixels.clone(),
            _title_image: decoded.then_some(image),
            kit: Kit::neutral(false),
        };
        state.set_document(sample_document());
        state
    }
}

pub fn sample_document() -> String {
    let mut s = String::from(
        "# Sakura Breeze\n\nA quiet paper card with header ornament and drifting petals. \
         The prototype renders native Rune elements and loops only on the preview surface.\n\n",
    );
    for i in 0..8 {
        s.push_str(&format!(
            "Paragraph {i}: theme motion should stay light, pause while typing, stop in the background, \
             honour reduced motion, and disappear for large files.\n\n"
        ));
    }
    s
}

impl State {
    pub fn set_document(&mut self, source: impl Into<String>) {
        self.doc_source = source.into();
        self.doc_bytes = self.doc_source.len();
        self.doc_chars = self.doc_source.chars().count();
    }

    pub fn large_document(&self) -> bool {
        is_large_document(self.doc_bytes, self.doc_chars)
    }

    pub fn effective_reduced_motion(&self, system_reduced_motion: bool) -> bool {
        self.settings.respect_reduced_motion
            && (system_reduced_motion || self.simulate_reduced_motion)
    }

    pub fn motion_plan(&self, system_reduced_motion: bool) -> MotionPlan {
        if self.surface != Surface::Preview || self.settings.intensity == MotionIntensity::Off {
            return MotionPlan::Static;
        }
        if self.settings.disable_large_files && self.large_document() {
            return MotionPlan::Static;
        }
        if self.effective_reduced_motion(system_reduced_motion) {
            return MotionPlan::Static;
        }
        let full = self.settings.intensity == MotionIntensity::Full;
        if self.settings.pause_in_background && (!self.visible || !self.focused) {
            return MotionPlan::Frozen { full };
        }
        if self.settings.pause_while_typing && self.typing_paused {
            return MotionPlan::Frozen { full };
        }
        MotionPlan::Active { full }
    }

    /// Called by the editor change handler (preview instant-editor stand-in or source editor).
    pub fn note_typing(&mut self, tx: &mut Tx) {
        if !self.settings.pause_while_typing {
            return;
        }
        let due = tx.clock() + TYPING_RESUME_SECS;
        self.typing_paused = true;
        self.typing_deadline = Some(due);
        tx.wake_at_key(TYPING_WAKE, due);
    }

    pub fn set_surface(&mut self, surface: Surface) {
        self.surface = surface;
    }

    pub fn back_to_preview(&mut self) {
        self.surface = Surface::Preview;
    }
}

/// Per-frame poll hook: ends the typing pause at its deadline and keeps the keyed wake armed
/// while a deadline is pending. Headless frames wake `poll` at the deadline automatically.
pub fn poll(s: &mut State, t: f64, tx: &mut Tx) -> bool {
    let mut changed = false;
    if let Some(due) = s.typing_deadline {
        if !s.typing_paused {
            s.typing_deadline = None;
            changed = true;
        } else if t + 1e-9 >= due {
            s.typing_paused = false;
            s.typing_deadline = None;
            changed = true;
        } else {
            tx.wake_at_key(TYPING_WAKE, due);
        }
    }
    // Animated-image transport path (bench uses it with generated WebP/GIF assets): pause
    // whenever the same policy says no motion should run.
    let pause_images = s.surface != Surface::Preview
        || s.settings.intensity == MotionIntensity::Off
        || (s.settings.disable_large_files && s.large_document())
        || (s.settings.pause_in_background && (!s.visible || !s.focused))
        || (s.settings.pause_while_typing && s.typing_paused);
    tx.set_animated_images_paused(pause_images);
    changed
}

/// App-level IME hook: composition/commit counts as typing for the pause timer.
fn on_ime(s: &mut State, _ime: &Ime, tx: &mut Tx) -> bool {
    s.note_typing(tx);
    false
}

/// App-level unhandled-key fallback so key input still pauses motion when no editor owns focus.
fn on_key(s: &mut State, ev: &KeyEvent, tx: &mut Tx) -> bool {
    if matches!(ev.key, Key::Text(_)) {
        s.note_typing(tx);
    }
    false
}

fn life_focus(s: &mut State, focused: bool, _tx: &mut Tx) {
    s.focused = focused;
}

fn life_visibility(s: &mut State, visible: bool, _tx: &mut Tx) {
    s.visible = visible;
}

pub fn app_spec() -> AppSpec<State> {
    AppSpec {
        scenes: &[
            ("gentle", |s: &mut State| {
                s.settings.intensity = MotionIntensity::Gentle;
                s.simulate_reduced_motion = false;
                s.visible = true;
                s.focused = true;
                s.typing_paused = false;
                s.typing_deadline = None;
                s.surface = Surface::Preview;
                s.set_document(sample_document());
            }),
            ("full", |s: &mut State| {
                s.settings.intensity = MotionIntensity::Full;
                s.simulate_reduced_motion = false;
                s.visible = true;
                s.focused = true;
                s.typing_paused = false;
                s.typing_deadline = None;
                s.surface = Surface::Preview;
                s.set_document(sample_document());
            }),
            ("off", |s: &mut State| {
                s.settings.intensity = MotionIntensity::Off;
                s.simulate_reduced_motion = false;
                s.surface = Surface::Preview;
            }),
            ("reduced", |s: &mut State| {
                s.settings.intensity = MotionIntensity::Full;
                s.simulate_reduced_motion = true;
                s.settings.respect_reduced_motion = true;
                s.surface = Surface::Preview;
            }),
            ("reduced-unprotected", |s: &mut State| {
                s.settings.intensity = MotionIntensity::Full;
                s.simulate_reduced_motion = true;
                s.settings.respect_reduced_motion = false;
                s.surface = Surface::Preview;
            }),
            ("typing", |s: &mut State| {
                s.settings.intensity = MotionIntensity::Full;
                s.simulate_reduced_motion = false;
                s.settings.pause_while_typing = true;
                s.typing_paused = true;
                s.typing_deadline = None;
                s.surface = Surface::Preview;
            }),
            ("background", |s: &mut State| {
                s.settings.intensity = MotionIntensity::Full;
                s.simulate_reduced_motion = false;
                s.settings.pause_in_background = true;
                s.visible = false;
                s.surface = Surface::Preview;
            }),
            ("large", |s: &mut State| {
                s.settings.intensity = MotionIntensity::Full;
                s.simulate_reduced_motion = false;
                s.set_document("a".repeat(LARGE_FILE_BYTES));
                s.surface = Surface::Preview;
            }),
            ("source", |s: &mut State| {
                s.settings.intensity = MotionIntensity::Full;
                s.simulate_reduced_motion = false;
                s.surface = Surface::SourceEditor;
            }),
            ("settings", |s: &mut State| {
                s.surface = Surface::Settings;
            }),
        ],
        ..AppSpec::new("Theme Motion Prototype", WINDOW, State::default, view)
    }
}

pub fn app() -> App<State> {
    let mut spec = app_spec();
    spec.poll = Some(poll);
    spec.on_key = Some(on_key);
    App::new(spec)
        .on_focus(life_focus)
        .on_visibility(life_visibility)
        .on_ime(on_ime)
}

// ---------------------------------------------------------------------------------------------
// View
// ---------------------------------------------------------------------------------------------

fn c(hex_color: &str) -> Color {
    hex(hex_color).expect("prototype palette colour")
}

fn small_button(
    key: &'static str,
    label: &'static str,
    selected: bool,
    action: impl Fn(&mut State) + 'static,
) -> El {
    let bg = if selected { c("#3f6b55") } else { c("#eef1ea") };
    let fg = if selected { c("#ffffff") } else { c("#33463b") };
    row()
        .key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .press_on_return()
        .px(9.0)
        .py(5.0)
        .radius(8.0)
        .fill(bg)
        .border(1.0, c("#cfd8cc"))
        .items_center()
        .child(
            text(label)
                .font(TextStyle::new(12.0, 600.0).lh(15.0))
                .color(fg),
        )
        .on_press(move |s: &mut State, _tx: &mut Tx| action(s))
}

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let system_reduced = cx.system_reduced_motion() || s.simulate_reduced_motion;
    let effective_reduced = s.settings.respect_reduced_motion && system_reduced;
    cx.reduced_motion(effective_reduced);
    let plan = s.motion_plan(system_reduced);
    let fps = s.bench_fps.unwrap_or(DEFAULT_MOTION_FPS);

    let top_bar = row()
        .key("topbar")
        .absolute(0.0, 0.0)
        .w_full()
        .h(46.0)
        .px(12.0)
        .items_center()
        .gap(6.0)
        .fill(c("#f4f1e8"))
        .child(
            text("Theme motion gate")
                .key("app-title")
                .font(TextStyle::new(14.0, 700.0).lh(18.0))
                .color(c("#24352c"))
                .grow(1.0),
        )
        .child(small_button(
            "nav-preview",
            "Preview",
            s.surface == Surface::Preview,
            |s| s.set_surface(Surface::Preview),
        ))
        .child(small_button(
            "nav-source",
            "Source",
            s.surface == Surface::SourceEditor,
            |s| s.set_surface(Surface::SourceEditor),
        ))
        .child(small_button(
            "nav-settings",
            "Settings",
            s.surface == Surface::Settings,
            |s| s.set_surface(Surface::Settings),
        ));

    let body = match s.surface {
        Surface::Preview => preview_surface(s, plan, fps),
        Surface::SourceEditor => source_surface(s),
        Surface::Settings => settings_surface(s),
    };

    el().key("root")
        .size(WINDOW.0, WINDOW.1)
        .fill(c("#f4f1e8"))
        .child(body)
        .child(top_bar)
}

fn motion_status(s: &State, plan: MotionPlan, fps: f32) -> String {
    let kind = match plan {
        MotionPlan::Static => {
            if s.surface != Surface::Preview {
                "static (not rendered preview)"
            } else if s.settings.intensity == MotionIntensity::Off {
                "static (Off)"
            } else if s.settings.disable_large_files && s.large_document() {
                "static (large file)"
            } else {
                "static (reduced motion)"
            }
        }
        MotionPlan::Frozen { .. } => "paused (frozen)",
        MotionPlan::Active { .. } => "running",
    };
    format!(
        "Theme motion: {} · intensity {} · {:.0} fps",
        kind,
        s.settings.intensity.as_str(),
        fps
    )
}

fn preview_surface(s: &State, plan: MotionPlan, fps: f32) -> El {
    let paper = c("#fffdf8");
    let ink = c("#24352c");
    let muted = c("#6f7d72");
    let accent = c("#3f6b55");
    let border = c("#d9dfd6");

    let head = text("Sakura Breeze")
        .key("preview-heading")
        .absolute(24.0, 78.0)
        .font(TextStyle::new(27.0, 700.0).lh(32.0))
        .color(ink);
    let eyebrow = text("FEATURED THEME · PROTOTYPE")
        .key("preview-eyebrow")
        .absolute(24.0, 60.0)
        .font(TextStyle::new(10.0, 700.0).lh(13.0))
        .color(accent);
    let body = text("Gentle decorates the heading. Full adds edge effects. Off is static.")
        .key("preview-body")
        .absolute(24.0, 124.0)
        .w(302.0)
        .font(TextStyle::new(13.0, 400.0).lh(19.0))
        .color(ink);

    let typing_area = TextArea::new(&s.editor)
        .label("Typing pause probe")
        .rows(3)
        .plain()
        .width(Some(302.0))
        .on_edit(|s: &mut State| &mut s.editor)
        .on_change(|s: &mut State, tx: &mut Tx| s.note_typing(tx))
        .build(&s.kit)
        .key("typing-probe")
        .absolute(24.0, 208.0);

    let mut paper_el = el()
        .key("preview-surface")
        .absolute(20.0, 56.0)
        .size(PAPER_W, PAPER_H)
        .fill(paper)
        .border(1.0, border)
        .radius(14.0)
        .clip_rounded(14.0);

    if plan.mounted() {
        let full = matches!(
            plan,
            MotionPlan::Active { full: true } | MotionPlan::Frozen { full: true }
        );
        let paused = matches!(plan, MotionPlan::Frozen { .. });
        let air_override = s.bench_air_particles;
        let layer = build_motion_layer(full, fps, air_override, paused, s.settings.intensity);
        paper_el = paper_el.child(layer);
    }

    if let Some(pixels) = &s.title_pixels {
        paper_el = paper_el.child(
            el().key("title-ornament")
                .absolute(48.0, 12.0)
                .size(254.0, 62.0)
                .pixels_fit(pixels, SurfaceFit::Fit),
        );
    } else {
        paper_el = paper_el.child(
            text("Title artwork failed to decode")
                .key("title-ornament-fallback")
                .absolute(24.0, 24.0)
                .font(TextStyle::new(12.0, 500.0).lh(16.0))
                .color(muted),
        );
    }

    paper_el = paper_el
        .child(eyebrow)
        .child(head)
        .child(body)
        .child(typing_area);

    for i in 0..5 {
        let y = 300.0 + i as f32 * 52.0;
        paper_el = paper_el.child(
            text(format!("Paragraph {} - rendered preview surface.", i + 1))
                .key(format!("body-line-{i}"))
                .absolute(24.0, y)
                .w(302.0)
                .font(TextStyle::new(13.0, 400.0).lh(19.0))
                .color(muted),
        );
    }

    paper_el = paper_el.child(
        text(motion_status(s, plan, fps))
            .key("motion-status")
            .absolute(24.0, 594.0)
            .w(302.0)
            .font(TextStyle::new(11.0, 600.0).lh(14.0))
            .color(accent),
    );

    // Motion controls below the preview card (preview-surface itself is the real gate).
    let controls = row()
        .key("motion-controls")
        .absolute(20.0, 708.0)
        .w(PAPER_W)
        .gap(6.0)
        .items_center()
        .child(small_button(
            "intensity-gentle",
            "Gentle",
            s.settings.intensity == MotionIntensity::Gentle,
            |s| s.settings.intensity = MotionIntensity::Gentle,
        ))
        .child(small_button(
            "intensity-full",
            "Full",
            s.settings.intensity == MotionIntensity::Full,
            |s| s.settings.intensity = MotionIntensity::Full,
        ))
        .child(small_button(
            "intensity-off",
            "Off",
            s.settings.intensity == MotionIntensity::Off,
            |s| s.settings.intensity = MotionIntensity::Off,
        ));

    let notice = text("Rendered preview only · source/settings have no motion")
        .key("preview-note")
        .absolute(20.0, 754.0)
        .w(PAPER_W)
        .font(TextStyle::new(11.0, 400.0).lh(15.0))
        .color(muted);

    el().key("preview-screen")
        .size(WINDOW.0, WINDOW.1)
        .child(paper_el)
        .child(controls)
        .child(notice)
}

fn source_surface(s: &State) -> El {
    let panel = col()
        .key("source-surface")
        .absolute(20.0, 56.0)
        .size(PAPER_W, 640.0)
        .px(16.0)
        .pt(14.0)
        .gap(10.0)
        .fill(c("#fffdf8"))
        .border(1.0, c("#d9dfd6"))
        .radius(14.0)
        .clip_rounded(14.0)
        .child(
            text("Source editor")
                .key("source-title")
                .font(TextStyle::new(18.0, 700.0).lh(22.0))
                .color(c("#24352c")),
        )
        .child(
            text("Theme motion is never mounted on the source editor.")
                .key("source-note")
                .font(TextStyle::new(12.0, 400.0).lh(17.0))
                .color(c("#6f7d72")),
        )
        .child(
            TextArea::new(&s.editor)
                .label("Source editor probe")
                .rows(8)
                .plain()
                .width(Some(302.0))
                .on_edit(|s: &mut State| &mut s.editor)
                .on_change(|s: &mut State, tx: &mut Tx| s.note_typing(tx))
                .build(&s.kit)
                .key("source-probe"),
        );

    el().key("source-screen")
        .size(WINDOW.0, WINDOW.1)
        .child(panel)
}

fn settings_surface(s: &State) -> El {
    let row_toggle = |key: &'static str,
                      label: &'static str,
                      current: bool,
                      set: fn(&mut MotionSettings, bool)| {
        let state = s.settings;
        small_button(key, label, current, move |s: &mut State| {
            let mut next = state;
            set(&mut next, !current);
            s.settings = next;
        })
    };
    let card = col()
        .key("settings-surface")
        .absolute(20.0, 56.0)
        .size(PAPER_W, 640.0)
        .px(16.0)
        .pt(14.0)
        .gap(10.0)
        .fill(c("#fffdf8"))
        .border(1.0, c("#d9dfd6"))
        .radius(14.0)
        .clip_rounded(14.0)
        .child(
            text("Theme motion settings")
                .key("settings-title")
                .font(TextStyle::new(18.0, 700.0).lh(22.0))
                .color(c("#24352c")),
        )
        .child(
            text(format!(
                "Intensity: {} · reduced-motion {} · typing {} · background {} · large files {}",
                s.settings.intensity.as_str(),
                on_off(s.settings.respect_reduced_motion),
                on_off(s.settings.pause_while_typing),
                on_off(s.settings.pause_in_background),
                on_off(s.settings.disable_large_files),
            ))
            .key("settings-summary")
            .w(302.0)
            .font(TextStyle::new(12.0, 400.0).lh(17.0))
            .color(c("#6f7d72")),
        )
        .child(row_toggle(
            "toggle-reduced",
            "Respect system reduced motion",
            s.settings.respect_reduced_motion,
            |m, v| m.respect_reduced_motion = v,
        ))
        .child(row_toggle(
            "toggle-typing",
            "Pause while typing",
            s.settings.pause_while_typing,
            |m, v| m.pause_while_typing = v,
        ))
        .child(row_toggle(
            "toggle-background",
            "Pause in background",
            s.settings.pause_in_background,
            |m, v| m.pause_in_background = v,
        ))
        .child(row_toggle(
            "toggle-large",
            "Disable for large files",
            s.settings.disable_large_files,
            |m, v| m.disable_large_files = v,
        ))
        .child(
            text("Motion only renders on the preview surface; thumbnails/static exports stay static.")
                .key("settings-note")
                .w(302.0)
                .font(TextStyle::new(12.0, 400.0).lh(17.0))
                .color(c("#6f7d72")),
        );

    el().key("settings-screen")
        .size(WINDOW.0, WINDOW.1)
        .child(card)
}

fn on_off(v: bool) -> &'static str {
    if v { "on" } else { "off" }
}

// ---------------------------------------------------------------------------------------------
// Motion layer (title decorations + optional document-edge particles)
// ---------------------------------------------------------------------------------------------

const PETAL_KEYS: [&[Beat]; 4] = [
    &[
        Beat::new(0.0)
            .opacity(0.0)
            .scale(0.75)
            .translate(0.0, -12.0)
            .rotate(0.0),
        Beat::new(2.2)
            .opacity(0.85)
            .scale(1.0)
            .translate(-8.0, 34.0)
            .rotate(0.9)
            .easing(Easing::EASE_IN_OUT),
        Beat::new(4.6)
            .opacity(0.0)
            .scale(0.82)
            .translate(-20.0, 84.0)
            .rotate(1.9),
    ],
    &[
        Beat::new(0.0)
            .opacity(0.0)
            .scale(0.7)
            .translate(0.0, -10.0)
            .rotate(0.0),
        Beat::new(2.6)
            .opacity(0.75)
            .scale(0.95)
            .translate(9.0, 40.0)
            .rotate(-0.8)
            .easing(Easing::EASE_IN_OUT),
        Beat::new(5.2)
            .opacity(0.0)
            .scale(0.78)
            .translate(18.0, 92.0)
            .rotate(-1.8),
    ],
    &[
        Beat::new(0.0)
            .opacity(0.0)
            .scale(0.8)
            .translate(0.0, -8.0)
            .rotate(0.0),
        Beat::new(3.0)
            .opacity(0.9)
            .scale(1.05)
            .translate(-5.0, 46.0)
            .rotate(1.2)
            .easing(Easing::EASE_IN_OUT),
        Beat::new(6.0)
            .opacity(0.0)
            .scale(0.85)
            .translate(-12.0, 104.0)
            .rotate(2.4),
    ],
    &[
        Beat::new(0.0)
            .opacity(0.0)
            .scale(0.72)
            .translate(0.0, -14.0)
            .rotate(0.0),
        Beat::new(2.4)
            .opacity(0.8)
            .scale(1.0)
            .translate(12.0, 30.0)
            .rotate(0.6)
            .easing(Easing::EASE_IN_OUT),
        Beat::new(4.8)
            .opacity(0.0)
            .scale(0.8)
            .translate(22.0, 76.0)
            .rotate(-1.2),
    ],
];

fn petal_spec(index: usize, fps: f32) -> LoopSpec {
    let seq = Sequence::new(PETAL_KEYS[index % PETAL_KEYS.len()])
        .delay((index % 7) as f64 * 0.47)
        .repeating()
        .fps(fps);
    LoopSpec::sequence(seq)
}

fn haze_spec(index: usize, fps: f32) -> LoopSpec {
    let period = 4.5 + (index % 5) as f64 * 0.9;
    let delay = (index % 4) as f64 * 0.6;
    LoopSpec::opacity(period, delay, 0.10, 0.42).fps(fps)
}

/// Builds the decorative overlay, `PAPER_W × PAPER_H`, positioned absolutely inside the paper
/// card. When `paused`, the whole subtree is frozen via `El::time_scale(0.0)`: loops hold their
/// exact phase and the runtime schedules no animation frames for it.
pub fn build_motion_layer(
    full: bool,
    fps: f32,
    air_override: Option<usize>,
    paused: bool,
    intensity: MotionIntensity,
) -> El {
    let mut layer = el()
        .key("motion-layer")
        .a11y_hidden()
        .absolute(0.0, 0.0)
        .size(PAPER_W, PAPER_H)
        .time_scale(if paused { 0.0 } else { 1.0 });

    // Soft haze blobs behind the header text (title decoration).
    for i in 0..TITLE_HAZE {
        let x = 84.0 + i as f32 * 150.0;
        let y = 16.0 + i as f32 * 30.0;
        layer = layer.child(
            el().key(format!("haze-{i}"))
                .absolute(x, y)
                .size(128.0, 96.0)
                .radius(48.0)
                .fill(c("#f6d8de"))
                .opacity(0.18)
                .looping(haze_spec(i, fps)),
        );
    }

    // Orbiting moon/satellite: rotation loop on the parent, counter-faded dot child.
    layer = layer.child(
        el().key("moon-orbit")
            .absolute(222.0, 16.0)
            .size(108.0, 108.0)
            .radius(54.0)
            .looping(LoopSpec::rotation(14.0).fps(fps))
            .child(
                el().key("moon-dot")
                    .absolute(48.0, 0.0)
                    .size(11.0, 11.0)
                    .radius(5.5)
                    .fill(c("#dfb968"))
                    .opacity(0.9)
                    .looping(haze_spec(0, fps)),
            ),
    );

    // Gentle title decoration: drifting petals around the heading ornament.
    for i in 0..TITLE_PETALS {
        let x = 54.0 + (i as f32 * 37.0) % 248.0;
        let y = 24.0 + (i as f32 * 17.0) % 74.0;
        let fill = if i % 2 == 0 {
            c("#e7a9ba")
        } else {
            c("#f3c6d1")
        };
        layer = layer.child(
            el().key(format!("petal-{i}"))
                .absolute(x, y)
                .size(7.0, 11.0)
                .radius(5.0)
                .fill(fill)
                .opacity(0.78)
                .origin(0.5, 0.5)
                .looping(petal_spec(i, fps)),
        );
    }

    if full {
        // Full adds edge-of-document motion: petals hug the left and right margins.
        let air = air_override.unwrap_or(AIR_PETALS);
        for i in 0..air {
            let left_side = i % 2 == 0;
            let x = if left_side {
                3.0 + (i % 3) as f32 * 3.0
            } else {
                330.0 + (i % 3) as f32 * 3.0
            };
            let y = 108.0 + ((i as f32 * 29.0) % 470.0);
            let fill = if i % 3 == 0 {
                c("#e7a9ba")
            } else if i % 3 == 1 {
                c("#f3c6d1")
            } else {
                c("#dfb968")
            };
            layer = layer.child(
                el().key(format!("air-{i}"))
                    .absolute(x, y)
                    .size(6.0, 10.0)
                    .radius(4.5)
                    .fill(fill)
                    .opacity(0.72)
                    .origin(0.5, 0.5)
                    .looping(petal_spec(i + 1, fps)),
            );
        }
        for i in 0..AIR_HAZE {
            let y = 150.0 + i as f32 * 108.0;
            let x = if i % 2 == 0 { 0.0 } else { 286.0 };
            layer = layer.child(
                el().key(format!("air-haze-{i}"))
                    .absolute(x, y)
                    .size(64.0, 120.0)
                    .radius(32.0)
                    .fill(c("#e8dcc8"))
                    .opacity(0.16)
                    .looping(haze_spec(i + 2, fps)),
            );
        }
    }

    let _ = intensity;
    layer
}

// ---------------------------------------------------------------------------------------------
// Asset helper shared with the bench binary
// ---------------------------------------------------------------------------------------------

pub struct AssetReport {
    pub bytes: usize,
    pub decode_ms: f64,
    pub dimensions: Option<[u32; 2]>,
    pub intrinsic: Option<[f32; 2]>,
    pub decoded_bytes: usize,
    pub animated: bool,
    pub image: Image,
    pub pixels: Pixels,
}

pub fn decode_asset(bytes: Vec<u8>) -> AssetReport {
    let len = bytes.len();
    let cache = ImageCache::new(Arc::new(|| {}));
    let image = cache.load(bytes);
    let t0 = std::time::Instant::now();
    let result = image.wait();
    let decode_ms = t0.elapsed().as_secs_f64() * 1000.0;
    let dimensions = result.ok();
    let decoded_bytes = image.decoded_bytes();
    let intrinsic = image.intrinsic_size();
    let animated = image.is_animated();
    let pixels = image.pixels().clone();
    AssetReport {
        bytes: len,
        decode_ms,
        dimensions,
        intrinsic,
        decoded_bytes,
        animated,
        image,
        pixels,
    }
}

//! Native lightweight theme motion runtime: motion policy, cached document-size gating,
//! typing-pause/lifecycle bookkeeping, the self-authored ornament asset cache and the
//! renderer-driven decorative layer.
//!
//! Motion is renderer-owned: every animated element carries a Rune [`LoopSpec`] paced at 30 fps,
//! so the runtime advances poses and wakes without app-side per-frame layout work. Pausing uses
//! [`El::time_scale`] on the motion subtree only; static artwork stays outside that subtree.

use std::cell::RefCell;
use std::sync::Arc;

use rune::{
    Beat, Easing, El, Image, ImageCache, LoopSpec, Pixels, Sequence, SurfaceFit, Tx, WakeKey, el,
};

use crate::settings::{
    MOTION_LARGE_FILE_BYTES, MOTION_LARGE_FILE_CHARS, MOTION_TYPING_PAUSE_SECONDS,
    ThemeMotionIntensity, ThemeMotionSettings,
};
use crate::theme::{StudyPalette, StudyTheme, ThemeFeaturedMotion, ThemeOrnament};

/// Pacing for every decorative loop (30 fps keeps CPU cost low; measured in ticket 01).
pub const MOTION_FPS: f32 = 30.0;
/// Bounded Gentle title petals.
pub const TITLE_PETALS: usize = 7;
/// Bounded Full document-edge particles (24 total, alternating sides).
pub const EDGE_PARTICLES: usize = 24;

/// Self-authored pine-branch ornament (1,228 bytes, ticket 01 prototype asset).
pub const PINE_BRANCH_SVG: &[u8] = include_bytes!("../assets/theme-motion/title-branch.svg");

/// Embedded self-authored SVG ornaments in [`ThemeOrnament`] discriminant order.
const ORNAMENT_SVGS: [&[u8]; 17] = [
    PINE_BRANCH_SVG,
    include_bytes!("../assets/theme-motion/violet-diary.svg"),
    include_bytes!("../assets/theme-motion/begonia-letter.svg"),
    include_bytes!("../assets/theme-motion/airmail.svg"),
    include_bytes!("../assets/theme-motion/sakura-breeze.svg"),
    include_bytes!("../assets/theme-motion/moonlit-sakura.svg"),
    include_bytes!("../assets/theme-motion/planetary-atlas.svg"),
    include_bytes!("../assets/theme-motion/konoha-dawn.svg"),
    include_bytes!("../assets/theme-motion/konoha-scroll.svg"),
    include_bytes!("../assets/theme-motion/night-orbit.svg"),
    include_bytes!("../assets/theme-motion/grand-theatre.svg"),
    include_bytes!("../assets/theme-motion/celestial-planet.svg"),
    include_bytes!("../assets/theme-motion/spiral-galaxy.svg"),
    include_bytes!("../assets/theme-motion/night-cloud.svg"),
    include_bytes!("../assets/theme-motion/spiral-night.svg"),
    include_bytes!("../assets/theme-motion/zodiac-cosmos.svg"),
    include_bytes!("../assets/theme-motion/crescent-moon.svg"),
];

/// Whether a document is large enough to disable theme motion when that protection is on:
/// at least 64 KiB of UTF-8 source bytes or at least 30,000 Unicode scalar values.
pub fn is_large_document(source_bytes: usize, source_chars: usize) -> bool {
    source_bytes as u64 >= MOTION_LARGE_FILE_BYTES || source_chars >= MOTION_LARGE_FILE_CHARS
}

/// What the motion layer should do this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeMotionPlan {
    /// No animated elements mounted (Off / reduced motion / large file / non-rendered surface /
    /// non-featured preset); static artwork remains.
    Static,
    /// Loops stay mounted at their current phase with the motion subtree frozen.
    Frozen { full: bool },
    /// Loops run; `full` adds the bounded document-edge particles.
    Active { full: bool },
}

impl ThemeMotionPlan {
    /// Whether animated elements are mounted.
    pub fn mounted(self) -> bool {
        !matches!(self, ThemeMotionPlan::Static)
    }

    /// Whether the mounted motion subtree is frozen at its current phase.
    pub fn frozen(self) -> bool {
        matches!(self, ThemeMotionPlan::Frozen { .. })
    }

    /// Whether running/frozen motion is the Full intensity.
    pub fn full(self) -> bool {
        matches!(
            self,
            ThemeMotionPlan::Frozen { full: true } | ThemeMotionPlan::Active { full: true }
        )
    }

    /// Whether loops are actively running.
    pub fn active(self) -> bool {
        matches!(self, ThemeMotionPlan::Active { .. })
    }
}

/// Runtime facts that determine the motion plan for one frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MotionContext {
    /// True only on rendered document surfaces (preview, future instant preview, reading mode).
    pub rendered_surface: bool,
    /// Host/OS reduced-motion preference for this frame.
    pub system_reduced_motion: bool,
    /// Cached large-document gate result.
    pub large_document: bool,
    /// True while the typing pause deadline is pending.
    pub typing_paused: bool,
    /// Window focus state.
    pub focused: bool,
    /// Window visibility state.
    pub visible: bool,
}

/// Static gates: non-featured preset, non-rendered surface, Off intensity, large-file protection
/// or respected system reduced motion unmount the motion layer.
fn static_gate(
    featured: Option<ThemeFeaturedMotion>,
    settings: &ThemeMotionSettings,
    ctx: MotionContext,
) -> bool {
    if featured.is_none() || !ctx.rendered_surface {
        return true;
    }
    if settings.intensity == ThemeMotionIntensity::Off {
        return true;
    }
    if settings.disable_large_files && ctx.large_document {
        return true;
    }
    settings.respect_reduced_motion && ctx.system_reduced_motion
}

/// Freeze gates: background focus/visibility loss and typing pause hold mounted loops at their
/// current phase when their protection is enabled.
fn should_freeze(settings: &ThemeMotionSettings, ctx: MotionContext) -> bool {
    let background_paused = settings.pause_in_background && (!ctx.focused || !ctx.visible);
    let typing_paused = settings.pause_while_typing && ctx.typing_paused;
    background_paused || typing_paused
}

/// Computes the plan for one frame. Static gates run first (non-featured, non-rendered surface,
/// Off, large file, respected system reduced motion); background focus/visibility and typing
/// freezes then hold the mounted subtree at its current phase.
pub fn plan(
    featured: Option<ThemeFeaturedMotion>,
    settings: &ThemeMotionSettings,
    ctx: MotionContext,
) -> ThemeMotionPlan {
    if static_gate(featured, settings, ctx) {
        return ThemeMotionPlan::Static;
    }
    let full = settings.intensity == ThemeMotionIntensity::Full;
    if should_freeze(settings, ctx) {
        return ThemeMotionPlan::Frozen { full };
    }
    ThemeMotionPlan::Active { full }
}

/// Result of advancing the typing-pause state without a wake handle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TypingPoll {
    /// No typing-pause deadline is pending.
    Idle,
    /// The pause is still active; the keyed wake should be armed for this deadline.
    Pending(f64),
    /// The pause was cleared (deadline reached or protection off); the flag reports whether the
    /// visible pause state changed.
    Cleared(bool),
}

/// Per-app motion runtime state: lifecycle flags, the replaceable typing-pause deadline and the
/// cached document byte/character counts used by the large-file gate.
#[derive(Clone, Debug)]
pub struct ThemeMotionRuntime {
    focused: bool,
    visible: bool,
    typing_paused: bool,
    typing_deadline: Option<f64>,
    doc_bytes: usize,
    doc_chars: usize,
}

impl Default for ThemeMotionRuntime {
    fn default() -> Self {
        Self {
            focused: true,
            visible: true,
            typing_paused: false,
            typing_deadline: None,
            doc_bytes: 0,
            doc_chars: 0,
        }
    }
}

impl ThemeMotionRuntime {
    /// Records the window focus state (native lifecycle hook).
    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    /// Records the window visibility state (native lifecycle hook).
    pub fn set_visible(&mut self, visible: bool) {
        self.visible = visible;
    }

    /// Whether the window currently has focus.
    pub fn focused(&self) -> bool {
        self.focused
    }

    /// Whether the window is currently visible.
    pub fn visible(&self) -> bool {
        self.visible
    }

    /// Caches the open document's UTF-8 byte and Unicode scalar counts once per source change.
    pub fn sync_document(&mut self, source: &str) {
        self.sync_counts(source.len(), source.chars().count());
    }

    /// Updates the cached document byte/character counts from incrementally aggregated blocks.
    pub(crate) fn sync_counts(&mut self, source_bytes: usize, source_chars: usize) {
        self.doc_bytes = source_bytes;
        self.doc_chars = source_chars;
    }

    /// Clears cached document counts and any pending typing pause when no document is open.
    pub fn clear_document(&mut self) {
        self.doc_bytes = 0;
        self.doc_chars = 0;
        self.clear_typing_pause();
    }

    /// Cached `(bytes, chars)` of the open document used by the large-file motion gate.
    pub(crate) fn document_counts(&self) -> (usize, usize) {
        (self.doc_bytes, self.doc_chars)
    }

    /// Whether the cached open document trips the large-file motion gate.
    pub fn large_document(&self) -> bool {
        is_large_document(self.doc_bytes, self.doc_chars)
    }

    /// Whether the typing pause is currently active.
    pub fn typing_paused(&self) -> bool {
        self.typing_paused
    }

    /// Records user input. When the pause-while-typing protection is enabled, freezes the motion
    /// subtree and returns the absolute clock deadline 1.5 s after this (last) input; a new input
    /// replaces the deadline.
    pub fn note_input(&mut self, now: f64, protection: bool) -> Option<f64> {
        if !protection {
            return None;
        }
        let due = now + MOTION_TYPING_PAUSE_SECONDS;
        self.typing_paused = true;
        self.typing_deadline = Some(due);
        Some(due)
    }

    /// Drops any pending typing pause (used when the protection is turned off).
    pub fn clear_typing_pause(&mut self) {
        self.typing_paused = false;
        self.typing_deadline = None;
    }

    /// Advances the typing-pause state without a wake handle: returns
    /// [`TypingPoll::Cleared`] once the deadline passed or the protection is off,
    /// [`TypingPoll::Pending`] with the deadline while still active, or [`TypingPoll::Idle`]
    /// when no pause was armed.
    pub fn poll_typing_state(&mut self, now: f64, protection: bool) -> TypingPoll {
        let Some(due) = self.typing_deadline else {
            return TypingPoll::Idle;
        };
        if protection && now + 1e-9 < due {
            return TypingPoll::Pending(due);
        }
        let changed = self.typing_paused;
        self.clear_typing_pause();
        TypingPoll::Cleared(changed)
    }

    /// Polls the typing-pause deadline: clears the pause and returns `true` once it expires or
    /// the protection is off, otherwise keeps the keyed wake armed and returns `false`.
    pub fn poll_typing(&mut self, now: f64, protection: bool, tx: &mut Tx, wake: WakeKey) -> bool {
        match self.poll_typing_state(now, protection) {
            TypingPoll::Idle => false,
            TypingPoll::Pending(due) => {
                tx.wake_at_key(wake, due);
                false
            }
            TypingPoll::Cleared(changed) => changed,
        }
    }
}

/// SVG bytes for one self-authored featured ornament.
pub fn ornament_svg(ornament: ThemeOrnament) -> &'static [u8] {
    ORNAMENT_SVGS[ornament as usize]
}

struct DecodedOrnament {
    _image: Option<Image>,
    pixels: Option<Pixels>,
}

/// Lazily decodes and caches featured-theme ornaments for one app state. Decode is synchronous on
/// first use (SVG ~1 ms on host in ticket 01); the async worker path is not required for these
/// tiny decorative assets.
pub struct ThemeMotionAssets {
    cache: ImageCache,
    decoded: RefCell<Vec<(ThemeOrnament, DecodedOrnament)>>,
}

impl Default for ThemeMotionAssets {
    fn default() -> Self {
        Self {
            cache: ImageCache::new(Arc::new(|| {})),
            decoded: RefCell::new(Vec::new()),
        }
    }
}

fn decode_ornament_svg(cache: &ImageCache, svg: Vec<u8>) -> DecodedOrnament {
    let image = cache.load_scaled(svg, 220.0, 1.0);
    let ok = image.wait().is_ok();
    let pixels = ok.then(|| image.pixels().clone());
    DecodedOrnament {
        _image: ok.then_some(image),
        pixels,
    }
}

impl ThemeMotionAssets {
    /// Decoded pixels for `ornament`, or `None` when decode fails (static fallback: draw nothing).
    pub fn pixels(&self, ornament: ThemeOrnament) -> Option<Pixels> {
        if let Some((_, decoded)) = self
            .decoded
            .borrow()
            .iter()
            .find(|(cached, _)| *cached == ornament)
        {
            return decoded.pixels.clone();
        }
        let decoded = decode_ornament_svg(&self.cache, ornament_svg(ornament).to_vec());
        let pixels = decoded.pixels.clone();
        self.decoded.borrow_mut().push((ornament, decoded));
        pixels
    }
}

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
    LoopSpec::sequence(seq).essential(true)
}

fn haze_spec(index: usize, fps: f32) -> LoopSpec {
    let period = 4.5 + (index % 5) as f64 * 0.9;
    let delay = (index % 4) as f64 * 0.6;
    LoopSpec::opacity(period, delay, 0.10, 0.42)
        .fps(fps)
        .essential(true)
}

const DECOR_HEIGHT: f32 = 396.0;

/// Builds the preview/reading decoration overlay: the static ornament is always drawn for a
/// featured theme, while the looping subtitle/edge layer mounts only when the plan is Active or
/// Frozen. The static ornament sits outside the frozen subtree so reduced motion, Off and large
/// files keep it visible.
pub fn preview_decor(
    theme: &StudyTheme,
    plan: ThemeMotionPlan,
    card_width: f32,
    assets: &ThemeMotionAssets,
) -> Option<El> {
    let featured = theme.featured_motion?;
    let p = theme.palette;
    let inner_width = (card_width - 2.0).max(1.0);
    let mut root = el()
        .key("preview-decor")
        .role("presentation")
        .a11y_hidden()
        .absolute(1.0, 1.0)
        .size(inner_width, DECOR_HEIGHT)
        .clip_rounded(17.0);
    if let Some(pixels) = assets.pixels(featured.ornament) {
        root = root.child(
            el().key("theme-ornament")
                .role("presentation")
                .a11y_hidden()
                .absolute((inner_width - 204.0).max(12.0), 2.0)
                .size(196.0, 49.0)
                .pixels_fit(&pixels, SurfaceFit::Fit)
                .pixels_tint(p.accent.alpha(0.32)),
        );
    }
    if plan.mounted() {
        root = root.child(build_motion_layer(
            p,
            plan.full(),
            plan.frozen(),
            inner_width,
        ));
    }
    Some(root)
}

/// Builds the looping decorative subtree (`inner_width × DECOR_HEIGHT`). When `paused`, the whole
/// subtree uses `El::time_scale(0.0)`: loops hold their exact phase and schedule no frames.
fn build_motion_layer(p: StudyPalette, full: bool, paused: bool, width: f32) -> El {
    let fps = MOTION_FPS;
    let layer = motion_layer_shell(width, paused);
    let layer = add_haze_blobs(layer, p, width, fps);
    let layer = add_orbit(layer, p, width, fps);
    let layer = add_title_petals(layer, p, width, fps);
    if full {
        let layer = add_full_edge_particles(layer, p, width, fps);
        add_full_edge_haze(layer, p, width, fps)
    } else {
        layer
    }
}

fn motion_layer_shell(width: f32, paused: bool) -> El {
    el().key("theme-motion-layer")
        .role("presentation")
        .a11y_hidden()
        .absolute(0.0, 0.0)
        .size(width, DECOR_HEIGHT)
        .time_scale(if paused { 0.0 } else { 1.0 })
}

/// Soft haze blobs behind the title decoration.
fn add_haze_blobs(mut layer: El, p: StudyPalette, width: f32, fps: f32) -> El {
    for i in 0..2 {
        let x = (width - 160.0 + i as f32 * 64.0).clamp(16.0, (width - 104.0).max(16.0));
        let y = 8.0 + i as f32 * 26.0;
        layer = layer.child(
            el().key(format!("theme-motion-haze-{i}"))
                .absolute(x, y)
                .size(104.0, 78.0)
                .radius(39.0)
                .fill(p.accent_surface)
                .opacity(0.18)
                .looping(haze_spec(i, fps)),
        );
    }
    layer
}

/// Orbiting satellite: rotation loop on the parent, pulsing child dot.
fn add_orbit(layer: El, p: StudyPalette, width: f32, fps: f32) -> El {
    layer.child(
        el().key("theme-motion-orbit")
            .absolute((width - 148.0).max(16.0), 2.0)
            .size(104.0, 104.0)
            .radius(52.0)
            .looping(LoopSpec::rotation(14.0).fps(fps).essential(true))
            .child(
                el().key("theme-motion-orbit-dot")
                    .absolute(47.0, 0.0)
                    .size(10.0, 10.0)
                    .radius(5.0)
                    .fill(p.accent)
                    .opacity(0.85)
                    .looping(haze_spec(0, fps)),
            ),
    )
}

/// Gentle title decoration: bounded drifting petals around the ornament.
fn add_title_petals(mut layer: El, p: StudyPalette, width: f32, fps: f32) -> El {
    let span = (width - 246.0).max(18.0);
    for i in 0..TITLE_PETALS {
        let x = (span + (i as f32 * 33.0) % 190.0).min((width - 16.0).max(18.0));
        let y = 18.0 + ((i as f32 * 13.0) % 62.0);
        let fill = if i % 2 == 0 { p.accent } else { p.muted };
        layer = layer.child(
            el().key(format!("theme-motion-petal-{i}"))
                .absolute(x, y)
                .size(7.0, 11.0)
                .radius(5.0)
                .fill(fill)
                .opacity(0.72)
                .origin(0.5, 0.5)
                .looping(petal_spec(i, fps)),
        );
    }
    layer
}

/// Full adds bounded document-edge particles hugging the card's left/right padding.
fn add_full_edge_particles(mut layer: El, p: StudyPalette, width: f32, fps: f32) -> El {
    for i in 0..EDGE_PARTICLES {
        let left_side = i % 2 == 0;
        let offset = (i % 3) as f32 * 3.0;
        let x = if left_side {
            3.0 + offset
        } else {
            (width - 12.0 - offset).max(3.0)
        };
        let y = 68.0 + ((i as f32 * 27.0) % 280.0);
        let fill = match i % 3 {
            0 => p.accent,
            1 => p.muted,
            _ => p.accent_surface,
        };
        layer = layer.child(
            el().key(format!("theme-motion-edge-{i}"))
                .absolute(x, y)
                .size(6.0, 10.0)
                .radius(4.5)
                .fill(fill)
                .opacity(0.66)
                .origin(0.5, 0.5)
                .looping(petal_spec(i + 1, fps)),
        );
    }
    layer
}

/// Full edge haze alternating between the card's left and right edges.
fn add_full_edge_haze(mut layer: El, p: StudyPalette, width: f32, fps: f32) -> El {
    for i in 0..4 {
        let y = 86.0 + i as f32 * 56.0;
        let x = if i % 2 == 0 {
            0.0
        } else {
            (width - 56.0).max(0.0)
        };
        layer = layer.child(
            el().key(format!("theme-motion-edge-haze-{i}"))
                .absolute(x, y)
                .size(56.0, 96.0)
                .radius(28.0)
                .fill(p.accent_surface)
                .opacity(0.16)
                .looping(haze_spec(i + 2, fps)),
        );
    }
    layer
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn incremental_document_counts_preserve_large_file_gate_thresholds() {
        let mut runtime = ThemeMotionRuntime::default();
        runtime.sync_counts(65_535, 1);
        assert!(!runtime.large_document());
        runtime.sync_counts(65_536, 1);
        assert!(runtime.large_document());
        runtime.sync_counts(1, 29_999);
        assert!(!runtime.large_document());
        runtime.sync_counts(1, 30_000);
        assert!(runtime.large_document());
        runtime.clear_document();
        assert_eq!(runtime.document_counts(), (0, 0));
        assert!(!runtime.large_document());
    }

    #[test]
    fn ornament_decode_returns_pixels_for_valid_svg_and_none_for_invalid_svg() {
        let cache = ImageCache::new(Arc::new(|| {}));
        let valid = decode_ornament_svg(&cache, ornament_svg(ThemeOrnament::PineBranch).to_vec());
        assert!(
            valid.pixels.is_some(),
            "valid ornament SVG decodes to pixels"
        );
        let invalid = decode_ornament_svg(&cache, b"<svg not-valid".to_vec());
        assert!(
            invalid.pixels.is_none() && invalid._image.is_none(),
            "invalid SVG falls back to no pixels"
        );
    }
}

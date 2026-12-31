# AMarkdown — Rune kit & Android integration research (verified against rune-src @ fe9b5cfd)

Snapshot: `/mnt/sdcard/Download/rune-src` (anomalyco/rune `dev` @ `fe9b5cfd5409a32d66958d3ecad4645197ae2c75`).
Source paths below are relative to that snapshot unless absolute. A compiled probe lives in
`/tmp/opencode/amarkdown-research/rune-kit-demo/` (see §7).

## 0. Headline findings (read first)

1. **Custom info-string fences ARE a first-class hook.** `Markdown::fence_renderer("tabs", |src, ctx| -> Option<El>)`,
   per-document `MarkdownRenderers`, and process-wide `markdown::install_fence` exist
   (`crates/rune-kit-core/src/markdown/renderers.rs`, `renderers/global.rs`). The design doc's
   "if the component has no node hook, pre-split into blocks" fallback is **not needed** for
   ` ```tabs ` / ` ```fold ` / custom fences. See §2.4.
2. **Caveat:** every fence hook only exposes the **first word** of the info string as the language
   (`Source.lang`, `FenceContext.language`, `CodeFrame.language`, `Highlighter` lang). Extra info
   words (` ```rust title=main.rs `) are **not** observable through any hook. Enhanced code blocks
   that need a filename in the info string need an app-side convention (see §2.5).
3. Theme: apps just call `Kit::neutral(cx.system_dark())` (or a custom `KitTheme`) in `view`.
   `cx.system_dark()` follows Android `uiMode`; Rune rebuilds the view on dark-mode changes.
   There is no app-level light/dark switch API needed. See §1.
4. `TextArea` defaults to **Return = submit** (chat composer). Document editors must call
   `.return_inserts_newline(true)` (plain Return → `\n`, Ctrl/Cmd+Return → `on_submit`). See §3.
   The whole stack (study `Kit`, `Markdown` + custom `tabs` fence, `TextArea`, pinned FAB,
   248pt `Popover`, `root`) has been compiled and exercised in a headless `Runtime` test — §7.
5. No FAB component in `rune-kit`. Compose it with `row()`/`el()` + `.fill().radius().box_shadow()
   .role("button").label(..).focusable(true).press_on_return().on_press(..)` (demo in §7).
   The 248pt slash palette maps cleanly to **`Popover`** (anchored, built-in scrim/outside-click
   dismissal, `.width(248.0)`, `.placement(Placement::TopEnd)`). See §4.
6. **Android build is Gradle-free** (`rune android build` / `crates/rune-cli/src/android/*`):
   cargo cross-build cdylib with NDK clang → `aapt2 link` manifest → `kotlinc` (Rune's Java/Kotlin
   host + your `--source`/`sources = ["android/src"]`) → `d8` (+ `kotlin-stdlib.jar`) → `zipalign
   -P 16 4` → `apksigner`. See §5.1–5.2.
7. **Local feasibility (checked 2026-12-24):**
   - Building Rust + running Rune **headless tests works** here, but you MUST use **`cargo +1.99.1`**
     (default stable cargo 1.98.1 fails parsing rune's workspace-inherited `default-features = false`
     when rune is a path dependency) and `CARGO_TARGET_DIR` on **/tmp** (`/mnt/sdcard` is `noexec`).
     Another probe's build (`/mnt/sdcard/Download/rune-probe/git-hello`) took 1m19s; a trivial
     `Runtime::new(...)` frame test ran in 0.08s. See §5.5.
   - Building an **APK** is not turnkey: `kotlinc` is **missing** (downloadable, see §5.4);
     build-tools installed is **34.0.0 whose `zipalign` lacks `-P 16`** (rune-cli hard-errors,
     needs 35.0.0+); platform installed is android-34 (manifest targetSdk 35, use `--compile-sdk 34`
     or install platform 35); NDK 27 prebuilt is `linux-x86_64` running under box64 on this
     aarch64 host (unverified for clang links); no adb device/emulator connected. Details §5.4.

---

## 1. Theme / Kit

### 1.1 The token object widgets read

All components read semantic tokens from **`Kit`** (`crates/rune-kit-core/src/tokens/kit.rs`).
No component names raw colours/sizes outside `Kit`.

```rust
// crates/rune-kit-core/src/tokens/kit.rs
pub struct Kit {
    pub dark: bool,
    pub c: Palette,            // colours: page, bg_base, layer_01..04, text_base/muted/faint,
                               // text_accent, border_base/muted/strong/focus, bg_accent,
                               // icon_base/muted/accent, success/warning/danger/info: StateColors,
                               // hover/pressed, knob..., submit_fg/submit_icon, etc.
    pub elevation: Elevation,  // Vec<Shadow> layers per role (raised, floating, overlay, input, ...)
    pub glyph: Glyphs,         // check, chevron_down/up, caret_right, close, clear, copy, search,
                               // lock, eye, eye_off, circle_x, dash
    pub ty: Type,              // ui, ui_medium, ui_compact, small, body, mono, ... TextStyle
    pub radius: Radius,        // xs, sm, md, lg, xl
    pub motion: Motion,        // control, overlay, disclosure, hover, press
    pub metrics: crate::Metrics, // per-component sizing overrides, text_area, field, touch_controls...
    pub roles: TextRoles,      // optional role overrides (Meta, Link, Code, Added, Removed, Error)
    pub extensions: KitExtensions,
    // ... theme-internal fields (blend_over, ring, forced, ...) — construct via Kit::neutral/from_palette.
}
```

Construction APIs (`crates/rune-kit-core/src/tokens/neutral.rs`, `palette.rs`):

- `Kit::neutral(dark: bool) -> Kit` — Rune's built-in neutral palette (`rune::tok::theme(dark)` +
  `tok::accent(0, dark)`), Inter/mono type scale, radius `{2,4,6,8,10}`, default metrics.
- `Kit::from_palette(PaletteSeed { bg, fg, accent }) -> Kit` — derives semantic tokens in OKLab
  (dark inferred from `fg.luminance() > bg.luminance()`); `from_palette_focus(seed, PaletteFocus)
  with `PaletteFocus::{Blue, Accent, Ink, Custom(Color)}`.
- `Kit` is an open struct: `let mut k = Kit::neutral(dark); k.c.page = ...; k.radius = Radius{..};`
  is valid and recommended for a brand theme.
- Helper methods on `Kit` (`tokens/kit/helpers.rs`): `k.text_size(pts)` (scales with system text
  scale), `k.alpha(color, a)`, `k.elevate(e, layers)`, `k.interactive(e)`, `k.hover_surface(...)`,
  `k.selection()`, `k.role_color(TextRole::Link)` etc.

### 1.2 Light/dark from Android, runtime theme switching

- Read system appearance in view: **`cx.system_dark() -> bool`** (`crates/rune-el/src/runtime/cx.rs:638`),
  plus `cx.system_increased_contrast()`, `cx.accent()`, `cx.system_text_scale()`,
  `cx.system_hour_cycle()`, `cx.touch_controls()`.
- Idiom used by examples (`crates/rune-kit/examples/tree.rs`, `rich_editor.rs`):
  ```rust
  let k = Kit::neutral(cx.system_dark());
  ```
  and with a brand theme: `let k = rune_theme_opencode::kit(cx.system_dark());`
  (`themes/opencode/src/lib.rs:280`).
- Android side: `RuneActivity`/`RuneView` forward `Configuration.uiMode & UI_MODE_NIGHT_MASK` into
  Rust (`nativeDarkMode(dark: Boolean)`), and on configuration changes with `uiMode` in the
  activity's `configChanges` Rune updates `env.system_dark` without recreating the app state
  (`crates/rune/src/platform/android/color_scheme_tests.rs`, `memo/retained_tests.rs:516`
  "Environment change (`set_system_dark`) ... falls back to full rebuild"). So **a plain
  `Kit::neutral(cx.system_dark())` in `view()` follows system dark mode automatically**; no
  manual listener needed.
- For subtree-scoped / cached themes, `rune-kit-core` offers **`KitTheme` + `KitCx`**
  (`crates/rune-kit-core/src/tokens/theme.rs`):
  ```rust
  use rune_kit_core::{Kit, KitCx, KitTheme};
  // in app state or static:
  let theme = KitTheme::new(|env| study_kit(env.dark)); // Fn(&KitEnv) -> Kit
  // in view:
  cx.with_kit(&theme, |cx| {
      let k = cx.kit(); // Rc<Kit>, built lazily per KitEnv, LRU 4, cached by env
      /* build widgets with &k */
  })
  ```
  `KitTheme::neutral()` builds neutral kits per `KitEnv`; `KitTheme::fixed(kit)`;
  `.with_text_scale(scale)`, `.with_touch_controls(bool)`, `.with_ext(value)`. Outside any
  `with_kit` scope `cx.kit()` returns the neutral kit for the window's env. Plain `let k = ...`
  in `view()` (no `KitTheme`) is fine for AMarkdown.
- `KitEnv::of(cx)` snapshots `{ dark, srgb_blend, increased_contrast, accent, text_scale,
  hour_cycle, touch_controls }`; `KitTheme::new`'s closure runs under `rune::theme::with_blend`.
- A complete brand-theme example is `themes/opencode/src/lib.rs` (Palette/Elevation/Type/Radius/
  Motion/Glyphs filled from `assets/theme.json`, plus `FONTS`/`FAMILIES` and an icon catalog).
  Do **not** depend on it for AMarkdown — it is OpenCode's brand (colours + Inter/IBM Plex Mono).

### 1.3 书房 (Study, variant C) palette → Kit tokens

Prototype palette (`docs/amarkdown-design.md`):

| Design token | Light | Dark | Kit field(s) |
|---|---|---|---|
| canvas | `#edf0eb` | `#0c120f` | `k.c.page`, `k.c.bg_deep`, `k.c.layer_01`? (see note) |
| paper card | `#fbfcf9` | `#111914` | `k.c.bg_base`, `k.c.surface_raised`, `k.c.layer_01` |
| ink body | `#14201b` | `#e9f1eb` | `k.c.text_base`, `k.c.text_strong` |
| muted text | `#69766f` | `#93a49b` | `k.c.text_muted` |
| border | `#dde4dc` | `#22312a` | `k.c.border_base`, `k.c.border_muted` |
| accent | `#0e6b4f` | `#45c092` | `k.c.bg_accent`, `k.c.text_accent`, `k.c.icon_accent`, `k.c.border_focus` |
| accent surface | `#e1eee7` | `#173329` | `k.c.layer_02` (use for active pills / selected cards / badges) |
| code block bg | `#10231c` | `#0a100d` | `MarkdownStyle::code_block(fill, border)` (from_kit uses `layer_01`) |
| code highlight line | `#1c3d30` | `#17362b` | `k.c.layer_03`; diff add/remove via `MarkdownStyle::diff` |
| FAB ink / card text | paper | paper | `k.c.submit_fg` / `k.c.submit_icon` |

Design tokens that are not in the palette table can stay derived (`success/warning/danger`
stay OKLCH states from `Kit::neutral`). Note `from_kit` sets `MarkdownStyle.text = c.text_base`,
`muted = c.text_muted`, link/accent = `k.role_color(TextRole::Link)` (= `c.text_accent`),
`code_block_fill = c.layer_01`, `code_block_border = c.border_muted`, table outline =
`border_muted`. If `layer_01` is paper, set code block colour explicitly with `.code_block(...)`.

Concrete `study_kit(dark)` (compiled in the probe, see §7):

```rust
use rune::color::hex;
use rune_kit::{Kit, Radius};
fn c(s: &str) -> rune::Color { hex(s).expect("hex") }

fn study_kit(dark: bool) -> Kit {
    let mut k = Kit::neutral(dark);
    let (canvas, paper, ink, muted, border, accent, accent_bg, code_bg, hl) = if dark {
        ("#0c120f", "#111914", "#e9f1eb", "#93a49b", "#22312a", "#45c092", "#173329", "#0a100d", "#17362b")
    } else {
        ("#edf0eb", "#fbfcf9", "#14201b", "#69766f", "#dde4dc", "#0e6b4f", "#e1eee7", "#10231c", "#1c3d30")
    };
    k.dark = dark;
    k.c.page = c(canvas);
    k.c.bg_deep = c(canvas);
    k.c.layer_01 = c(paper);
    k.c.bg_base = c(paper);
    k.c.surface_raised = c(paper);
    k.c.layer_02 = c(accent_bg);
    k.c.layer_03 = c(hl);
    k.c.text_base = c(ink);
    k.c.text_strong = c(ink);
    k.c.text_muted = c(muted);
    k.c.border_base = c(border);
    k.c.border_muted = c(border);
    k.c.bg_accent = c(accent);
    k.c.text_accent = c(accent);
    k.c.icon_accent = c(accent);
    k.c.border_focus = c(accent);
    k.c.submit_fg = c(paper);
    k.c.submit_icon = c(paper);
    k.radius = Radius { xs: 6.0, sm: 10.0, md: 14.0, lg: 18.0, xl: 20.0 };
    let _ = (code_bg, hl);
    k
}
```

Fonts/type: 书房 body is 15px/1.78 ≈ `TextStyle::new(15.0, 400.0).lh(26.7)`, H1 30px/800
(`TextStyle::new(30.0, 800.0).lh(38.0)`), mono for source. `Kit::ty` defaults are 11–14px UI
scales; pass explicit `TextStyle`s on `text()` (as the probe does) or override `k.ty.body`,
`k.ty.ui`, `k.ty.mono` etc. with `.font(...)`.

`MarkdownStyle` is built and customised through builder methods
(`crates/rune-kit-core/src/markdown/style/builders.rs`):

```rust
use rune::{TextStyle, color::hex};
use rune_kit::MarkdownStyle;
let md = MarkdownStyle::from_kit(&k)
    .code_block(hex("#10231c").unwrap(), k.c.border_muted) // fenced code card fill + border
    .code_block_radius(14.0)
    .code_block_padding(12.0, 12.0)
    .code_block_text(k.c.text_base)      // base ink; highlighter colours tokens
    .body_font(TextStyle::new(15.0, 400.0).lh(26.7))
    .heading_font(1, TextStyle::new(30.0, 800.0).lh(38.0))
    .heading_margin(1, 4.0, 10.0)
    .heading_font(2, TextStyle::new(20.0, 700.0).lh(28.0))
    .link(k.c.text_accent)
    .inline_code_bg(k.c.text_accent.alpha(0.10)) // e.g.
    .text_width(320.0)   // set when the content column width is known (optional; improves wrapping)
    .prose_width(520.0); // cap prose width
```
Other builders exist: `.muted`, `.strong_weight`, `.link_hover`, `.quote(...)`,
`.heading_color`, `.heading_level_color(level, c)`, `.heading_rule(level, c, pad)`,
`.list(indent, gap)`, `.inline_code_font(scale, weight)`, `.table(fill, border)`,
`.table_outline`, `.table_header_text`, `.table_full_width`, `.diff(add, removed)`,
`.diff_text`, `.diff_hunk`, `.diff_text_tint`, `.code_scroll_bar(ScrollBarStyle)`,
`.prose_center`, `.prose_text_width`, `.wide_fade`, `.diagram_max_width`,
`.syntax(kind, color)`.

### 1.4 Fonts & Chinese (zh-CN)

- `AppSpec` fields (`crates/rune-host/src/app/spec.rs`): `fonts: &'static [&'static [u8]]`
  (custom font files; empty keeps built-in Inter on native), `families: (&'static str,
  &'static str)` (sans, mono CSS lists; default `("Inter", "ui-monospace")` on native).
  Example from `rune_kit`'s rich_editor: `AppSpec { fonts: &[Inter-Regular, Inter-Medium,
  Inter-SemiBold, IBMPlexMono-Regular], families: ("Inter", "IBM Plex Mono"), ..AppSpec::new(..) }`.
- `rune` default features include `embedded-fonts` (`rune-text-fonts` default Inter), `text-full`.
- **CJK**: Rune discovers OS fonts on Android from `fonts.xml` / `font_fallback.xml`
  (`crates/rune-text-fonts/src/fonts/system_fonts.rs`, `mod android`) and routes Han fallback by
  language (`crates/rune-text-fonts/src/fonts/language.rs`: `zh-Hans`/`zh-CN` → default Hani
  fallback; `ja`/`ko`/`zh-Hant` distinct). Mark subtrees with **`El::lang("zh-Hans-CN")`**
  (`docs/api-index.md`: "Sets the content language ... overriding script-based CJK fallback
  guessing"). Rune also syncs Android locales into `rune::system_languages()` / `Cx::locale()`
  (`ANDROID.md`). Do not need to bundle a CJK font for device rendering; **headless desktop
  tests on this Linux box** may lack CJK fonts, so snapshot tests with Chinese glyphs should
  either bundle a test CJK font or assert layout/tree not pixels (verify font availability
  before committing pixel goldens).

---

## 2. Markdown component (feature `markdown`)

Source: `crates/rune-kit-core/src/markdown.rs`, `markdown/builder.rs`, `markdown/dialect.rs`,
`markdown/renderers.rs`, `markdown/renderers/global.rs`, `markdown/style.rs`,
`markdown/style/builders.rs`, `markdown/image.rs`, `markdown/find.rs`, `markdown/stream.rs`.

### 2.1 Feature flags / imports

`rune-kit` facade (`crates/rune-kit/Cargo.toml`): defaults `["syntax", "studio"]`;
**`markdown` is NOT default** — enable explicitly:

```toml
rune-kit = { path = ".../crates/rune-kit", default-features = false,
             features = ["syntax", "markdown"] } # add "mermaid" for 17 diagram types, "math" for LaTeX
```
- `syntax` (default): built-in 190-language `rune-highlights` lexers for fenced code.
- `markdown`: `Markdown`, `MarkdownStyle`, fence hooks, GFM tables, images, task lists.
- `mermaid`: native diagrams for ` ```mermaid ` fences (17 types).
- `math`: LaTeX (` ```math `, ` ```latex `, `$…$`) via wasm/wasmi worker (not in default `studio`).
- `table`/`studio` features are unrelated (`Table` widget). `Markdown` itself has no extra
  feature deps beyond `markdown`.

### 2.2 Construction and layout

```rust
let view: El = Markdown::new(src: impl Into<String>)   // copies into a String
    .style(MarkdownStyle::from_kit(&k))                // or .default from kit
    .selectable(true)                                  // cross-block copy selection
    .build(&k: &Kit) -> El;                            // or .render(&MarkdownStyle)
```
- `Markdown` builds a flex column filling its parent's width with auto height. Put it in a
  bounded-width column and/or inside `col().scroll(ScrollSpec::default())`; examples:
  `col().w(560.0).child(Markdown::new(MARKDOWN).on_link(...).build(k))`
  (`examples/kit-gallery/src/stories/markdown.rs:14`).
- For full screen preview: outer `col().w_full().grow(1.0).min_h(0.0).scroll(ScrollSpec::default())`
  containing a card `col().w_full().fill(paper).radius(18.0).border(1.0, border).padding(16.0)`
  with `.child(Markdown::new(src)...build(&k))` (see demo §7).
- `.style(...)` accepts `MarkdownStyle` (cloneable). `MarkdownStyle::from_kit(&k)`.
- `.key(...)` sets a stable root element key; `.block_keys([(byte_offset, key)])` gives
  top-level blocks stable keys (for memos/virtualization). `.trailing_on_last_line(gap, El)`.
- `heading_level_offset(u8)` for ARIA heading level offsets.

### 2.3 Builder options (all verified signatures in `markdown/builder.rs` / `dialect.rs`)

| Method | Notes |
|---|---|
| `.selectable(bool)` | cross-block selection/copy; `.copy_source(bool)` copies Markdown source for whole blocks; `.copy_html(bool)` (default true) adds `text/html` clipboard flavor |
| `.missing_image(MissingImage::{Glyph, AltText, Hidden})` | default `Glyph` (broken-image icon + alt); `AltText` = alt only, no zoom cursor; `Hidden` = nothing |
| `.images(\|src: &str\| -> Option<Image>)` | app supplies decoded/decoding image for a markdown image src; without it everything is "missing" |
| `.image_frame(\|el: El, &ImageFrame<'_>\| -> El)` | wrap shown images (zoom-in, menus). `ImageFrame { src, alt, image }` |
| `.highlight(\|lang: Option<&str>, code: &str\| -> Vec<Highlight>)` / `.highlighter(Highlighter)` | custom syntax colouring; default `Highlighter::builtin()` (with `syntax`) |
| `.highlights(impl IntoIterator<Item = impl HighlightItem>)` | paint-only source byte-range highlights; `.highlight_key(i)` default `"md-mark-{i}"`; use `markdown::find(src, query, Case)` |
| `.on_link(\|s: &mut S, url: &str\|)` / `.on_link_tx(\|s, url, tx\|)` | link activation callback (default probably opens OS; provide one to route) |
| `.on_task(\|s, block_key, marker_offset, checked\|)` / `.on_task_tx(...)`, `.tasks_read_only()` | GFM task checkbox toggles; offsets are source bytes |
| `.scroll_wide(bool)` | code blocks & tables keep natural width and scroll sideways inside their own viewport (off: code wraps) |
| `.wrap_code(bool)`, `.code_wrap(\|block_index, src\| -> bool)` | wrap long code lines; `code_wrap_key(...)` |
| `.wrap_anywhere(bool)` | break overly long tokens (URLs/hashes) |
| `.justify(bool)` | total-fit justify paragraphs/lists |
| `.streaming(bool)`, `.streaming_motion(bool)`, `.stream_key(StreamSourceKey)`, `.reveal(f32)`, `.reveal_lines(Option<f32>)` | streaming source support (open tail styles, tables grow, diagrams arrive) |
| `.windowed(bool)` | virtualize >32 top-level blocks and >32-row tables inside enclosing vertical scroll viewport (`El::virtual_rows_erased`); keeps selection/copy across unmounted blocks |
| `.stable_block_paths(bool)` | keep block paths stable while streaming interactive blocks |
| `.on_inline_text` / `.text_links` / `.link_menu(bool)` / `.emoji(...)` / `.images` etc. | extra hooks (not needed v1) |
| `.fence_renderer(lang, f)` / `.fence_placeholder(lang, f)` / `.renderers(MarkdownRenderers)` | **custom fences** — §2.4 |
| `.code_frame(\|card: El, &CodeFrame<'_>\| -> El)` `.code_frame_key(hash)` | wrap code-block card (header/copy button); `CodeFrame { index, source, language: Option<&str>, open, wrapped }` |
| `.diff_frame(\|card, &DiffFrame<'_>\| -> El)` | wrap ` ```diff ` / ` ```patch ` cards; `DiffFrame { index, source, open }` |
| `.diagram_frame(\|card, &DiagramFrame<'_>\| -> El)` | wrap Mermaid diagrams; `DiagramFrame { index, source, open }` |
| `.quote_frame`, `.table_frame`, `.table_header_cell`, `.table_collapsed`, `.table_column_hidden`, `.table_state_key` | table / quote wrapping hooks |

Dialect (`Dialect` / direct methods): `.autolink(bool)` (default on), `.autolink_code(bool)`,
`.hard_breaks(bool)`, `.html_as_text(bool)`, `.math_allow_suffix(bool)`, `.dialect(Dialect)`.
`markdown::find(src, query, Case::{Sensitive,Insensitive}) -> Vec<Vec<Range<usize>>>` (and
`find_with`, `find_with_transform`).

### 2.4 Custom info-string fences — THE hook for tabs/fold/custom blocks

Three layers (same `FenceRenderer = Rc<dyn Fn(&str, &FenceContext<'_>) -> Option<El>>`):

```rust
// per document (builder):
pub fn fence_renderer(self,
    lang: impl Into<String>,
    renderer: impl Fn(&str, &FenceContext<'_>) -> Option<El> + 'static) -> Self;
pub fn fence_placeholder(self, lang, renderer) -> Self; // rendered while no renderer for lang active

// shared bundle:
let mut r = MarkdownRenderers::new().with_fence("tabs", |src, ctx| { ... })
    .with_fence_placeholder("tabs", ...);
Markdown::new(src).renderers(r).build(&k);

// process-wide (Send + Sync), bumps renderer_generation & wakes RendererClients:
rune_kit::markdown::install_fence("tabs", |src, ctx| Some(el));
rune_kit::markdown::uninstall_fence("tabs");
rune_kit::markdown::install_fence_placeholder(...);
```
Exports: `rune_kit::markdown::{install_fence, install_fence_placeholder, uninstall_fence,
uninstall_fence_placeholder, has_fence_renderer, renderer_generation, RendererClient,
MarkdownRenderers, FenceContext, FenceRenderer, ...}`; `Markdown::fence_renderer`,
`fence_placeholder`, `renderers`, `diagram_renderer`, `math_renderer`,
`inline_math_renderer` are also methods on `Markdown`.

`FenceContext<'a>` fields:

```rust
pub struct FenceContext<'a> {
    pub language: &'a str,          // first word of info string, e.g. "tabs"
    pub style: &'a MarkdownStyle,
    pub ink: Color,                 // active text ink (may reflect enclosing quote)
    pub available_width: Option<f32>,
    pub streaming: bool,
    pub streaming_motion: bool,
    pub open: bool,                 // closing fence not yet arrived (streaming)
    pub scroll_wide: bool,
    pub index: usize,               // 0-based among fenced code + diagram blocks
}
```

Semantics / gotchas:
- Matching is ASCII case-insensitive on the first info-string word. The renderer receives
  `src: &str` = the code inside the fence (without fences). Return `None` to fall back to the
  normal code block.
- The closure is `Fn + 'static` — **cannot capture app state (`&S`)**. Capture only plain values
  (`Color`s, `TextStyle`s, `Rc<RefCell<...>>`) from the enclosing `view`.
- The returned `El` is inserted as the block's element with **no automatic key or margins**
  (unlike code blocks that get `b{index}` keys / margins). Give it `.key("...")`, `.w_full()`,
  and your own padding/margins.
- Per-document renderers and custom `code_frame` **disable internal Markdown block memoization**
  for docs containing code (`markdown/memo/hash_walk.rs`: `can_memo_flags` returns false when
  `renderers.has_code_or_math()` or code frames are unkeyed). Fine for v1 (whole-doc render).
- Global renderers are used only if the per-doc renderer set does not handle the lang
  (`render/blocks.rs:275-310`).
- Built-in special fences: ` ```diff ` / ` ```patch ` → diff card (`diff_frame` hook);
  ` ```mermaid ` → diagram (when `mermaid` feature); ` ```math`/` ```latex ` → math (when
  `math` feature). Custom `install_fence` overrides by lang.
- Example (compiled in probe): `tabs` fence body first line = pipe-separated tab labels, rest =
  body (a simple convention that degrades to a plain code block elsewhere):

```rust
let (tab_on_ink, tab_off_ink, tab_on_fill, tab_off_fill) =
    (k.c.submit_fg, k.c.text_accent, k.c.bg_accent, k.c.layer_02);
let body_font = TextStyle::new(15.0, 400.0).lh(26.7);
Markdown::new(src)
    .style(md_style)
    .fence_renderer("tabs", move |src: &str, ctx: &FenceContext<'_>| {
        let mut lines = src.lines();
        let labels: Vec<&str> = lines.next()?.split('|').map(str::trim)
            .filter(|l| !l.is_empty()).collect();
        if labels.is_empty() { return None; }
        let _ = (ctx.index, ctx.available_width, ctx.open, ctx.streaming);
        let tabs = row().key("study-tabs").w_full().gap(8.0).children(
            labels.iter().enumerate().map(|(i, label)| {
                let on = i == 0;
                text((*label).to_owned()).key(format!("tab-{i}"))
                    .font(TextStyle::new(13.0, 600.0).lh(18.0))
                    .color(if on { tab_on_ink } else { tab_off_ink })
                    .px(14.0).py(6.0).radius(999.0)
                    .fill(if on { tab_on_fill } else { tab_off_fill })
            }));
        let body = lines.collect::<Vec<_>>().join("\n");
        Some(col().key("study-tabs-block").w_full().gap(10.0)
            .child(tabs).child(text(body).font(body_font).color(ctx.ink).wrap()))
    })
    .build(&k)
```

Per-block pre-splitting (the design doc's fallback) is therefore unnecessary. If ever needed
(different widths per block, etc.), each block could be a separate `Markdown::new(block)` in a
column, but block keys, margins, streaming and whole-document selection/copy would be lost.

### 2.5 Info-string limitation & enhanced code block

- Parser stores only the first word: `markdown/parser/tags.rs:43`
  `info.split(|c| c.is_whitespace() || c == ',').next()`, kept in `Source.lang: Option<Rc<str>>`
  ("The fence's language as written (its info string's first word)"). `FenceContext.language`,
  `CodeFrame.language`, and the `lang` argument to `.highlight` all expose only this word.
- So ` ```rust title=main.rs ` or ` ```rust filename=main.rs highlight=3 ` cannot be read via
  `code_frame`, `fence_renderer` or `highlight`. Options for the 书房 增强代码块 (header = filename +
  `rust` tag + highlighted lines):
  1. **Convention inside the block**: keep ` ```rust ` as first word and put metadata in the
     first body line (e.g. `// file: main.rs` or `// hl: 3`) — renders harmlessly in other editors
     (graceful degradation). Read `CodeFrame.source` in `.code_frame(...)` to render the header;
     the `// file:` line will still show as a code line unless the app pre-strips it (see 2).
  2. **App pre-process** the source before `Markdown::new(...)`: parse fence info strings yourself,
     transform e.g. ` ```rust title=main.rs ` into ` ```rust ` plus an app-side block map
     keyed by block index. `Markdown::new` copies the string, so a transform is cheap. Caution:
     `markdown::find` / `.highlights` byte offsets refer to the string passed to `Markdown::new`;
     if you edit that string, map find matches yourself.
  3. Use distinct first-word fence languages (e.g. ` ```rust-main `) — less standard.
- No built-in per-line highlight syntax was found in `builder.rs`/`dialect.rs`; implement
  highlighted lines yourself (the app pre-process + `code_frame` rendering, or custom
  `fence_renderer`, or rely on diff fences' add/remove tinting via `MarkdownStyle::diff`).
- Images embedded as data URLs: Markdown does not decode images by itself. Provide
  `.images(|src: &str| -> Option<rune::Image>)` (decode base64 data URL → image crate) or the
  preview will show `MissingImage::Glyph`; set `.missing_image(MissingImage::AltText)` while
  loading/for placeholders. (Check `rune::Image` decoding constructors in `crates/rune-image` /
  `rune::image` when implementing; the hook takes an `Image`.)

### 2.6 Streaming / performance

- `.streaming(true)` is for LLM-style incremental input; not needed for the editor (source is
  fully available). `.windowed(true)` can virtualize long docs inside a scroll viewport when
  needed (design Q17 chose whole-document rendering for v1; `.windowed(true)` is available
  later without changing the component).
- Whole-document rendering parses & lays out everything in one pass; the repo benchmarks large
  tables/streams. For the editor, `Markdown::new` copies the source; acceptable.

---

## 3. Text editing (TextArea / TextInput / TextEdit)

Sources: `crates/rune-edit/src/lib.rs` (`TextEdit`), `crates/rune-kit-core/src/controls/text_input/`
(`area.rs`, `input.rs`, `mod.rs`), example `crates/rune-kit/examples/rich_editor.rs`.

### 3.1 `TextEdit` model (rune::TextEdit)

```rust
pub struct TextEdit {
    pub text: String,     // public! mutate via methods to keep marks/history invariants
    pub anchor: usize,    // selection anchor (byte offset)
    pub focus: usize,     // caret / selection focus (byte offset)
    pub focused: bool,    // runtime syncs with field focus
    // ...
}
```
Key methods (`crates/rune-edit/src/document.rs`, `lib.rs`, `input.rs`, `marks.rs`):
- `TextEdit::new(text: impl Into<String>) -> TextEdit` — caret at end (`anchor = focus = len`).
- `TextEdit::default()` — empty.
- `range(&self) -> (usize, usize)` — ordered selection byte offsets.
- `selected(&self) -> &str`.
- `set_caret(&mut self, byte: usize)` — collapse selection, move caret (clamped to char boundary).
- `set_selection(&mut self, anchor: usize, focus: usize)`.
- `insert(&mut self, s: &str)` — inserts at caret, **replacing the current selection**; caret
  advances after inserted text.
- `replace_text(&mut self, text: impl Into<String>)` — replaces the entire document, clears
  history/marks, caret to end (use when loading a file; do not mutate `.text` directly for
  loading app data unless you re-sync).
- `clear(&mut self)`, `line_of_byte(byte) -> usize`, `line_range(line: usize) -> Range<usize>`,
  `is_pristine()`, `mark_edited()`.
- Rich editing (not needed for source editor): `from_html`, `to_html`, `marks()`,
  `toggle_mark(Mark::Bold)`, `set_link`, `set_color`, `set_mark`, `insert_pill`,
  `replace_with_pill`, `undo_group`, etc.

### 3.2 `TextArea` builder (exact signatures)

```rust
TextArea::new(&s.edit)        // takes &TextEdit (snapshots a certified InputSpec)
    .label("Markdown 源码")    // accessible name (String)
    .description("...")       // a11y description/error (not drawn)
    .placeholder("...")
    .rows(16)                 // initial line count; min height = kit text_area_min_height()
    .width(None)              // None = fill parent width; Some(w) fixed; default 280
    .auto_grow(12, 20_000)    // at least min rows, grows with wrapped lines up to max_rows,
                              // then scrolls internally keeping caret in view
    .max_height(480.0)        // cap height, internal scroll
    .return_inserts_newline(true) // REQUIRED for document editing (see 3.3)
    .plain()                  // borderless field inside your own card (no fill/border/shadow)
    .read_only(false)
    .scroll_bar(true)         // kit scrollbar on internal viewport (needs auto_grow/max_height)
    .scroll_bar_styled(ScrollBarStyle::from_kit(&k).always_visible())
    .scroll_fade(ScrollFade::strength(12.0))
    .stick_bottom(false)
    .trailing(send_button)    // trailing accessory inside the box
    .line_home_end(true)      // Home/End move to visual line edges (code-editor mode)
    .indent_with_tab(true)    // default true; Tab indents lists/code blocks
    .reveal_caret_on_focus(true) // scroll enclosing viewports to caret when focused
    .invalid(false)
    .on_edit(|s: &mut State| &mut s.edit)        // &mut TextEdit lens
    .on_change(|s: &mut State, tx: &mut Tx| { .. }) // after user edits (also programmatic?)
    .on_submit(|s: &mut State, tx: &mut Tx| { .. }) // Ctrl/Cmd+Return when return_inserts_newline
    .on_blur(|s: &mut State, tx: &mut Tx| { .. })   // window deactivation / click elsewhere
    .on_key(|s, &KeyEvent, tx| -> bool)          // bubble keys
    .on_key_preview(|s, &KeyEvent, tx| -> bool)  // capture keys before editor (slash palette!)
    .spans(vec![...]) / .decorations(...) / .replace_range(...) / .replace_ranges(...) // rich decorations
    .build(&k) -> El
```
(`crates/rune-kit-core/src/controls/text_input/area.rs`, `mod.rs` `edit_core_forwarders!` /
`common_field_setters!`.)

`on_change` signature: `f: impl Fn(&mut S, &mut Tx) + 'static` (from `common_field_setters!`:
`[edit S] on_change(...) => change_handler(rune::TxHandler::new(f))`). `on_edit` gives the
runtime the `&mut TextEdit` for every edit. In `on_change`, read `s.edit.text`.

### 3.3 Return key gotcha

- Multi-line layout does **not** imply Return inserts a newline. Default is chat-composer
  submit semantics: plain Return submits, Shift+Return/Option+Return inserts newline.
- Document/code editors call **`.return_inserts_newline(true)`**: plain Return inserts `\n`,
  primary shortcut+Return (`Cmd+Return` on Apple, `Ctrl+Return` elsewhere) submits
  (`on_submit` / `on_enter`?). Active IME composition still reserves Return to commit text.
  `rich_editor.rs`: `.rows(11).return_inserts_newline(true)`.
- Escape: when no composition/extra caret/popover/modal, Escape blurs the field by default
  (rune README Key routing); `on_key_preview` can intercept it first (e.g. close slash palette).

### 3.4 Caret/selection, programmatic focus, insertion

- Reading position: `s.edit.range()` → `(anchor, focus)` ordered; `s.edit.focus` is caret byte.
- Insert at caret from a palette button (stays in same commit; after `.on_edit` lens the runtime
  uses the mutated `TextEdit`):
  ```rust
  .on_press(|s: &mut State| {
      s.edit.insert("```tabs\n标签一|标签二\n\n内容\n```\n"); // replaces selection, caret after
      s.mode = Mode::Edit;
      s.slash_open = false;
  })
  ```
  If you want a cursor *inside* the inserted snippet, follow with `s.edit.set_caret(byte)`.
  Keep `s.edit.focused == true` (don't blur) so the soft keyboard stays up.
- Programmatic focus: `tx.focus("some-el-key", ring_bool)` / `tx.focus_when_shown(key, ring)`
  (`crates/rune-el/src/el/tx/focus.rs:54,89`), or `El::autofocus()` on modal initial focus.
  `tx.focused() -> Option<&str>` reports focused key. `TextArea`'s inner editable element uses
  key `"input"` (`editor_input_spec`: `.key("input")`). `tx.blur()` exists? (`Tx::blur` referenced
  in `TextArea` docs: "programmatic `Tx::focus`/`Tx::blur`"). Setting `s.edit.focused` directly
  is also supported via `EditLens` snapshot sync but prefer `tx.focus` for predictable focus.
- `reveal_caret_on_focus(true)` keeps caret visible when focusing inside a scroll container.

### 3.5 Scrolling strategies for the full-screen editor

1. **Outer page scroll** (likely best for v1 full-screen edit): page column `.scroll(ScrollSpec::default())`
   containing the card and `TextArea::new(&s.edit).rows(16).auto_grow(16, 50_000).width(None)`
   so the TextArea grows with content and the page scrolls; FAB/palette pinned outside the
   scroll as out-of-flow children of the root.
2. **Internal TextArea scroll** in a bounded card: card `col().grow(1.0).min_h(0.0)` +
   `TextArea ....width(None).max_height(available).scroll_bar(true)`; the field scrolls itself
   and keeps the caret in view (`auto_grow(1, max)` also creates the internal viewport once it
   exceeds `max_rows`).
3. Layout rule (`crates/rune/README.md` "Scrolling inside flex columns"): `.grow(1.0)` sets
   `flex: 1 1 0`, so a grown `.scroll(..)` inside an unbounded ancestor collapses to 0pt.
   Bound ancestor height (`.h_full()`/`.h(..)`), add `.min_h(0.0)` on every intermediate flex
   column above the viewport. Debug builds warn once when a `.scroll` resolves to 0pt tall.

### 3.6 Single-line `TextInput`

`TextInput::new(&s.query).placeholder("Filter").leading_icon(k.glyph.search).clear_button()
.on_edit(|s| &mut s.query).on_change(|s, tx| ...).build(&k)` — default width 280 (use
`.width(None)` inside `Field`), `.plain()`, `.secure()`, `.copy_button()`, `.invalid(bool)`,
`.on_action`, `.on_submit`, `.on_key_preview`. Good for search/filename prompts.

### 3.7 Keyboard insets / IME

- Android: `RuneActivity` is `SOFT_INPUT_ADJUST_NOTHING`; Rune maps soft keyboard overlap to
  `Cx::keyboard_inset()` (dp from bottom) separate from `Cx::safe_area() -> [top,right,bottom,left]`
  (`ANDROID.md` "Insets and Back"). Pad root content:
  `let [top,right,bottom,left] = cx.safe_area(); let bottom = bottom.max(cx.keyboard_inset());`
  and put FAB at `bottom + 16`. Focused text fields auto-scroll above keyboard in Rune.
- `RuneInputConnection` bridges IME composition to TextEdit; `InputConnection` API handles
  `replaceText`, composing spans. Real-device keyboard behavior still needs a device (no adb
  device here) per spec risk.

---

## 4. Shell, layout, widgets, icons, a11y

### 4.1 Core element API (`rune::El`, `col()`, `row()`, `el()`, `text()`, `icon()`)

- Every element defaults to `display: flex; flex-direction: row; position: relative;
  flex-shrink: 0; box-sizing: border-box` (`text()` is a row; `col()` column).
- Sizing/spacing: `.size(w, h)`, `.w(w)`, `.h(h)`, `.w_full()`, `.h_full()`, `.grow(f32)`,
  `.shrink()`, `.min_h(0.0)`, `.min_w(0.0)`, `.max_w(w)`, `.max_h(h)`, `.w_fit()`, `.h_fit()`,
  `.padding(p)`, `.px(p)`, `.py(p)`, `.pt/pr/pb/pl(p)`, `.gap(p)`, `.child(El)`,
  `.children(iter of El)`.
- Flex/align: `.items_center()` (cross axis; `center_y` alias), `.justify_center()` (main axis),
  `.justify_between()`, `.center()` (both), `.self_center()`, `.self_start()`, `.grow(1.0)`.
- Paint: `.fill(color)`, `.radius(r)`, `.border(width, color)` (in-flow unless `.border_layout()`),
  `.outline(width, offset, color)`, `.box_shadow(Shadow { x, y, blur, spread, color, inset })`,
  `.opacity(a)`, `.clip_rounded(r)`, `.clip_soft(0.0)`.
- Text: `text("…").font(TextStyle).color(c).wrap().truncate().truncate_fade().align(...)`.
  Text is single-line until `.wrap()`. `TextStyle::new(size, weight).lh(line_height).mono()`.
- Accessibility (on any `El`): `.role("button" | "heading" | "image" | "textbox" | "switch" |
  "list" | "listitem" | "navigation" | "dialog" | "tab" | "tablist" | "menuitem" | ... )`,
  `.label("accessible name")`, `.help("tooltip/description")`, `.checked(bool)`,
  `.expanded(bool)`, `.selected(bool)`, `.pressed(bool)`, `.disabled(bool)`, `.level(u32)`,
  `.focusable(true)`, `.a11y_hidden()`, `.on_a11y_action(...)`. Icon-only controls require
  `.label(..)` or `.help(..)`. (rune README "Accessibility"; `El::*` in `crates/rune-el/src/el/a11y.rs`.)
- Interaction: `.on_press(|s: &mut S| ...)` / `.on_press(|s: &mut S, tx: &mut Tx| ...)`
  (`IntoPressHandler`; installing on default `"group"` promotes role to `"button"`).
  `.press_on_return()` (Return activates while focused), `.focus_on_press()`,
  `.on_background_press(...)`, `.on_key(...)`, `.on_key_preview(...)`, `.on_focus_change(...)`,
  `.on_visibility`? (on App). `.focus_ring(...)`, `.focus_fill(...)`, `.focus_border(...)`.
  `.hover_motion(...)`, `.press_motion(...)`.

### 4.2 Position, pins, root & overlay layer

- Current parent is `position: relative` by default, so **`.absolute(x, y)`** (left/top in
  parent's padding box) and **`.pin(left: Option<f32>, top: Option<f32>, right: Option<f32>,
  bottom: Option<f32>)`** work relative to the parent. Also `.absolute_frac(l, t)`,
  `.pin_frac(...)`, `.left_frac/right_frac/top_frac/bottom_frac(f)`.
  (`crates/rune-el/src/el/layout/place.rs:387-460`.)
- `rune_kit::root(base: El, overlays: impl IntoIterator<Item = El>) -> El`
  (`crates/rune-headless/src/lib.rs:681`, re-exported by rune-kit-core): wraps base in a
  full-size `"kit-root"` column and appends overlay elements after it. Overlay builders
  (`Popover`, `Dialog`, `Drawer`, `Sheet`, menus, selects, toasts) push their panels into a
  `Vec<El>` ("layer") passed as `&mut Vec<El>`. View pattern:
  ```rust
  let mut layer: Vec<El> = Vec::new();
  let body = col().w_full().h_full()...;
  // popover.build(&k, &mut layer) etc.
  root(body, layer)
  ```
- FAB placement: root `body` col contains a corner row with
  `.pin(None, None, Some(right + 16.0), Some(bottom + 16.0))`; or put the FAB as the last
  normal child of a full-height column with `justify_end`/padding. Pinned children don't affect
  sibling flow (out-of-flow), so give the scrolling content bottom padding (`pb(bottom + 84.0)`)
  so the FAB doesn't cover text.

### 4.3 Buttons / FAB (no dedicated FAB widget)

- `Button::new("编辑").variant(ButtonVariant::Contrast).control_size(ControlSize::Regular)
  .icon(&ICON).leading(el).trailing(el).label_with(...).pressed(bool).expanded(bool)
  .disabled(bool).skin_with(|skin| ...).on_press(...).build(&k)`
  (`crates/rune-kit-core/src/controls/actions.rs`). Variants: `Neutral, Danger, Warning,
  Outline, Contrast, Submit, Ghost, GhostMuted, GhostFaint, Loading`. `ControlSize` tiers include
  Mini, Small, Regular, Large, ExtraLarge (button heights ~24/28/32/36 by kit metrics; glyph
  4/6pt gap; see `ControlSize` docs). `ButtonSize` is deprecated.
- `IconButton::new(&ICON).variant(IconButtonVariant::{Neutral, Ghost, GhostMuted, Outline,
  Contrast, Submit, Danger, GhostDanger}).control_size(ControlSize::Regular).label("...")
  .help("...").on_press(...).build(&k)`; `IconButton::from_el(el)` / `from_el_with(|ink| el)`
  for custom glyphs; `.label()` mandatory for a11y. (`controls/actions/icon_button.rs`.)
- **FAB = composed element** (from the probe, compiles):
  ```rust
  row().key("fab").role("button").label("编辑").focusable(true).press_on_return()
      .h(56.0).px(20.0).gap(8.0).items_center().radius(28.0).fill(k.c.bg_accent)
      .box_shadow(Shadow { y: 4.0, blur: 14.0, color: rune::Color::BLACK.alpha(0.28), ..Default::default() })
      .child(icon(&ICON_PENCIL, 18.0).color(k.c.submit_fg))
      .child(text("编辑").font(TextStyle::new(15.0, 600.0).lh(20.0)).color(k.c.submit_fg))
      .on_press(|s: &mut State| s.toggle())
  ```
  The `/` button next to it is a 44x44 (48dp touch target recommended on device) circle
  `row().key("slash-btn").role("button").label("插入块").focusable(true).press_on_return()
  .size(44.0, 44.0).center().radius(22.0).fill(k.c.bg_base).border(1.0, k.c.border_base)
  .box_shadow(...).child(icon(&ICON_SLASH, 18.0).color(k.c.text_accent))`.
  Note `k.touch_floor` / 48dp min targets for real touch (kit `metrics.touch_controls`).

### 4.4 Overlays: Popover (slash palette), Dialog, Drawer/Sheet/Menu

**Popover** (`crates/rune-kit-core/src/overlays/popover_widget.rs`) — best fit for the 248pt
slash palette anchored above the `/` button / FAB:

```rust
let trigger_el = Popover::new("slash")          // key
    .trigger(slash_button_el)                   // element whose key anchors the panel
    .open(s.slash_open)                         // bool state
    .placement(Placement::TopEnd)               // 12 placements: Top/Bottom/Left/Right + Start/End
    .gutter(12.0)                               // gap from trigger
    .width(248.0)                               // fixed width (min_width/max_width also exist)
    .padding(8.0)                               // inner body padding (default 12)
    .arrow(false)                               // optional arrow + arrow_size/arrow_inset
    .title("...") / .label("...") / .description("...")
    .on_close(|s: &mut State| s.slash_open = false)
    // .on_close_tx(|s, tx| ...), .close_on_escape(true), .focus_return(true),
    // .non_blocking_dismiss(false), .modal_wheel_outside(false),
    // .surface_fill(color), .backdrop_blur(sigma), .shadows(vec)
    .child(item1).child(item2)...
    .build(&k, &mut layer)                      // -> El (the keyed trigger element), pushes panel
                                                // + dismiss scrim into `layer` when open
```
- `.build` returns the trigger element (must be mounted in the body); panel key defaults
  `"{key}-content"`, trigger anchor key `"{key}-trigger"` (set in `trigger_el()`).
- Built-in dismiss/outside-click: pushes a scrim that dismisses on press outside, calls
  `on_close`; `close_on_escape` defaults to `k.popover_escape`; `focus_return` returns focus to
  trigger. `non_blocking_dismiss(true)` drops the scrim (observer-only). `exclude_anchor_press`
  default true so pressing the trigger toggles instead of scrim-closing.
- Alternatives: `Popover::build_trigger(&k)` + `.build_overlay(&k, &mut layer)` for clipped/memo
  subtrees; `.anchor_key("other")`, `.anchor_rect([x,y,w,h])`, `.at(x, y)` (popover at point,
  virtual anchor `"{key}-point"`).
- Low-level surface helpers (`overlays/popover.rs`):
  `popover::anchored(&k, content_el, anchor_key, Placement, gap) -> El`,
  `popover::anchored_rect(&k, content_el, [x,y,w,h], Placement, gap)`,
  `popover::raised(&k, el, radius)` (style a panel), `popover::fit(...)`. Push results into
  `layer`.

**Dialog** (`overlays/dialog.rs`, `overlays/dialog/builder.rs`):
`Dialog::new(key, title).open(bool).modal(true).role("dialog").child(el).width(360.0)
.height(480.0)/.fit().body_padded(true).body_scrollable(true).header(true)
.header_action(el).footer(footer_el).close_button(true).click_outside(true)
.on_close(|s| ...).build(&k, &mut layer)`. Good for confirmations / image preview lightbox.
`Dialog::alert(key, title)` shorthand.

**Others** (`overlays/`): `Menu`/`MenuItem`/`context_menu` (keyboard nav, submenus, checkbox/radio
items), `Select`, `Combobox`/`PopupList` (virtualized fuzzy listbox), `HoverCard`, `Tooltip`,
`Toast`/`ToastRegion`, `Sheet` (bottom sheet with detents; `SheetState`), `Drawer` (edge swipe;
`DrawerState`) — Drawer/Sheet state structs live in `rune_headless` / re-exported; builders need
`.build(&k, cx, &mut layer)` (Drawer/Sheet take `&Cx<S>`). For the 书房 slash menu, custom rows
in a Popover (icon square + label + mono syntax hint) give exact control vs `Menu`.

### 4.5 Scrolling

- `col().grow(1.0).min_h(0.0).scroll(ScrollSpec::default())` — vertical scroll viewport
  (`El::scroll(spec)`; `ScrollSpec { stick_bottom: bool }`, `ScrollSpec::stick_bottom()`).
- `.scroll_x()`, `.scroll_xy()`, `.scroll_edge_fade(..)`, `.scroll_fade(ScrollFade::strength(12.0))`,
  `.scroll_bar(true)`, `.scroll_bar_styled(ScrollBarStyle::from_kit(&k))`,
  `.scroll_resize_proportion(true)` (preserve scroll proportion on resize), `.scroll_anchor(...)`.
- `.sticky_top()` / `.sticky_bottom()` pin headers during paint/hit-test.
- `ScrollOverflow` kit component for sideways strips with chevrons.
- Scrollable areas need a bounded height; see §3.5 rule.

### 4.6 Lists / tree / table (v1 file browser doesn't need Tree)

- **File browser (设计: grouped cards)**: simplest is a single `col().scroll(...)` with folder
  section headers + card rows (`row().role("button").label(file).fill(paper).border(1.0,
  border).radius(14.0).padding(12)`); state = list of folders/files from SAF. For very large
  folders use `El::virtual_rows(count, row_height_or_measure, key_fn, view_fn)` (see rune README
  `GrowthSpec::default().virtual_rows(1_000, 24.0, |s, i| key, |s, i| el)`), or the kit's
  `Tree`/`FileTree`.
- **`TreeModel<T>`** (`crates/rune-kit-core/src/tree.rs`): `new()`, `insert(parent, id, data)`,
  `insert_branch`, `get/get_mut`, `children`, `parent`, `expand_all`, `set_expanded(id, bool)`,
  `toggle`, `select(id)`, `selected()`, `set_selected`, `cursor`, `filter(|n| ...)`,
  `clear_filter`, `visible_len`, `begin_edit`, `take_edit`, `sort_by`, etc.
  `Tree::new(|s| &s.files, |s| &mut s.files, label).name("...").row(|n, row| TreeItem::file(n,
  row)...).scroll_bar(true).on_menu(...).build(s, &k)` (virtualized, ARIA tree).
  `FileTree::new().compact_folders(true).dirs_first(true).key("files")
  .dirs([...]).build(files: IntoIterator<Item=(path, D)>) -> TreeModel<FileNode<D>>`;
  `FileNode<T> { name, path?, data: Option<T>, .. }`, `natural_cmp`. Example
  `crates/rune-kit/examples/tree.rs` (50k nodes fast).
- **Table** (`feature table`): `Table` + `TableState` + `TableColumn` (sticky resizable headers,
  sorting, selectable cells, frozen/virtual columns, `scroll_bar`, 100k+ rows). Not needed v1.
- `List` / `ListRow` / `Card` / `Badge` / `Callout` / `Divider::horizontal()` / `Accordion` /
  `Collapsible` are available in `rune_kit`.

### 4.7 Icons, glyphs

- `rune::Icon { name: &'static str, view: f32, body: &'static str }` (`crates/rune-text-types/src/icon/mod.rs`)
  — `body` is an SVG fragment using `currentColor` (paths/circles/rects; e.g.
  `r#"<path d="..." stroke="currentColor" stroke-width="1.8" stroke-linecap="round" fill="none"/>"#`),
  `view` = square viewBox size. `Icon::svg(name, "<svg ...>…</svg>")` for full SVG.
- Render: `rune::icon(&ICON, 18.0).color(color)` (tint with `.color`); inside `Button::icon(&ICON)`
  / `IconButton::new(&ICON)` the component tints automatically. App-specific icons can simply be
  `static ICON_*: Icon` in the app crate (probe does this) — no asset pipeline needed.
- Kit built-in glyphs: `k.glyph.{check, check_small, chevron_down, chevron_up, caret_right,
  triangle_down, triangle_right, close, clear, copy, search, lock, eye, eye_off, circle_x, dash}`
  (defaults `rune_kit::glyphs::DEFAULT`; module `glyphs::{CHECK, CHECK_SMALL, CHEVRON_DOWN,
  CHEVRON_UP, CARET_RIGHT, TRIANGLE_DOWN, TRIANGLE_RIGHT, CLOSE, COPY, SEARCH, CIRCLE_X, LOCK,
  EYE, EYE_OFF, DASH, MIC, KEYBOARD, EYEDROPPER, CURSOR_TEXT, ARROW_RIGHT, SPARKLE, STAR,
  STAR_FILLED, MINUS, PLUS, CLOCK, CALENDAR, CHEVRON_LEFT, CHEVRON_RIGHT, CHEVRONS_LEFT/RIGHT,
  INFO, WARNING, CIRCLE_CHECK, RESIZE_GRIP}`).
- Larger catalog reference: `themes/opencode/src/icons.rs` (173 static `Icon`s generated from
  OpenCode's UI; copy the geometry patterns if useful, colours are `currentColor`). For 书房's
  line icons (file/folder/back/more/pencil/eye/slash/tabs/fold/image) define 1.8px-stroke
  `Icon`s in the app.

### 4.8 Autosave timing / 600ms debounce / flush on background

- `AppSpec.poll: Option<fn(&mut S, f64, &mut Tx) -> bool>` (or `App::poll`), dt = seconds since
  start (virtual/headless when applicable); return `true` when state changed.
- `Tx::wake_after(Duration)` ("Wake the app's poll hook after an unscaled duration"),
  `Tx::wake_at(due f64)` (Tx::clock seconds), `Tx::request_poll` from live-only handlers;
  `Tx::instant()` snaps updates.
- Pattern: in `TextArea.on_change`: set `s.dirty = true; s.due = now + 0.6; tx.wake_after(
  Duration::from_millis(600));`; in `poll(s, t, tx)`: if `t >= due` and snapshot differs from
  last-written, capture snapshot + handle and hand off via `rune::task::spawn` (off UI thread)
  to write through SAF; bump state/seq to clear "保存中…" → "已保存". Compare text before
  writing to skip no-op saves. Serialize writes (generation counter; drop outdated results).
- Flush on background: `App::on_visibility(fn(&mut S, bool, &mut Tx))` (window off-screen/back)
  and `App::on_focus(fn(&mut S, bool, &mut Tx))` (native focus transitions); `App::on_close`.
  Verify Android pause mapping on a real device (no device here).
- Since native writes may need JNI, do them on the UI thread or a daemon-attached worker; see
  §5.3 for thread constraints.

---

## 5. Android

### 5.1 Architecture & app entry point

- `ANDROID.md` (repo root). Rune runs natively: Kotlin host `dev.rune.RuneActivity`
  (`android.app.Activity`, **no AndroidX**) + `dev.rune.RuneView` (`SurfaceView` + Choreographer
  driving `ANativeWindow`) ↔ Rust platform host (`crates/rune/src/platform/android/`) via JNI.
- App crate: `[lib] crate-type = ["cdylib", "rlib"]`, `src/lib.rs`:
  ```rust
  pub use app::start;
  rune::android_main!(app::start);
  ```
  `android_main!` (`crates/rune/src/lib.rs:1073`) emits `#[unsafe(no_mangle)] pub unsafe extern
  "system" fn JNI_OnLoad(vm, _reserved) -> i32` calling `rune::__android::jni_on_load(vm, entry)`,
  which registers all `RuneView` native methods and stores the `JavaVM*` in Rune's shared Android
  bridge. `start()` runs `App::new(AppSpec::new(...)).run()`.
- Manifest requirements (`rune new --android` template in `crates/rune-cli/src/new.rs`):
  ```xml
  <manifest xmlns:android="http://schemas.android.com/apk/res/android"
      package="dev.rune.<pkg>" android:versionCode="1" android:versionName="0.1.0">
    <uses-sdk android:minSdkVersion="26" android:targetSdkVersion="35" />
    <application android:label="…" android:theme="@android:style/Theme.DeviceDefault.NoActionBar"
                 android:hasCode="true">
      <activity android:name="dev.rune.RuneActivity" android:exported="true"
          android:hardwareAccelerated="false" android:windowSoftInputMode="adjustNothing"
          android:configChanges="orientation|screenSize|screenLayout|smallestScreenSize|uiMode|keyboard|keyboardHidden|navigation|density|fontScale|locale|layoutDirection">
        <meta-data android:name="dev.rune.lib_name" android:value="<crate_lib_stem>" />
        <intent-filter><action android:name="android.intent.action.MAIN"/>
          <category android:name="android.intent.category.LAUNCHER"/></intent-filter>
      </activity>
      <!-- optional providers: RuneClipboardProvider / RuneShareProvider -->
    </application>
  </manifest>
  ```
  `dev.rune.lib_name` = your cdylib stem (`amarkdown` for crate `amarkdown`; hyphens → `_`).
  `hardwareAccelerated="false"` must be on `<activity>`, not `<application>`.
  `default-features = true` in `Cargo.toml` for `rune` (probe requirement for path dep).
- `AppSpec` + App: `App::new(AppSpec::new("AMarkdown", (360.0, 800.0), State::default, view)).run()`
  — on Android the window size is the device surface; `view` uses `cx.safe_area()` and
  `cx.keyboard_inset()` for edge-to-edge padding.

### 5.2 Build story (Gradle-free)

`rune new <dir> --android [--rune-path <rune-src>]` scaffolds `Cargo.toml`, `rune.toml`,
`AndroidManifest.xml`, `src/{main.rs,lib.rs,app.rs,view.rs}` (`crates/rune-cli/src/new.rs`).
`rune android build` / `run` (`crates/rune-cli/src/android/*`) pipeline:

1. Toolchain discovery (`android/toolchain.rs`): needs `ANDROID_HOME`/`ANDROID_SDK_ROOT` with a
   platform (`platforms/android-*`, `android.jar`) and build-tools (`aapt2`, `d8`, `zipalign`,
   `apksigner`), NDK (`ANDROID_NDK_LATEST_HOME`/`ANDROID_NDK_HOME`/`$SDK/ndk/*`), JDK
   (`java`, `javac`, `keytool`), and **`kotlinc`** (+ `kotlin-stdlib.jar` under
   `$KOTLIN_HOME/lib/` or relative to `kotlinc`). Missing `kotlinc` is a hard error.
2. Cargo builds cdylib for the ABI target (`aarch64-linux-android`, `armv7-linux-androideabi`,
   `x86_64-linux-android`, `i686-linux-android`) with NDK clang via env
   `CC_<target>=<ndk clang>`, `AR_<target>=llvm-ar`,
   `CARGO_TARGET_<TARGET>_LINKER=<ndk clang>` (min SDK default 26; choose e.g.
   `aarch64-linux-android26-clang`). Checks the `.so` (`scripts/check_android_so.py`: requires
   `JNI_OnLoad` export, TLS keys ≤ 24, DT_NEEDED sanity).
3. `aapt2 link -I android.jar --manifest AndroidManifest.xml -o unaligned.apk` (+ resources from
   `res` dir via `aapt2 compile --dir`).
4. `kotlinc -cp android.jar -jvm-target 11 -d classes.jar \
   <rune-src>/crates/rune/android/src/main/java/dev/rune/*.kt <your extra sources>`
   Extra sources come from `--source <dir|file>` (repeatable) or `[android] sources =
   ["android/src"]` in `rune.toml` / `[package.metadata.rune.android]`; `.java` sources go
   through `javac` against `android.jar` + compiled Kotlin classes. Thus **custom Kotlin SAF
   bridge files are first-class** without touching Rune's host dir. Same for `res = "android/res"`.
5. `d8` (or R8 with `--minify`/`--compact`) converts `classes.jar` + `kotlin-stdlib.jar` to
   `classes*.dex`; packages `lib/<abi>/*.so` (default `llvm-strip --strip-debug`, stored
   uncompressed 16 KiB aligned).
6. `zipalign -P 16 4` then `apksigner` with debug keystore (auto-generated via `keytool`:
   alias `androiddebugkey`, pass `android`) or `--keystore/--store-pass/...` for release.
   `sign.rs` explicitly errors if zipalign lacks `-P 16` ("Install Android SDK Build-Tools
   35.0.0 or newer").
- `rune android run [--serial <id>] [--inspect-socket ...] [--no-launch]` builds, installs via
  `adb install -r`, launches `dev.rune.RuneActivity` (or `--activity`). Live inspection over
  `adb forward tcp:9222 localabstract:rune-inspect` + `rune inspect` (debug builds only).
- `rune.toml [android]` keys (`crates/rune-cli/src/android/config/mod.rs`): `package, features,
  no_default_features, release, strip, keep_debug_symbols, compress_native_libs, minify,
  compact, proguard_rules, abis, split_per_abi, manifest, res, sources, rune_kotlin_dir, min_sdk,
  compile_sdk, out_dir, lib_name, activity, keystore, key_alias` (+ pass via env).
- No Gradle needed; `scripts/android-run.sh` is a repo-internal equivalent for examples.

### 5.3 Thin Kotlin SAF bridge — concrete design

**Why custom**: Rune's `Tx::pick_file`/`pick_files`/`pick_save_file` use `ACTION_OPEN_DOCUMENT`
and return `FileHandle`s backed by `ContentResolver.openFileDescriptor(..).detachFd()`
(read/write per-file, ANDROID.md "Document picker"), but `open_folder` is **refused on Android**
(`FileDialogError`) and there is no tree-URI API. AMarkdown needs a persisted SAF **tree URI**
(`ACTION_OPEN_DOCUMENT_TREE`), directory listing via `DocumentsContract`, and read/write bytes
for files inside it.

**Kotlin side** (e.g. `android/src/dev/amarkdown/SafBridge.kt` + `MainActivity.kt`):

```kotlin
package dev.amarkdown

import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.provider.DocumentsContract
import dev.rune.RuneActivity

class MainActivity : RuneActivity() {
    override fun onCreate(savedInstanceState: android.os.Bundle?) {
        super.onCreate(savedInstanceState)
        SafBridge.bindActivity(this)
        SafBridge.loadPersistedTree(this)
    }
    override fun onDestroy() {
        SafBridge.unbindActivity(this)
        super.onDestroy()
    }
    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        if (requestCode == SafBridge.REQUEST_PICK_TREE) {
            SafBridge.onTreePicked(this, resultCode, data)   // persists permission + uri
            return
        }
        super.onActivityResult(requestCode, resultCode, data) // Rune's own codes 0x5255..0x5267
    }
}

object SafBridge {
    const val REQUEST_PICK_TREE = 0x5240   // outside Rune's ranges (0x5255-0x5267)
    private var activity: Activity? = null
    fun bindActivity(a: Activity) { activity = a }
    fun unbindActivity(a: Activity) { if (activity === a) activity = null }

    /** Launches ACTION_OPEN_DOCUMENT_TREE; returns false if no activity. */
    fun pickTree(): Boolean {
        val a = activity ?: return false
        val intent = Intent(Intent.ACTION_OPEN_DOCUMENT_TREE).apply {
            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION or
                     Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION)
        }
        return try { a.startActivityForResult(intent, REQUEST_PICK_TREE); true }
        catch (e: Exception) { false }
    }

    fun onTreePicked(a: Activity, resultCode: Int, data: Intent?) {
        if (resultCode != Activity.RESULT_OK || data?.data == null) return
        val uri = data.data!!
        a.contentResolver.takePersistableUriPermission(
            uri,
            Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION
        )
        a.getSharedPreferences("amarkdown", 0).edit().putString("tree_uri", uri.toString()).apply()
        // notify Rust (either a native JNI callback or store + let Rust poll `currentTree()`)
        nativeTreeChanged(uri.toString())
    }
    // external funs in this object: Kotlin `external` + System.loadLibrary already done by RuneView
    private external fun nativeTreeChanged(uri: String)

    // Directory listing -> UTF-8 JSON ByteArray (avoids Modified-UTF-8 pitfalls for zh-CN names)
    fun listJson(treeUri: String, docId: String?): ByteArray { ... }
    fun readBytes(treeUri: String, docId: String): ByteArray { ... }
    fun writeBytes(treeUri: String, docId: String, bytes: ByteArray): Boolean { ... }
    fun createFile(treeUri: String, parentDocId: String, mime: String, name: String): String? { ... }
    fun persistedTree(): String? { ... }
}
```
- Listing: `val childrenUri = DocumentsContract.buildChildDocumentsUriUsingTree(treeUri,
  DocumentsContract.getTreeDocumentId(treeUri))`; query projection
  `[COLUMN_DOCUMENT_ID, COLUMN_DISPLAY_NAME, COLUMN_MIME_TYPE, COLUMN_SIZE,
  COLUMN_LAST_MODIFIED]`; `buildDocumentUriUsingTree(treeUri, docId)` for each entry;
  directories have `MIME_TYPE == DocumentsContract.Document.MIME_TYPE_DIR`; read via
  `contentResolver.openInputStream(docUri)`; overwrite via `openOutputStream(docUri, "wt")`.
  Tree root docId = `getTreeDocumentId`; relative paths = parent docId + child docId. Store
  docIds (stable per tree) or walk paths each listing (simplest v1: Rust model = folders/files
  keyed by docId, with display names & sizes; extension `.md` filter).
- Bundle the Kotlin files via `rune.toml [android] sources = ["android/src"]`; manifest
  `android:name="dev.amarkdown.MainActivity"` (keep `<meta-data dev.rune.lib_name
  android:value="amarkdown"/>`, `hardwareAccelerated="false"`, `windowSoftInputMode=
  "adjustNothing"`, theme, configChanges). `RuneActivity.runeView` is `protected`, so a subclass
  can hook `runeView` if needed; `onActivityResult` MUST delegate other request codes to
  `super` (or Rune's document/photo/share/presence results break). Subclassing is supported
  (`open class RuneActivity`, `protected open fun …`).
- Keep the tree URI string in SharedPreferences (app-private) or a file under
  `rune::android::files_dir()`; re-validate on startup with
  `contentResolver.persistedUriPermissions.any { it.uri == treeUri && it.isReadPermission }`.

**Rust ↔ Kotlin JNI directions**:

- **Kotlin → Rust (results, callbacks)**: Rust exports `#[unsafe(no_mangle)] pub extern "system"
  fn Java_dev_amarkdown_SafBridge_nativeTreeChanged(env: *mut JNIEnv, _cls: jclass, uri:
  jstring)` (name mangling from package/class/method). These are resolved on first call by JVM
  and coexist with Rune's `JNI_OnLoad` (which registers only `dev.rune.RuneView` and a few
  `dev.rune.*` natives). Decode jstrings as UTF-16 (`GetStringChars`) or pass UTF-8
  `jbyteArray` for JSON/file bytes; avoid relying on Modified UTF-8 for arbitrary names.
  Store results in a Rust-side queue/static (or `rune_core::android_jni` host state) and
  request a repaint/`tx` update if needed.
- **Rust → Kotlin (pick tree, list, read, write)**: `rune::android` public surface is minimal
  (`files_dir`, `cache_dir`, `set_app_dirs`, widget triggers, doc-hidden `jni_on_load`), so use
  `rune-core` directly (same path/git rev; add `rune-core = { path = ".../crates/rune-core" }`):
  - `rune_core::android_jni::notify_vm() -> *mut c_void` returns the recorded `JavaVM*`
    (`crates/rune-core/src/android_jni.rs:635`; set in Rune's `JNI_OnLoad`).
  - `rune_core::android_jni::with_attached_env::<Ops, R>(vm, |env: *mut c_void| ...)` attaches
    the calling thread as daemon if needed and caches attachment (needs an `Ops: JniInvokeOps`
    impl over `rune_core::android_ffi::JNIInvokeInterface_`; Rune's own impl
    `RuneJniOps` in `crates/rune/src/platform/android/bridge/attach.rs` is private — either
    replicate (~50 lines: GetEnv/AttachCurrentThread/AttachCurrentThreadAsDaemon/
    DetachCurrentThread) or add the `jni` crate (`JavaVM::from_raw(vm.cast())` +
    `attach_current_thread`)).
  - `rune_core::android_ffi` exposes full JNI 1.6 raw tables/types: `JNIEnv` = `*const
    JNINativeInterface_` with `FindClass`, `GetStaticMethodID`, `CallStaticObjectMethodA`,
    `CallStaticBooleanMethod`, `NewStringUTF`, `GetStringUTFChars`, `NewByteArray`,
    `SetByteArrayRegion`, `GetByteArrayElements`, `ExceptionCheck`, `ExceptionClear`,
    `DeleteLocalRef`, etc., plus `jclass`, `jmethodID`, `jstring`, `jbyteArray`, `jvalue`,
    `JavaVM`, `JNI_VERSION_1_6`.
  - Simplest call shape: cache `global ref` to `dev/amarkdown/SafBridge` (from the UI thread or
    first call; cache static method IDs once), copy `ctx` into a `jbyteArray` (UTF-8 JSON for
    list/read results; `jbyteArray` for file bytes), call static method returning `jbyteArray`
    or `jboolean`, copy back with `GetByteArrayRegion`, clear exceptions. `SafBridge` is a Kotlin
    `object`; its static methods are on class `dev.amarkdown.SafBridge` (companion instance
    `SafBridge.INSTANCE` plus `@JvmStatic` methods if you want plain static; annotating methods
    with `@JvmStatic` makes `GetStaticMethodID` work directly — do that).
  - Threading: `SafBridge.pickTree()` starts an Activity result → call on UI thread (Rune event
    handlers run on UI thread; `rune::task::spawn` is a worker thread). ContentResolver I/O can
    run on either; attaching worker threads via `with_attached_env` is supported (Rune itself
    calls clipboard on a worker). Avoid `FindClass` on background threads unless you use the
    system class loader (FindClass in JNI uses the caller's class loader; cache class refs
    on the UI thread from your native callback first — recommended: cache `SafBridge` global
    class ref when `nativeTreeChanged`/init runs on UI thread).
  - Rust → Kotlin test seam: put a `SafStore` trait in core (`list/read/write` returning
    `Vec<u8>`), implement it in `#[cfg(target_os = "android")]` via the JNI bridge and in tests
    via a temp-dir fake — keeps core platform-independent per design Q12.

### 5.4 Local environment inventory & APK feasibility (checked 2026-12-24)

| Item | Found | Notes |
|---|---|---|
| Host | Debian 13 (trixie) userland on aarch64 Android device (Xiaomi 25128PNA1C, `getprop sdk 37`), `uname -m` = aarch64 |  |
| Rust | `rustc/cargo` default 1.98.1; **1.99.1 toolchain installed**; nightly installed | **Use `cargo +1.99.1`** for rune path/git deps (1.98.1 fails workspace-inheritance manifest parse). Targets installed: `aarch64-linux-android`, `armv7-linux-androideabi`, `aarch64-unknown-linux-gnu` (NOT `x86_64-linux-android`) |
| Android SDK | `ANDROID_HOME=/root/Android/Sdk` | platforms: **android-34**; build-tools: **34.0.0**; ndk: **27.0.12077973**; platform-tools (`adb`); cmdline-tools (`sdkmanager`, `avdmanager`) |
| NDK prebuilt | `/root/Android/Sdk/ndk/27.0.12077973/toolchains/llvm/prebuilt/linux-x86_64` | x86_64 binaries under box64 on aarch64 host — cross-compile link **unverified**; `[BOX64] Error: Symbol nftw not found…` printed by `zipalign`/`aapt2` x86_64 binaries (they still run) |
| JDK | OpenJDK 21 (`java`, `javac`, `keytool`) at `/usr/lib/jvm/java-21-openjdk-arm64` |  |
| Kotlin | **`kotlinc` NOT installed** (no `KOTLIN_HOME`) | hard requirement of `rune android build`; download `kotlin-compiler-2.0.21.zip` (85.8 MB) from GitHub via gh-proxy → works (HTTP 200), or Maven Central reachable. Extract to e.g. `/tmp/opencode/kotlin`, set `KOTLIN_HOME`; Gradle 8.14.5 at `/opt/gradle-8.14.5` ships `kotlin-compiler-embeddable-2.0.21.jar` + `kotlin-stdlib-2.0.21.jar` (possible wrapper hack, untested) |
| Gradle | 8.14.5 installed (`/usr/local/bin/gradle`, `/opt/gradle-8.14.5`) | Not needed by Rune; no Android Gradle Plugin cached (Google Maven reachable) |
| adb | `/root/Android/Sdk/platform-tools/adb`; daemon starts; `adb devices` = empty | no device/emulator attached — cannot install/run or test soft keyboard |
| Network | crates.io downloads OK (probe built rune), static.crates.io OK, GitHub via `gh-proxy` OK, repo1.maven.org OK, dl.google.com/android/maven2 OK | `rune-src` itself is a snapshot without `.git`; git dep probe built via GitHub (1m19s) |
| Build-tools 34 zipalign | Help shows only `-f -p -v -z` (no `-P 16`); `rune-cli` `sign.rs` errors "zipalign does not support -P 16 … Install Build-Tools 35.0.0 or newer" | need `sdkmanager "build-tools;35.0.0"` (network) or platform 35 too for targetSdk 35; `--compile-sdk 34` flag exists |
| Disk/exec | `/mnt/sdcard` is `noexec` (cargo build scripts failed with EACCES there: probe `build-nightly.log`); **use `CARGO_TARGET_DIR=/tmp/opencode/...`** | probe's successful build used `/tmp/opencode/rune-probe-target` |

**Verdict for ticket 03**: 
- Rust/UI/headless work is feasible now: `cargo +1.99.1 test` / headless `Runtime` frames with a
  path dependency works (probe compiled `rune` in ~1m35s cold, then 12s test build; demo probe
  under way). Build target dir must be on `/tmp`.
- Full APK build is *probably* feasible but requires a toolchain bring-up: install Kotlin CLI
  (network) + build-tools 35 (network, `sdkmanager`; accept licenses already present?) + verify
  NDK x86_64 clang under box64 (or install an aarch64 NDK build?) + no device to run it. No
  emulator/device via adb. Budget a timeboxed spike; don't make ticket 03 acceptance depend on
  device install unless a device is provided. Headless desktop render tests remain the main
  verification seam per spec Q19.

### 5.5 Working cargo setup (verified by probe & demo)

- Minimal app crate outside rune-src:
  ```toml
  [package]
  name = "amarkdown-kit-demo"
  version = "0.1.0"
  edition = "2024"
  [dependencies]
  rune = { path = "/mnt/sdcard/Download/rune-src/crates/rune", default-features = true }
  rune-kit = { path = "/mnt/sdcard/Download/rune-src/crates/rune-kit",
               default-features = false, features = ["syntax", "markdown"] }
  # on Android also: rune-core = { path = ".../crates/rune-core" }
  [profile.dev]
  debug = 0
  incremental = false
  ```
  `default-features = true` on `rune` is what made path resolution pass under `+1.99.1` in the
  other probe; for the final app prefer the pinned git rev + `[patch.crates-io]` as `rune new`
  generates (see `crates/rune-cli/src/new.rs` `render_cargo_toml_with_options`), or a pinned
  path while developing locally.
- Run: `CARGO_TARGET_DIR=/tmp/opencode/<app>-target cargo +1.99.1 test`.
- Headless test seam:
  ```rust
  let env = Env { system_dark: true, scale: 2.0 };
  let mut rt = Runtime::new(State::default(), view, (360.0, 800.0), env);
  rt.frame(0.0);
  assert!(rt.find("slash-btn").is_some());
  rt.pointer_down(x, y); rt.pointer_up(x, y); rt.frame(1.0/60.0);
  ```
  `Runtime::presented("key") -> Option<([f32;4], ..)>` gives laid-out rects (`tests` in
  `rune-probe/hello/tests/headless_api.rs`). `rt.accessibility_json()` /
  `rt.accessibility_action` for a11y. CLI: `cargo run -- --snap out.png --scene on` etc.

---

### 5.6 Android system back gesture (verified against Rune `0fd8df2`)

- Android system Back (`onBackPressed` on API < 34, `OnBackInvokedCallback`/`OnBackAnimationCallback` on 33/34+)
  is routed by `RuneActivity`/`RuneView` into Rune's Rust host as `Event::BackPressed`/predictive back events.
- On `Committed`, `crates/rune/src/platform/android/stack.rs::handle_back_gesture` tries live topmost
  `El::on_back_gesture` handlers, then `App::on_back_gesture`; if neither consumes it, it delivers
  `Key::Escape`, then stacked-page close/pop, and finally returns `BackOutcome::Unhandled` so the
  Activity finishes (the app exits to the launcher).
- An app that only sets `AppSpec.on_key` and maps no back handler therefore exits on system back from
  its root screen even when the UI has in-app back buttons. Install
  `App::new(spec).on_back_gesture(|s, ev, tx| ...)` and consume `Committed` to perform in-app
  navigation; return `false` on the library root so the system handles exit normally.
- For predictive back, consume `Started`/`Progressed`/`Cancelled` to keep ownership of the gesture;
  on `Committed` dismiss reading mode/top overlay first, then flush-and-return to the library.
- Headless regression seam: `rt.back_gesture(BackGestureEvent::Committed)` returns whether a handler
  consumed it; `rune::BackGestureEvent::{Started, Progressed, Cancelled, Committed}` is available in
  the public crate exports (see `tests/headless_back_gesture.rs`).

## 6. Gotchas checklist

1. **`cargo +1.99.1` required**; target dir on `/tmp` (noexec on /mnt/sdcard). Default cargo
   1.98.1 will blame `rune-codecs` default-features.
2. **`markdown` feature is not in `rune-kit` defaults** — enable `features = ["markdown"]`
   (plus `syntax`; add `mermaid`/`math` only if needed).
3. **Custom fence callbacks are `'static`, state-less, Fn** — capture values (colors, text
   styles) or shared handles, not `&State`. Returned element gets no automatic key/margins.
4. **Info string: only first word exposed** (`lang`), split on whitespace/comma. Filename/title
   /hl args in the fence info line are unreachable via hooks; use body convention or source
   pre-transform.
5. `Markdown::new` takes `impl Into<String>` (copies). Don't rely on borrowed source.
6. `Markdown` custom renderers/code frames disable internal code-block memoization; acceptable
   for v1 whole-doc rendering.
7. `TextArea` Return default is submit — `.return_inserts_newline(true)` mandatory. Plain
   Return then inserts `\n`; Ctrl/Cmd+Return submits; IME composition still owns Return.
8. `TextEdit::insert` replaces selection and moves caret; load files via `replace_text` (caret
   to end, clears history). Direct `.text` mutation doesn't update marks/history.
9. Scrolling: `.scroll()` needs bounded height and `.min_h(0.0)` along every grown flex column
   ancestor; otherwise collapses to 0pt.
10. In a `col()`, `.center_y()`/`.items_center()` center **horizontally** (cross axis); use
    `.justify_center()` for vertical. No shrink by default: use `.shrink()`, `.truncate()`,
    `.min_w(0.0)` for text rows; single-line text until `.wrap()`.
11. Icon-only buttons require `.label(..)`/`.help(..)`; interactive custom rows should set
    `.role("button").label(..).focusable(true).press_on_return()`.
12. Popover `.build(&k, &mut layer)` returns the trigger; mount it in the body, and return
    `root(body, layer)` as the window's root. Outside-click dismissal needs `.on_close` to
    actually clear state. Panel size defaults to min/max metrics unless `.width(248.0)`.
13. Theme is read via `Kit` per build; changing palette requires new `Kit` in view (automatic on
    system dark change). `KitTheme` is only needed for subtree-scoped caching.
14. CJK glyphs come from Android system font fallback (`fonts.xml`), mark language with
    `El::lang("zh-Hans-CN")`; headless Linux pixel tests may lack CJK fonts.
15. Android manifest: `hardwareAccelerated="false"` on `<activity>`; `windowSoftInputMode=
    "adjustNothing"`; `dev.rune.lib_name` = lib stem; `configChanges` includes `uiMode`.
    Custom Activity subclass must `super.onActivityResult(...)` other request codes
    (Rune owns 0x5255–0x5267).
16. `rune android build` needs `kotlinc` + `kotlin-stdlib.jar`; build-tools 34.0.0's zipalign
    lacks `-P 16` → needs 35.0.0+. `open_folder` picker isn't supported on Android — custom
    SAF Kotlin bridge required for tree URI. `Tx::pick_file` returns content://-backed
    handles (fd-based).
17. JNI: don't call `FindClass` on background threads; cache class/method IDs (global refs) on
    UI thread. Use UTF-8 `jbyteArray` for file bytes/JSON names; avoid Modified-UTF-8 for
    binary. `rune_core::android_jni::notify_vm()` only valid after `JNI_OnLoad` (app started
    through RuneView/`android_main!`).
18. `rune::android` public API is small (dirs + widget triggers + hidden `jni_on_load`); use
    `rune-core` for JavaVM/JNI/ffi or the `jni` crate.
19. No adb device/emulator attached here; soft keyboard / IME / SAF on-device verification
    cannot be done locally without a device.
20. Theme crate `rune-theme-opencode` is brand-specific (OpenCode): don't use its palette/icons;
    only reference it for structure.
21. **`Markdown::windowed(true)` stack overflow (verified on Rune `0fd8df2`, 2026-12-31)**:
    enabling `.windowed(true)` in `markdown_rendered` (even for small block documents)
    reproducibly crashed `tests/headless_instant_writing.rs::enter_splits_paragraph_and_continues_lists_and_tasks_with_undo_redo`
    with `fatal runtime error: stack overflow, aborting`; removing it restored all 17 tests.
    Keep `windowed` off and wrap long instant-preview documents in an outer `El::virtual_rows`
    list instead; re-verify before enabling if a future Rune upgrade changes `windowed`.

---

## 7. Files produced

- `/tmp/opencode/amarkdown-research/rune-kit-and-android.md` — this document.
- `/tmp/opencode/amarkdown-research/rune-kit-demo/Cargo.toml`, `src/main.rs` — **compile- and
  headless-test-verified probe**. `cargo +1.99.1 test` (12s incremental, target dir on /tmp):
  `test tests::renders_both_schemes_fab_and_slash_popover ... ok` (0.99s). It renders light +
  dark frames, taps the pinned FAB (`rt.find("fab")` → `pointer_down/up` → frames) and asserts
  `Mode::Edit`, then taps `slash-btn` and asserts the 248pt `Popover` mounted `slash-content`
  and its first item `slash-tabs`. Verified compile surface: `study_kit` palette overrides,
  `Markdown::new + style + selectable + missing_image + fence_renderer("tabs", …) + build(&k)`,
  `MarkdownStyle` builders (`.code_block/.code_block_radius/.body_font/.heading_font/
  .heading_margin/.link`), `TextArea` chain (`label/rows/width/auto_grow/return_inserts_newline/
  scroll_bar/on_edit/on_change/on_key_preview`), `TextEdit::insert`, pinned `row().pin(..)` FAB
  with `box_shadow`/`icon`/`press_on_return`, `Popover` chain `.build(&k, &mut layer)`,
  `root(body, layer)`. Logs: `/tmp/opencode/amarkdown-research/demo-check.log`,
  `demo-test.log`.
  - Keys: `Popover` panel `"{key}-content"` = `slash-content`, trigger anchor `slash-trigger`;
    `TextArea` inner editable key is `input`; `root()` itself is keyed `kit-root`.
  - Headless test gotcha: writing `rt.state` directly before `frame()` didn't commit the open
    popover in our first attempt; drive interactions through pointer events at
    `rt.find("key")` coordinates (`rt.pointer_down(x, y); rt.pointer_up(x, y); rt.frame(dt)`),
    as the other probe does. Also `TextEdit` starts focused=false; click/focus the TextArea in
    tests before sending keys.
- Useful upstream examples: `crates/rune-kit/examples/rich_editor.rs` (TextArea/TextEdit rich),
  `examples/tree.rs` (Tree/FileTree/filter), `examples/diff.rs`, `examples/table.rs`,
  `examples/kit-gallery/src/stories/markdown.rs`, `examples/kit-gallery/src/main.rs`
  (`--kit neutral`, `--theme dark`), `themes/opencode/src/lib.rs`. Also another subagent's probe
  `/mnt/sdcard/Download/rune-probe/` (hello/git-hello/headless_api.rs) established the
  `cargo +1.99.1` + git/path dependency setup.

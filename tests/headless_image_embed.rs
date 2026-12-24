//! Ticket 09 acceptance tests, driven through the single headless Rune app seam: the slash
//! palette gains a fixed fourth 「嵌入图片」 command, the host image picker seam reads fixed local
//! image files (or cancels/fails), picked and pasted images go through one re-encode-to-cap
//! pipeline and are inserted as `![alt](data:image/jpeg;base64,...)` at the caret, autosave
//! writes the embedded bytes, and the preview decodes the data URL as a real image.

use std::path::{Path, PathBuf};

use amarkdown::app::Screen;
use amarkdown::image_picker::{FileImagePicker, ImagePicker, PickOutcome, PickedImage};
use amarkdown::strings;
use amarkdown::{State, app_with_state};
use rune::{ElementInfo, Env, Runtime};

const WINDOW: (f32, f32) = (390.0, 844.0);

// ---------------------------------------------------------------------------------------------
// Helpers: virtual clock, temp notes roots, element queries, PNG fixtures.
// ---------------------------------------------------------------------------------------------

fn advance(rt: &mut Runtime<State>, seconds: f64) {
    let step: f64 = 1.0 / 60.0;
    let mut remaining = seconds;
    while remaining > 1e-9 {
        let dt = step.min(remaining);
        rt.frame(dt);
        remaining -= dt;
    }
}

fn pump(rt: &mut Runtime<State>) {
    rt.frame(0.0);
    advance(rt, 0.25);
}

struct TempRoot {
    path: PathBuf,
}

impl TempRoot {
    fn new(tag: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "amarkdown-image-{tag}-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("create temp notes root");
        Self { path }
    }

    fn file(&self, rel: &str, content: &str) {
        let path = self.path.join(rel);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("create parent dir");
        }
        std::fs::write(path, content).expect("write fixture file");
    }

    fn bytes_file(&self, name: &str, bytes: &[u8]) -> PathBuf {
        let path = self.path.join(name);
        std::fs::write(&path, bytes).expect("write fixture bytes");
        path
    }

    fn path(&self) -> &Path {
        &self.path
    }

    fn bytes(&self, rel: &str) -> Vec<u8> {
        std::fs::read(self.path.join(rel)).expect("read temp bytes")
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

fn launch_in(root: &Path) -> Runtime<State> {
    let mut rt = app_with_state(State::new(root)).headless_runtime(WINDOW, Env::new(false, 2.0));
    pump(&mut rt);
    rt
}

fn open_doc(rt: &mut Runtime<State>, name: &str) {
    rt.click_by_role("button", name);
    advance(rt, 0.2);
}

fn tap(rt: &mut Runtime<State>, key: &str) {
    rt.click(key);
    advance(rt, 0.2);
}

fn by_key<'a>(elements: &'a [ElementInfo], key: &str) -> &'a ElementInfo {
    elements
        .iter()
        .find(|element| element.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("no element with key {key:?}"))
}

fn has_text(elements: &[ElementInfo], exact: &str) -> bool {
    elements
        .iter()
        .any(|element| !element.exiting && element.text.as_deref() == Some(exact))
}

fn color(hex_color: &str) -> rune::Color {
    rune::color::hex(hex_color).expect("valid test hex colour")
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.05
}

fn type_text(rt: &mut Runtime<State>, text: &str) {
    for ch in text.chars() {
        rt.key(rune::KeyEvent::from(rune::Key::Text(ch.to_string())));
        rt.frame(0.0);
    }
}

fn press_key(rt: &mut Runtime<State>, key: rune::Key) {
    rt.key(rune::KeyEvent::from(key));
    rt.frame(0.0);
}

fn ensure_editor_focused(rt: &mut Runtime<State>) {
    let focused = rt
        .find_by_role("textbox", "Markdown 源码")
        .map(|element| element.focused)
        .unwrap_or(false);
    if !focused {
        rt.focus_by_role("textbox", "Markdown 源码");
        rt.frame(0.0);
        advance(rt, 0.1);
    }
}

fn textbox_text(rt: &Runtime<State>) -> String {
    rt.find_by_role("textbox", "Markdown 源码")
        .ok()
        .and_then(|element| element.text)
        .unwrap_or_default()
}

fn set_picker(rt: &mut Runtime<State>, picker: FileImagePicker) {
    rt.update(|s, _| s.image_picker = Box::new(picker));
    rt.frame(0.0);
}

/// A small opaque gradient PNG encoded by Rune's own PNG encoder.
fn small_png() -> Vec<u8> {
    let (w, h) = (48u32, 32u32);
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            rgba.extend_from_slice(&[
                (x * 255 / (w - 1)) as u8,
                (y * 255 / (h - 1)) as u8,
                96,
                255,
            ]);
        }
    }
    rune::image::encode_png_rgba8(w, h, &rgba).expect("encode small PNG fixture")
}

/// A deterministic smooth-gradient 24-bit BMP fixture (uncompressed). Its file bytes exceed
/// [`amarkdown::images::MAX_IMAGE_BYTES`] while its smooth content re-encodes to a small JPEG, so
/// the test exercises the real >cap input path and keeps the embedded data URL quick to lay out.
fn gradient_bmp(width: u32, height: u32) -> Vec<u8> {
    let row_bytes = (width * 3).div_ceil(4) * 4;
    let pixel_bytes = row_bytes * height;
    let file_size = 54 + pixel_bytes;
    let mut out = Vec::with_capacity(file_size as usize);
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&file_size.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&54u32.to_le_bytes());
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(width as i32).to_le_bytes());
    out.extend_from_slice(&(height as i32).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&24u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&pixel_bytes.to_le_bytes());
    out.extend_from_slice(&2835u32.to_le_bytes());
    out.extend_from_slice(&2835u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    let span = (width + height).max(1);
    for y in 0..height {
        for x in 0..width {
            let r = (30 + x * 180 / width.max(1)) as u8;
            let g = (60 + y * 150 / height.max(1)) as u8;
            let b = (110 + (x + y) * 80 / span) as u8;
            out.push(b);
            out.push(g);
            out.push(r);
        }
        out.extend(std::iter::repeat_n(0u8, (row_bytes - width * 3) as usize));
    }
    out
}

/// A small opaque gradient WebP encoded by Rune's own lossless WebP encoder.
fn small_webp() -> Vec<u8> {
    let (w, h) = (32u32, 24u32);
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            rgba.extend_from_slice(&[
                40,
                (y * 255 / (h - 1)) as u8,
                (x * 255 / (w - 1)) as u8,
                255,
            ]);
        }
    }
    rune::image::encode_webp_lossless(w, h, &rgba).expect("encode small WebP fixture")
}

// ---------------------------------------------------------------------------------------------
// Slice 1: the fixed fourth palette item 「嵌入图片」 with tinted icon square, name and `image`.
// ---------------------------------------------------------------------------------------------

#[test]
fn palette_lists_fourth_embed_image_command_with_icon_name_and_syntax_hint() {
    let root = TempRoot::new("palette-item");
    root.file("note.md", "# 标题\n\n正文。");
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    tap(&mut rt, "edit-fab");
    tap(&mut rt, "slash-button");
    advance(&mut rt, 0.4);

    let elements = rt.elements();
    let palette = by_key(&elements, "slash-palette-content").clone();
    let palette_path = format!("{}/", palette.path);
    assert_eq!(palette.role, "dialog");
    assert_eq!(palette.fill, color("#fbfcf9"), "paper bubble fill");

    let item = by_key(&elements, "palette-item-image").clone();
    let item_path = format!("{}/", item.path);
    assert!(item.path.starts_with(&palette_path));
    assert_eq!(item.role, "button");
    assert_eq!(item.label.as_deref(), Some("嵌入图片"));
    assert_eq!(item.accessible_name.as_deref(), Some("嵌入图片"));
    assert_eq!(item.help.as_deref(), Some(strings::PALETTE_IMAGE_DESC));
    assert!(item.focusable);
    assert!(
        item.rect[0] >= palette.rect[0]
            && item.rect[0] + item.rect[2] <= palette.rect[0] + palette.rect[2] + 0.1
            && item.rect[1] >= palette.rect[1]
            && item.rect[1] + item.rect[3] <= palette.rect[1] + palette.rect[3] + 0.1,
        "image item inside the bubble: {:?} vs {:?}",
        item.rect,
        palette.rect
    );
    let code = by_key(&elements, "palette-item-code");
    assert!(
        item.rect[1] > code.rect[1],
        "image item is the fourth row below 增强代码块"
    );

    // Tinted 32pt icon square with a 16pt accent vector icon.
    let icon_square = elements
        .iter()
        .find(|element| {
            element.path.starts_with(&item_path)
                && element.fill == color("#e1eee7")
                && near(element.rect[2], 32.0)
                && near(element.rect[3], 32.0)
        })
        .expect("image command tinted icon square");
    assert!(near(icon_square.radius, 10.0));
    let icon = elements
        .iter()
        .find(|element| {
            element.role == "icon" && element.path.starts_with(&format!("{}/", icon_square.path))
        })
        .expect("image command vector icon");
    assert!(near(icon.rect[2], 16.0) && near(icon.rect[3], 16.0));

    // Name in ink; right-aligned monospace `image` syntax hint in muted ink.
    let name = elements
        .iter()
        .find(|element| {
            element.path.starts_with(&item_path) && element.text.as_deref() == Some("嵌入图片")
        })
        .expect("image command name text");
    assert_eq!(name.text_color, Some(color("#14201b")));
    let hint = elements
        .iter()
        .find(|element| {
            element.path.starts_with(&item_path) && element.text.as_deref() == Some("image")
        })
        .expect("image command `image` syntax hint");
    assert_eq!(hint.text_color, Some(color("#69766f")));
    let hint_style = hint.text_style.as_ref().expect("hint text style");
    let family = hint_style.family.as_deref().unwrap_or("").to_lowercase();
    assert!(
        family.contains("mono") || family.contains("courier") || family.contains("code"),
        "syntax hint is monospace: {:?}",
        hint_style.family
    );
    assert!(near(hint_style.size, 10.0));
    assert!(hint.rect[0] > name.rect[0] + name.rect[2] - 0.5);

    // Exactly four fixed command buttons and no search field in the bubble.
    let palette_buttons = elements
        .iter()
        .filter(|element| element.role == "button" && element.path.starts_with(&palette_path))
        .count();
    assert_eq!(palette_buttons, 4, "fixed four items, no close/search");
    assert!(
        elements
            .iter()
            .all(|element| !(element.role == "textbox" && element.path.starts_with(&palette_path))),
        "no search filter in the palette"
    );

    // The accessible tree carries the image command name, help text and syntax.
    let a11y = rt.accessibility_json().to_string();
    for expected in ["嵌入图片", strings::PALETTE_IMAGE_DESC, "image"] {
        assert!(
            a11y.contains(expected),
            "palette accessibility tree missing {expected:?}"
        );
    }
    assert_eq!(rt.state.screen, Screen::Edit);
    assert_eq!(rt.state.source(), "# 标题\n\n正文。");
}

// ---------------------------------------------------------------------------------------------
// Slice 2: picking a fixed local image re-encodes it to JPEG, inserts
// `![alt](data:image/jpeg;base64,...)` at the caret with a sanitized file-name alt, closes the
// palette, refocuses the editor, leaves the caret right after the image and triggers autosave.
// ---------------------------------------------------------------------------------------------

#[test]
fn selecting_embed_image_inserts_jpeg_data_url_at_caret_and_autosaves() {
    let root = TempRoot::new("insert-image");
    root.file("note.md", "开头结尾");
    let image_path = root.bytes_file("holiday]photo.png", &small_png());
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    tap(&mut rt, "edit-fab");
    ensure_editor_focused(&mut rt);
    set_picker(&mut rt, FileImagePicker::new(&image_path));

    // Caret between 开头 and 结尾.
    press_key(&mut rt, rune::Key::Left);
    press_key(&mut rt, rune::Key::Left);
    assert_eq!(rt.state.source(), "开头结尾");

    tap(&mut rt, "slash-button");
    advance(&mut rt, 0.4);
    rt.click_by_role("button", "嵌入图片");
    advance(&mut rt, 0.1);

    assert!(
        rt.find_by_role("dialog", "插入块").is_err(),
        "choosing 嵌入图片 closes the palette after the image is inserted"
    );
    assert_eq!(rt.state.screen, Screen::Edit, "stays on the edit screen");
    assert!(
        rt.find_by_role("textbox", "Markdown 源码")
            .expect("editor still present")
            .focused,
        "focus returns to the editor"
    );

    let source = rt.state.source().to_owned();
    let open = "开头![holiday photo.png](";
    let close = ")结尾";
    assert!(
        source.starts_with(open),
        "image markdown starts at the caret with sanitized alt: {:?}",
        &source[..source.len().min(80)]
    );
    assert!(source.ends_with(close));
    let data_url = &source[open.len()..source.len() - close.len()];
    assert!(data_url.starts_with("data:image/jpeg;base64,"));
    let encoded = amarkdown::images::decode_base64_data_url(data_url)
        .expect("inserted markdown carries a valid base64 JPEG data URL");
    assert!(encoded.len() <= amarkdown::images::MAX_IMAGE_BYTES);
    assert!(encoded.len() > 100, "non-trivial re-encoded JPEG");
    assert_eq!(&encoded[..3], &[0xFF, 0xD8, 0xFF], "JPEG SOI marker");
    assert_eq!(
        textbox_text(&rt),
        source,
        "editor mirrors the inserted image"
    );

    // Autosave is armed (debounced): status flips to 保存中…, file on disk still old.
    let elements = rt.elements();
    assert!(has_text(&elements, "保存中…"), "autosave status hovers");
    assert!(!has_text(&elements, "已自动保存"));
    assert_eq!(root.bytes("note.md"), "开头结尾".as_bytes());

    // Caret sits at the end of the inserted image markdown, before 结尾.
    type_text(&mut rt, "续");
    let final_source = source.replacen(")结尾", ")续结尾", 1);
    assert_eq!(rt.state.source(), final_source);

    advance(&mut rt, 0.7);
    assert_eq!(
        root.bytes("note.md"),
        final_source.as_bytes(),
        "debounced autosave writes the embedded image into the file bytes"
    );
    let elements = rt.elements();
    assert!(has_text(&elements, "已自动保存"));
    assert!(!has_text(&elements, "保存中…"));
}

// ---------------------------------------------------------------------------------------------
// Slice 3: an input larger than the cap is iteratively re-encoded (lower JPEG quality and/or
// downscaled) so the decoded data-URL bytes stay <= MAX_IMAGE_BYTES.
// ---------------------------------------------------------------------------------------------

#[test]
fn large_image_is_reencoded_under_the_size_cap() {
    let root = TempRoot::new("large-image");
    root.file("note.md", "前");
    let bmp = gradient_bmp(1000, 700);
    assert!(
        bmp.len() > amarkdown::images::MAX_IMAGE_BYTES,
        "fixture BMP {} bytes must exceed the cap to exercise compression",
        bmp.len()
    );
    let image_path = root.bytes_file("big.bmp", &bmp);
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    tap(&mut rt, "edit-fab");
    ensure_editor_focused(&mut rt);
    set_picker(&mut rt, FileImagePicker::new(&image_path));

    tap(&mut rt, "slash-button");
    advance(&mut rt, 0.4);
    rt.click_by_role("button", "嵌入图片");
    advance(&mut rt, 0.1);
    assert!(rt.find_by_role("dialog", "插入块").is_err());

    let source = rt.state.source().to_owned();
    let open = "前![big.bmp](";
    assert!(source.starts_with(open), "starts with image markdown");
    assert!(source.ends_with(')'));
    let data_url = &source[open.len()..source.len() - 1];
    assert!(data_url.starts_with("data:image/jpeg;base64,"));
    let encoded =
        amarkdown::images::decode_base64_data_url(data_url).expect("large image data URL decodes");
    assert_eq!(&encoded[..3], &[0xFF, 0xD8, 0xFF], "re-encoded as JPEG");
    assert!(
        encoded.len() <= amarkdown::images::MAX_IMAGE_BYTES,
        "re-encoded JPEG {} bytes must fit cap {}",
        encoded.len(),
        amarkdown::images::MAX_IMAGE_BYTES
    );
    assert!(
        encoded.len() < bmp.len(),
        "re-encoded JPEG {} bytes is smaller than input {} bytes",
        encoded.len(),
        bmp.len()
    );

    advance(&mut rt, 0.7);
    assert_eq!(
        root.bytes("note.md"),
        source.as_bytes(),
        "autosave writes the compressed embedded image bytes"
    );
}

// ---------------------------------------------------------------------------------------------
// Slice 4: cancelling the picker mutates nothing, schedules no save, shows no error, and leaves
// the editor ready for more typing.
// ---------------------------------------------------------------------------------------------

#[test]
fn cancelled_picker_leaves_document_and_autosave_untouched() {
    let root = TempRoot::new("cancel");
    root.file("note.md", "原文");
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    tap(&mut rt, "edit-fab");
    ensure_editor_focused(&mut rt);
    set_picker(&mut rt, FileImagePicker::unset());

    tap(&mut rt, "slash-button");
    advance(&mut rt, 0.4);
    rt.click_by_role("button", "嵌入图片");
    advance(&mut rt, 0.1);

    assert!(
        rt.find_by_role("dialog", "插入块").is_err(),
        "palette closes after the picker is cancelled"
    );
    assert_eq!(rt.state.screen, Screen::Edit);
    assert_eq!(rt.state.source(), "原文");
    assert_eq!(textbox_text(&rt), "原文");
    assert!(
        rt.find_by_role("textbox", "Markdown 源码")
            .expect("editor still present")
            .focused
    );
    assert!(!rt.state.is_dirty(), "cancel schedules no autosave");
    let elements = rt.elements();
    assert!(has_text(&elements, "已自动保存"));
    assert!(!has_text(&elements, "保存中…"));
    assert!(
        elements
            .iter()
            .all(|e| e.key.as_deref() != Some("image-error"))
    );

    advance(&mut rt, 1.0);
    assert_eq!(root.bytes("note.md"), "原文".as_bytes());
    assert!(has_text(&rt.elements(), "已自动保存"));

    type_text(&mut rt, "续");
    assert_eq!(rt.state.source(), "原文续");
}

// ---------------------------------------------------------------------------------------------
// Slice 5: corrupt / unsupported image bytes show a non-blocking zh-CN error banner; document,
// file and autosave state stay intact and editing remains possible.
// ---------------------------------------------------------------------------------------------

#[test]
fn corrupt_image_shows_nonblocking_error_and_keeps_document_untouched() {
    let root = TempRoot::new("corrupt");
    root.file("note.md", "原文");
    let bad_path = root.bytes_file("broken.png", b"this is definitely not an image");
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    tap(&mut rt, "edit-fab");
    ensure_editor_focused(&mut rt);
    set_picker(&mut rt, FileImagePicker::new(&bad_path));

    tap(&mut rt, "slash-button");
    advance(&mut rt, 0.4);
    rt.click_by_role("button", "嵌入图片");
    advance(&mut rt, 0.1);

    assert!(
        rt.find_by_role("dialog", "插入块").is_err(),
        "a failed embed still closes the palette"
    );
    assert_eq!(rt.state.screen, Screen::Edit);
    assert_eq!(rt.state.source(), "原文");
    assert_eq!(textbox_text(&rt), "原文");
    assert!(!rt.state.is_dirty(), "failure schedules no autosave");

    let elements = rt.elements();
    let banner = elements
        .iter()
        .find(|element| element.key.as_deref() == Some("image-error"))
        .expect("non-blocking image error banner");
    assert_eq!(banner.role, "alert");
    assert_eq!(banner.label.as_deref(), Some(strings::IMAGE_ERROR_INVALID));
    assert!(
        has_text(&elements, strings::IMAGE_ERROR_INVALID),
        "error copy visible in the editor"
    );
    assert!(
        rt.accessibility_json()
            .to_string()
            .contains(strings::IMAGE_ERROR_INVALID),
        "error announced in the accessibility tree"
    );
    assert!(has_text(&elements, "已自动保存"));
    assert!(!has_text(&elements, "保存中…"));
    assert!(!has_text(&elements, "保存失败"));
    assert!(
        rt.find_by_role("textbox", "Markdown 源码")
            .expect("editor still present")
            .focused
    );

    // Saved file is untouched, and editing continues normally (banner is non-blocking).
    advance(&mut rt, 1.0);
    assert_eq!(root.bytes("note.md"), "原文".as_bytes());
    type_text(&mut rt, "续");
    assert_eq!(rt.state.source(), "原文续");
    advance(&mut rt, 0.7);
    assert_eq!(root.bytes("note.md"), "原文续".as_bytes());
    assert!(has_text(&rt.elements(), "已自动保存"));
}

// ---------------------------------------------------------------------------------------------
// Slice 6: clipboard image paste goes through the same pipeline and inserts the embedded image
// at the caret, while plain-text paste still behaves as normal text insertion.
// ---------------------------------------------------------------------------------------------

#[test]
fn pasting_clipboard_image_uses_image_pipeline_and_text_paste_still_works() {
    let root = TempRoot::new("paste-image");
    root.file("note.md", "甲乙");
    let mut rt = launch_in(root.path());
    let board = rune::clipboard::memory();
    rt.use_clipboard(&board);
    open_doc(&mut rt, "note.md");
    tap(&mut rt, "edit-fab");
    ensure_editor_focused(&mut rt);
    press_key(&mut rt, rune::Key::Left);
    assert_eq!(rt.state.source(), "甲乙");

    let clip = rune::ClipboardImage::from_png(small_png()).expect("valid PNG clipboard image");
    board.set_content(rune::ClipboardContent::new("").with_image(clip));
    rt.update(|_, tx| tx.request_paste());
    rt.frame(0.0);
    advance(&mut rt, 0.1);

    let source = rt.state.source().to_owned();
    let open = "甲![图片](";
    let close = ")乙";
    assert!(
        source.starts_with(open),
        "pasted image inserted at caret with default alt 图片: {:?}",
        &source[..source.len().min(80)]
    );
    assert!(source.ends_with(close));
    let data_url = &source[open.len()..source.len() - close.len()];
    assert!(data_url.starts_with("data:image/jpeg;base64,"));
    let encoded =
        amarkdown::images::decode_base64_data_url(data_url).expect("pasted image data URL decodes");
    assert_eq!(&encoded[..3], &[0xFF, 0xD8, 0xFF]);
    assert!(encoded.len() <= amarkdown::images::MAX_IMAGE_BYTES);
    assert!(rt.find_by_role("dialog", "插入块").is_err());
    assert!(
        rt.find_by_role("textbox", "Markdown 源码")
            .expect("editor still present")
            .focused
    );
    assert!(has_text(&rt.elements(), "保存中…"));

    advance(&mut rt, 0.7);
    assert_eq!(
        root.bytes("note.md"),
        source.as_bytes(),
        "pasted image reaches the saved file through autosave"
    );
    assert!(has_text(&rt.elements(), "已自动保存"));

    // Normal text paste still falls through to the editor's default plain-text insertion.
    board.set_content(rune::ClipboardContent::new("文字"));
    rt.update(|_, tx| tx.request_paste());
    rt.frame(0.0);
    advance(&mut rt, 0.1);
    let with_text = format!("{}文字乙", &source[..source.len() - "乙".len()]);
    assert_eq!(
        rt.state.source(),
        with_text,
        "plain clipboard text is inserted unchanged at the caret"
    );
}

// ---------------------------------------------------------------------------------------------
// Slice 7: the inserted single-file JPEG data URL renders as a decoded image in the preview
// (not the MissingImage alt fallback), and WebP input also re-encodes to a rendered preview image.
// ---------------------------------------------------------------------------------------------

#[test]
fn inserted_image_renders_in_preview_as_decoded_data_url_image() {
    let root = TempRoot::new("preview-inserted");
    root.file("note.md", "开头");
    let image_path = root.bytes_file("camp.png", &small_png());
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    tap(&mut rt, "edit-fab");
    ensure_editor_focused(&mut rt);
    set_picker(&mut rt, FileImagePicker::new(&image_path));

    tap(&mut rt, "slash-button");
    advance(&mut rt, 0.4);
    rt.click_by_role("button", "嵌入图片");
    advance(&mut rt, 0.1);
    let source = rt.state.source().to_owned();
    assert!(source.starts_with("开头![camp.png](data:image/jpeg;base64,"));
    assert!(source.ends_with(')'));
    assert_eq!(source.matches("![").count(), 1, "one embedded image");
    for external in ["file://", "http://", "https://", "content://"] {
        assert!(
            !source.contains(external),
            "source must stay a single-file data URL without {external}"
        );
    }

    tap(&mut rt, "preview-fab");
    advance(&mut rt, 0.3);
    assert_eq!(rt.state.screen, Screen::Preview);
    let elements = rt.elements();
    let picture = elements
        .iter()
        .find(|element| element.role == "image" && element.label.as_deref() == Some("camp.png"))
        .expect("decoded embedded image element in preview");
    assert!(
        picture.rect[2] > 8.0 && picture.rect[3] > 5.0,
        "decoded image has a laid-out rect: {:?}",
        picture.rect
    );
    assert!(
        (picture.rect[2] / picture.rect[3] - 48.0 / 32.0).abs() < 0.1,
        "decoded image keeps 3:2 aspect: {:?}",
        picture.rect
    );
    assert!(
        !has_text(&elements, "camp.png"),
        "decoded image must not show the missing-image alt placeholder"
    );
    assert_eq!(
        rt.state.source(),
        source,
        "rendering the preview never rewrites the source"
    );
}

#[test]
fn webp_input_reencodes_to_jpeg_data_url_and_renders_in_preview() {
    let root = TempRoot::new("webp-input");
    root.file("note.md", "图");
    let image_path = root.bytes_file("shot.webp", &small_webp());
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    tap(&mut rt, "edit-fab");
    ensure_editor_focused(&mut rt);
    set_picker(&mut rt, FileImagePicker::new(&image_path));

    tap(&mut rt, "slash-button");
    advance(&mut rt, 0.4);
    rt.click_by_role("button", "嵌入图片");
    advance(&mut rt, 0.1);
    let source = rt.state.source().to_owned();
    assert!(
        source.starts_with("图![shot.webp](data:image/jpeg;base64,"),
        "WebP input is decoded and re-encoded as JPEG"
    );

    tap(&mut rt, "preview-fab");
    advance(&mut rt, 0.3);
    let elements = rt.elements();
    let picture = elements
        .iter()
        .find(|element| element.role == "image" && element.label.as_deref() == Some("shot.webp"))
        .expect("decoded WebP-sourced image element in preview");
    assert!(picture.rect[2] > 8.0 && picture.rect[3] > 5.0);
    assert!(
        !has_text(&elements, "shot.webp"),
        "preview decodes the re-encoded JPEG instead of using the alt placeholder"
    );
}

// ---------------------------------------------------------------------------------------------
// Slice 8: the asynchronous platform picker seam (used by Android's system picker) reports
// Pending, keeps the document untouched until the result arrives through the app poll, then
// embeds the picked image through the same pipeline.
// ---------------------------------------------------------------------------------------------

struct PendingOncePicker {
    result: Option<PickOutcome>,
    polls: usize,
}

impl ImagePicker for PendingOncePicker {
    fn pick(&mut self) -> PickOutcome {
        PickOutcome::Pending
    }

    fn take_result(&mut self) -> Option<PickOutcome> {
        self.polls += 1;
        if self.polls >= 12 {
            self.result.take()
        } else {
            None
        }
    }
}

#[test]
fn pending_platform_picker_result_is_embedded_when_polled() {
    let root = TempRoot::new("pending");
    root.file("note.md", "原文");
    let mut rt = launch_in(root.path());
    open_doc(&mut rt, "note.md");
    tap(&mut rt, "edit-fab");
    ensure_editor_focused(&mut rt);
    let picker = PendingOncePicker {
        result: Some(PickOutcome::Picked(PickedImage {
            bytes: small_png(),
            name: Some("async.png".to_owned()),
        })),
        polls: 0,
    };
    rt.update(|s, _| s.image_picker = Box::new(picker));
    rt.frame(0.0);

    tap(&mut rt, "slash-button");
    advance(&mut rt, 0.4);
    rt.click_by_role("button", "嵌入图片");
    advance(&mut rt, 0.05);
    assert!(rt.find_by_role("dialog", "插入块").is_err());
    assert_eq!(rt.state.screen, Screen::Edit);
    assert_eq!(rt.state.source(), "原文", "still waiting for the picker");
    assert!(rt.state.image_pick_pending);
    assert!(!rt.state.is_dirty());

    advance(&mut rt, 0.6);
    assert!(!rt.state.image_pick_pending);
    let source = rt.state.source().to_owned();
    assert!(
        source.starts_with("原文![async.png](data:image/jpeg;base64,"),
        "pending result embedded through the shared pipeline: {:?}",
        &source[..source.len().min(60)]
    );
    assert!(has_text(&rt.elements(), "保存中…"));

    advance(&mut rt, 0.7);
    assert_eq!(
        root.bytes("note.md"),
        source.as_bytes(),
        "polled pick result reaches autosave"
    );
    assert!(has_text(&rt.elements(), "已自动保存"));
}

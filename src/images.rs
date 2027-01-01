//! Embedded data-URL images: the unified decode/re-encode-to-cap pipeline used when embedding a
//! picked or pasted picture, and the decoder that renders embedded sources in the preview.
//!
//! Rune kit's `Markdown` component never decodes image sources itself: the app hands it ready
//! [`Image`]s through `Markdown::images`. This module recognises `data:image/...;base64,...`
//! sources, decodes them once through Rune's image cache and answers `None` for everything else
//! (external paths, unsupported URLs, corrupt bytes), which makes the component draw its
//! missing-image placeholder instead of failing.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use rune::image::{downsample_rgba, encode_jpeg_rgb8};
use rune::{Image, ImageCache};

use crate::strings;

/// Re-encoded embedded images (raw JPEG bytes) never exceed this hard cap. Rune's built-in
/// PNG/JPEG/WebP decoders feed the pipeline, which flattens to RGB and iteratively lowers JPEG
/// quality and scale until the encoded bytes fit; inputs that cannot fit fail without changing
/// the document.
pub const MAX_IMAGE_BYTES: usize = 2_000_000;

/// JPEG quality ladder tried at each scale before shrinking further (highest first).
const JPEG_QUALITIES: [u8; 5] = [85, 75, 65, 55, 45];
/// Up to this many 3/4 linear downscale rounds are tried before giving up as too large.
const MAX_DOWNSCALE_ROUNDS: u32 = 8;
/// Rune's JPEG encoder rejects RGB buffers above 64 MiB; larger rasters are downscaled first
/// instead of failing outright (e.g. 24 MP+ phone photos).
const MAX_JPEG_RGB_BYTES: u64 = 64 * 1024 * 1024;

/// Why an image could not be prepared for embedding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EmbedError {
    /// Decode failed (corrupt/unsupported bytes) or encoding returned an error.
    InvalidImage,
    /// The image stayed over [`MAX_IMAGE_BYTES`] even at the smallest quality/scale tried.
    TooLarge,
    /// Background encoding did not finish within the bounded deadline.
    Timeout,
}

impl EmbedError {
    /// User-facing zh-CN explanation shown in the editor's non-blocking banner.
    pub fn message(self) -> &'static str {
        match self {
            EmbedError::InvalidImage => strings::IMAGE_ERROR_INVALID,
            EmbedError::TooLarge => strings::IMAGE_ERROR_TOO_LARGE,
            EmbedError::Timeout => strings::IMAGE_ERROR_TIMEOUT,
        }
    }
}

/// Caches decoded data-URL images by their source string for one app state.
#[derive(Clone)]
pub struct ImageStore {
    cache: Rc<ImageCache>,
    decoded: Rc<RefCell<HashMap<String, Option<Image>>>>,
}

impl Default for ImageStore {
    fn default() -> Self {
        Self {
            cache: Rc::new(ImageCache::new(Arc::new(|| {}))),
            decoded: Rc::new(RefCell::new(HashMap::new())),
        }
    }
}

impl ImageStore {
    /// The picture for a Markdown image source, decoded and ready, or `None` when the source is
    /// not an embedded data URL or its bytes are not a decodable image.
    pub fn get(&self, src: &str) -> Option<Image> {
        if let Some(hit) = self.decoded.borrow().get(src) {
            return hit.clone();
        }
        let image = self.decode(src);
        self.decoded
            .borrow_mut()
            .insert(src.to_owned(), image.clone());
        image
    }

    fn decode(&self, src: &str) -> Option<Image> {
        let bytes = decode_base64_data_url(src)?;
        let image = self.cache.load(bytes);
        image.wait().ok()?;
        Some(image)
    }
}

/// Decodes `data:image/<subtype>[;params];base64,<payload>` into raw bytes. Returns `None` for
/// any other scheme, non-image media type, empty/oversized payload or malformed base64.
pub fn decode_base64_data_url(src: &str) -> Option<Vec<u8>> {
    let rest = src.strip_prefix("data:")?;
    let (meta, payload) = rest.split_once(',')?;
    let mime = meta.strip_suffix(";base64")?;
    if !mime.starts_with("image/") {
        return None;
    }
    let max_encoded = MAX_IMAGE_BYTES.div_ceil(3) * 4;
    let mut clean: Vec<u8> = Vec::with_capacity(payload.len().min(max_encoded));
    for byte in payload.bytes().filter(|byte| !byte.is_ascii_whitespace()) {
        if clean.len() == max_encoded {
            return None;
        }
        clean.push(byte);
    }
    if clean.is_empty() {
        return None;
    }
    let decoded = decode_base64(&clean)?;
    (decoded.len() <= MAX_IMAGE_BYTES).then_some(decoded)
}

/// Decodes PNG/JPEG/WebP (and other Rune-supported raster formats) into RGBA through Rune's
/// image cache and flattens transparent pixels over white for JPEG.
fn rgba_over_white(rgba: &[u8]) -> Vec<u8> {
    let mut rgb = Vec::with_capacity(rgba.len() / 4 * 3);
    for px in rgba.as_chunks::<4>().0 {
        let alpha = px[3] as u32;
        if alpha == 255 {
            rgb.extend_from_slice(&px[..3]);
        } else {
            let inv = 255 - alpha;
            for channel in &px[..3] {
                rgb.push(((*channel as u32 * alpha + 255 * inv + 127) / 255) as u8);
            }
        }
    }
    rgb
}

/// Longest side scaled by (3/4)^round, never below 1 and never upscaled.
fn scaled_side(side: u32, round: u32) -> u32 {
    let factor = (0.75_f64).powi(round as i32);
    ((side as f64 * factor).round() as u32).clamp(1, side)
}

/// Unified image pipeline: decodes the input bytes, then iteratively lowers JPEG quality and
/// downscales until the re-encoded JPEG is at most [`MAX_IMAGE_BYTES`]. Never panics on corrupt
/// or unsupported input.
pub fn encode_image_for_embed(input: &[u8]) -> Result<Vec<u8>, EmbedError> {
    if input.is_empty() {
        return Err(EmbedError::InvalidImage);
    }
    let cache = ImageCache::new(Arc::new(|| {}));
    let image = cache.load(input.to_vec());
    if image.wait().is_err() {
        return Err(EmbedError::InvalidImage);
    }
    let Some((width, height, original_rgba)) = image.pixels().to_rgba() else {
        return Err(EmbedError::InvalidImage);
    };
    if width == 0
        || height == 0
        || original_rgba.len() as u64 != u64::from(width) * u64::from(height) * 4
    {
        return Err(EmbedError::InvalidImage);
    }
    for round in 0..=MAX_DOWNSCALE_ROUNDS {
        let (w, h, rgba): (u32, u32, std::borrow::Cow<'_, [u8]>) = if round == 0 {
            (
                width,
                height,
                std::borrow::Cow::Borrowed(original_rgba.as_slice()),
            )
        } else {
            let nw = scaled_side(width, round);
            let nh = scaled_side(height, round);
            let data = downsample_rgba(width, height, &original_rgba, nw, nh)
                .map_err(|_| EmbedError::InvalidImage)?;
            (nw, nh, std::borrow::Cow::Owned(data))
        };
        if u64::from(w) * u64::from(h) * 3 <= MAX_JPEG_RGB_BYTES {
            let rgb = rgba_over_white(&rgba);
            for quality in JPEG_QUALITIES {
                let encoded =
                    encode_jpeg_rgb8(w, h, &rgb, quality).map_err(|_| EmbedError::InvalidImage)?;
                if encoded.len() <= MAX_IMAGE_BYTES {
                    return Ok(encoded);
                }
            }
        }
        if w == 1 && h == 1 {
            break;
        }
    }
    Err(EmbedError::TooLarge)
}

/// Standard RFC 4648 base64 with `=` padding.
pub fn encode_base64(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let a = chunk[0] as u32;
        let b = chunk.get(1).copied().unwrap_or(0) as u32;
        let c = chunk.get(2).copied().unwrap_or(0) as u32;
        let triple = (a << 16) | (b << 8) | c;
        out.push(TABLE[((triple >> 18) & 63) as usize] as char);
        out.push(TABLE[((triple >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[((triple >> 6) & 63) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(triple & 63) as usize] as char
        } else {
            '='
        });
    }
    out
}

/// Wraps encoded JPEG bytes as a `data:image/jpeg;base64,...` single-file URL.
pub fn jpeg_data_url(jpeg: &[u8]) -> String {
    format!("data:image/jpeg;base64,{}", encode_base64(jpeg))
}

/// Non-empty, single-line Markdown alt text: the source file name when available with `[`/`]`
/// and control characters replaced by spaces and whitespace collapsed, otherwise 「图片」.
pub fn sanitize_alt(name: Option<&str>) -> String {
    let Some(name) = name else {
        return strings::IMAGE_ALT_DEFAULT.to_owned();
    };
    let base = name.rsplit(['/', '\\']).next().unwrap_or(name);
    let mut cleaned = String::with_capacity(base.len());
    let mut pending_space = false;
    for ch in base.chars() {
        let safe = match ch {
            '[' | ']' | '\r' | '\n' | '\t' => ' ',
            c if c.is_control() => ' ',
            c => c,
        };
        if safe == ' ' {
            pending_space = !cleaned.is_empty();
        } else {
            if pending_space {
                cleaned.push(' ');
                pending_space = false;
            }
            cleaned.push(safe);
        }
    }
    if cleaned.is_empty() {
        strings::IMAGE_ALT_DEFAULT.to_owned()
    } else {
        cleaned
    }
}

/// Markdown image syntax for an embedded data URL.
pub fn markdown_image(alt: &str, data_url: &str) -> String {
    format!("![{alt}]({data_url})")
}

/// Standard RFC 4648 base64 with padding; rejects stray characters and misplaced `=`.
pub fn decode_base64(input: &[u8]) -> Option<Vec<u8>> {
    if !input.len().is_multiple_of(4) {
        return None;
    }
    let value = |b: u8| -> Option<u32> {
        Some(match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        } as u32)
    };
    let (chunks, _) = input.as_chunks::<4>();
    let mut out = Vec::with_capacity(chunks.len() * 3);
    for (index, chunk) in chunks.iter().enumerate() {
        let last = index + 1 == chunks.len();
        let padding = if chunk[3] == b'=' {
            if chunk[2] == b'=' { 2 } else { 1 }
        } else {
            0
        };
        if padding > 0 && !last {
            return None;
        }
        let a = value(chunk[0])?;
        let b = value(chunk[1])?;
        let c = if padding == 2 { 0 } else { value(chunk[2])? };
        let d = if padding >= 1 { 0 } else { value(chunk[3])? };
        out.push(((a << 2) | (b >> 4)) as u8);
        if padding < 2 {
            out.push(((b << 4) | (c >> 2)) as u8);
        }
        if padding < 1 {
            out.push(((c << 6) | d) as u8);
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::strings;

    #[test]
    fn base64_roundtrips_known_vectors() {
        for (bytes, encoded) in [
            (b"".as_slice(), ""),
            (b"f", "Zg=="),
            (b"fo", "Zm8="),
            (b"foo", "Zm9v"),
            (b"foobar", "Zm9vYmFy"),
            (b"\x00\xff\x10", "AP8Q"),
        ] {
            assert_eq!(encode_base64(bytes), encoded);
            assert_eq!(decode_base64(encoded.as_bytes()).as_deref(), Some(bytes));
        }
    }

    #[test]
    fn base64_rejects_malformed_lengths_padding_and_characters() {
        for (input, what) in [
            (b"A".as_slice(), "non-multiple-of-4 length"),
            (b"TQ=", "missing padding char"),
            (b"TQ===", "too much padding"),
            (b"T=Q=", "padding in data position"),
            (b"TQ==TQ==", "padding before final chunk"),
            (b"TQ==!", "stray character"),
            (b"%%%%", "all invalid base64 characters"),
            (b"TQ  ", "spaces are not accepted by raw base64"),
        ] {
            assert_eq!(decode_base64(input), None, "{what}: {input:?}");
        }
        assert_eq!(decode_base64(b"TQ==1"), None);
        assert_eq!(decode_base64(b"TQ"), None);
        assert_eq!(decode_base64(b"TWFu"), Some(b"Man".to_vec()));
    }

    #[test]
    fn data_url_parser_accepts_embedded_images_and_rejects_malformed_headers_and_payloads() {
        assert_eq!(
            decode_base64_data_url("data:image/png;base64,TWFu"),
            Some(b"Man".to_vec())
        );
        assert_eq!(
            decode_base64_data_url("data:image/jpeg;base64, YWJj\nZA=="),
            Some(b"abcd".to_vec())
        );
        assert_eq!(
            decode_base64_data_url("data:image/png;charset=utf-8;base64,TWFu"),
            Some(b"Man".to_vec())
        );
        for rejected in [
            "file:///tmp/a.png",
            "data:image/png,TWFu",
            "data:text/plain;base64,TWFu",
            "data:image/png;BASE64,TWFu",
            "data:image/png;base64",
            "data:image/png;base64,",
            "data:image/png;base64,%%%",
            "data:image/png;base64,TWFu=",
            "data:image/png;base64,AAAA===",
        ] {
            assert_eq!(
                decode_base64_data_url(rejected),
                None,
                "must reject {rejected:?}"
            );
        }
        // Regression: pre-fix accepted an empty payload and decoded one byte past the cap.
        let exact_payload = vec![b'A'; MAX_IMAGE_BYTES];
        let exact = format!("data:image/png;base64,{}", encode_base64(&exact_payload));
        assert_eq!(
            decode_base64_data_url(&exact).map(|bytes| bytes.len()),
            Some(MAX_IMAGE_BYTES),
            "exactly MAX_IMAGE_BYTES decoded bytes is accepted"
        );
        let one_over = vec![b'A'; MAX_IMAGE_BYTES + 1];
        let over_payload = format!("data:image/png;base64,{}", encode_base64(&one_over));
        assert_eq!(
            decode_base64_data_url(&over_payload),
            None,
            "MAX_IMAGE_BYTES + 1 decoded bytes must be rejected"
        );
        let max_encoded = MAX_IMAGE_BYTES.div_ceil(3) * 4;
        let oversized = format!("data:image/png;base64,{}", "A".repeat(max_encoded + 4));
        assert_eq!(decode_base64_data_url(&oversized), None);
    }

    #[test]
    fn sanitize_alt_cleans_brackets_controls_whitespace_and_path_separators() {
        assert_eq!(
            sanitize_alt(None),
            strings::IMAGE_ALT_DEFAULT,
            "missing file name falls back to default alt"
        );
        assert_eq!(sanitize_alt(Some("")), strings::IMAGE_ALT_DEFAULT);
        assert_eq!(sanitize_alt(Some("   \t\n")), strings::IMAGE_ALT_DEFAULT);
        assert_eq!(sanitize_alt(Some("camp.png")), "camp.png");
        assert_eq!(
            sanitize_alt(Some("dir/sub/[evil]\tname.png")),
            "evil name.png"
        );
        assert_eq!(
            sanitize_alt(Some("C:\\Users\\me\\plant[1]\n.png")),
            "plant 1 .png"
        );
        assert_eq!(sanitize_alt(Some("a\r\n\t b")), "a b");
        assert_eq!(sanitize_alt(Some("a\u{7}b[2].png")), "a b 2 .png");
        assert_eq!(sanitize_alt(Some("planet.png")), "planet.png");
    }

    #[test]
    fn image_pipeline_rejects_empty_and_corrupt_bytes_without_panicking() {
        assert_eq!(encode_image_for_embed(&[]), Err(EmbedError::InvalidImage));
        assert_eq!(
            encode_image_for_embed(b"not an image"),
            Err(EmbedError::InvalidImage)
        );
        assert_eq!(
            EmbedError::InvalidImage.message(),
            strings::IMAGE_ERROR_INVALID
        );
        assert_eq!(
            EmbedError::TooLarge.message(),
            strings::IMAGE_ERROR_TOO_LARGE
        );
    }
}

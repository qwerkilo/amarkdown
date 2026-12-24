//! Embedded data-URL images.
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

use rune::{Image, ImageCache};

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
/// any other scheme, non-image media type or malformed base64.
pub fn decode_base64_data_url(src: &str) -> Option<Vec<u8>> {
    let rest = src.strip_prefix("data:")?;
    let (meta, payload) = rest.split_once(',')?;
    let mime = meta.strip_suffix(";base64")?;
    if !mime.starts_with("image/") {
        return None;
    }
    let clean: Vec<u8> = payload
        .bytes()
        .filter(|b| !b.is_ascii_whitespace())
        .collect();
    decode_base64(&clean)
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

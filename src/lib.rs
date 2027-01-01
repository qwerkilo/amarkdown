//! AMarkdown — a single-file Markdown editor and viewer built on Rust + Rune.

#![cfg_attr(not(target_os = "android"), deny(unsafe_code))]

#[cfg(target_os = "android")]
mod android;
pub mod app;
mod block_index;
pub mod blocks;
pub mod document_index;
pub mod editor;
pub mod external;
pub mod files;
pub mod find;
pub mod format;
mod frame;
mod icons;
pub mod image_picker;
pub mod image_session;
pub mod images;
pub mod instant;
pub mod library;
pub mod library_session;
pub mod outline;
pub mod palette;
pub mod root;
pub mod saf;
pub mod session;
pub mod settings;
pub mod share;
mod sheet;
pub mod stats;
pub mod strings;
pub mod surface;
pub mod theme;
mod theme_builtin;
mod theme_editor;
pub mod theme_file;
pub mod theme_motion;
pub mod view;
pub mod wire;

pub use app::{State, app, app_spec, app_with_state};
pub use view::view;

rune::android_main!(app::start);

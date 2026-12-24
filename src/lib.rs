//! AMarkdown — a single-file Markdown editor and viewer built on Rust + Rune.

#![forbid(unsafe_code)]

pub mod app;
pub mod blocks;
pub mod editor;
pub mod files;
pub mod images;
pub mod library;
pub mod strings;
pub mod theme;
pub mod view;

pub use app::{State, app, app_spec, app_with_state};
pub use view::view;

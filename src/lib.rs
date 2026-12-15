//! MộcKey: bộ gõ tiếng Việt. Mọi thứ ngoài `win` không phụ thuộc Windows.

pub mod charset;
pub mod config;
pub mod convert;
pub mod engine;
pub mod icon_art;
pub mod macros;
pub mod syllable;
pub mod vchar;
#[cfg(windows)]
pub mod win;

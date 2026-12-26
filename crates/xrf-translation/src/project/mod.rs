//! Whole translation roots: their description, editing, build, verification, import and formatting.

pub(crate) mod build;
pub(crate) mod describe;
pub(crate) mod events;
pub(crate) mod format;
pub(crate) mod initialize;
pub(crate) mod parse;
pub(crate) mod translation_editor;
pub(crate) mod verify;

#[cfg(test)]
pub(crate) mod tests;

//! In-place editing of one LTX file, held as sections of authored lines.

pub(crate) mod ltx_source_editor;
pub(crate) mod ltx_source_line;
pub(crate) mod ltx_source_section;

#[cfg(test)]
mod tests;

pub use crate::editing::ltx_source_editor::LtxSourceEditor;
pub(crate) use crate::editing::ltx_source_line::LtxSourceLine;
pub(crate) use crate::editing::ltx_source_section::LtxSourceSection;

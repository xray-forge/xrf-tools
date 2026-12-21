//! Changing one LTX file in place: its text held as the sections and lines it was written in, so an edit reads and moves
//! only the section it is in.

pub(crate) mod ltx_source_editor;
pub(crate) mod ltx_source_line;
pub(crate) mod ltx_source_section;

#[cfg(test)]
mod tests;

pub use crate::editing::ltx_source_editor::LtxSourceEditor;
pub(crate) use crate::editing::ltx_source_line::LtxSourceLine;
pub(crate) use crate::editing::ltx_source_section::LtxSourceSection;

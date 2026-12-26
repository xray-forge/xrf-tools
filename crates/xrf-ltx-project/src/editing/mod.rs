//! Editing of a resolved tree's fields, in the files that declare them.

pub(crate) mod ltx_tree_editor;

#[cfg(test)]
mod tests;

pub use crate::editing::ltx_tree_editor::LtxTreeEditor;

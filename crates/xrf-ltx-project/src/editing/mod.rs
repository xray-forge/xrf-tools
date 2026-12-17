//! Changing fields of the configs a tree resolves to, in the files that declare them.

pub(crate) mod ltx_tree_editor;

#[cfg(test)]
mod tests;

pub use crate::editing::ltx_tree_editor::LtxTreeEditor;

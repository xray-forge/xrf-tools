//! Filesystem paths: describing and revealing them, default tool output, and the application's stored files.

pub(crate) mod commands;
mod description;
mod reveal;
mod storage;
#[cfg(test)]
mod tests;

pub(crate) use description::PathDescription;
pub(crate) use reveal::PathReveal;
pub(crate) use storage::{EditorStorageKind, EditorStorageUsage};

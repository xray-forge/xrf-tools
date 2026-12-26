//! Description of an opened translations root in either of its two layouts.

pub(crate) mod translation_file;
pub(crate) mod translation_finding;
pub(crate) mod translation_gamedata_reader;
pub(crate) mod translation_project_descriptor;
pub(crate) mod translation_project_mode;
pub(crate) mod translation_source;
pub(crate) mod translation_source_reader;
pub(crate) mod translation_table;

#[cfg(test)]
mod tests;

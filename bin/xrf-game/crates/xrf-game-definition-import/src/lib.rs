#![doc = include_str!("../README.md")]

pub(crate) mod armor;
pub(crate) mod consumable;
pub(crate) mod creature;
pub(crate) mod fact;
pub(crate) mod import;
pub(crate) mod item;
pub(crate) mod weapon;

#[cfg(test)]
mod tests;

pub use crate::import::definition_import::DefinitionImport;
pub use crate::import::definition_import_file::DefinitionImportFile;
pub use crate::import::definition_import_note::DefinitionImportNote;

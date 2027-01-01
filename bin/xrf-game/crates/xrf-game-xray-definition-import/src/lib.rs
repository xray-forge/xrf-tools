#![doc = include_str!("../README.md")]

pub(crate) mod armor;
pub(crate) mod body;
pub(crate) mod check;
pub(crate) mod consumable;
pub(crate) mod creature;
pub(crate) mod damage;
pub(crate) mod difficulty;
pub(crate) mod entity;
pub(crate) mod fact;
pub(crate) mod import;
pub(crate) mod item;
pub(crate) mod level;
pub(crate) mod loot;
pub(crate) mod patrol;
pub(crate) mod placement;
pub(crate) mod relation;
pub(crate) mod slot;
pub(crate) mod sound;
pub(crate) mod visual;
pub(crate) mod weapon;

#[cfg(test)]
mod tests;

pub use crate::check::xray_section_check::XraySectionCheck;
pub use crate::import::definition_import_directory::DefinitionImportDirectory;
pub use crate::import::definition_import_file::DefinitionImportFile;
pub use crate::import::definition_import_note::DefinitionImportNote;
pub use crate::import::xray_definition_import::XrayDefinitionImport;
pub use crate::level::level_graph_file::LevelGraphFile;

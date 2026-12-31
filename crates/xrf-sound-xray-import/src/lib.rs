#![doc = include_str!("../README.md")]

pub(crate) mod existing_sound_files;
pub(crate) mod imported_sound;
pub(crate) mod imported_sound_definitions;
pub(crate) mod imported_sound_file;
pub(crate) mod rules;
pub(crate) mod xray_sound_import;

#[cfg(any(test, feature = "fixtures"))]
pub mod fixtures;

#[cfg(test)]
mod tests;

pub use crate::existing_sound_files::ExistingSoundFiles;
pub use crate::imported_sound::ImportedSound;
pub use crate::imported_sound_definitions::ImportedSoundDefinitions;
pub use crate::imported_sound_file::ImportedSoundFile;
pub use crate::xray_sound_import::XraySoundImport;

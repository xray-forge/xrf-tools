#![doc = include_str!("../README.md")]

pub(crate) mod character_file_kind;
pub(crate) mod character_finding;
pub(crate) mod character_finding_kind;
pub(crate) mod character_listed_files;
pub(crate) mod character_profile;
pub(crate) mod character_range;
pub(crate) mod character_text;
pub(crate) mod characters;
pub(crate) mod specific_character;

pub use crate::character_file_kind::CharacterFileKind;
pub use crate::character_finding::CharacterFinding;
pub use crate::character_finding_kind::CharacterFindingKind;
pub use crate::character_listed_files::CharacterListedFiles;
pub use crate::character_profile::CharacterProfile;
pub use crate::character_range::CharacterRange;
pub use crate::characters::Characters;
pub use crate::specific_character::SpecificCharacter;

#[cfg(test)]
mod tests;

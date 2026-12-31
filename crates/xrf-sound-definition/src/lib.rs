#![doc = include_str!("../README.md")]

pub(crate) mod definition;
pub(crate) mod rule;
pub(crate) mod schema;
pub(crate) mod settings;
pub(crate) mod sound;
pub(crate) mod sound_paths;

#[cfg(test)]
mod tests;

pub use crate::definition::{SoundDefinitionTree, SoundDefinitionWriter, SoundDefinitions};
pub use crate::rule::{SoundDirectory, SoundMask, SoundRule, SoundRuleScope};
pub use crate::schema::SoundSchemas;
pub use crate::settings::{SoundRuleTie, SoundSettings, SoundSettingsOverride, SoundSettingsTable};
pub use crate::sound::{SoundDefinition, SoundLayer};
pub use crate::sound_paths::SoundPaths;

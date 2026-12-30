#![doc = include_str!("../README.md")]

pub(crate) mod definition;
pub(crate) mod rule;
pub(crate) mod schema;
pub(crate) mod settings;

#[cfg(test)]
mod tests;

pub use crate::definition::{SoundDefinitionWriter, SoundDefinitions};
pub use crate::rule::{SoundDirectory, SoundMask, SoundRule, SoundRuleScope};
pub use crate::schema::SoundSchemas;
pub use crate::settings::{SoundSettings, SoundSettingsOverride, SoundSettingsTable};

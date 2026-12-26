//! Thunder: the collections a keyframe strikes with, their bolts, and the settings for where bolts strike.

pub(crate) mod thunderbolt;
pub(crate) mod thunderbolt_collection;
pub(crate) mod thunderbolt_key;
pub(crate) mod thunderbolt_settings;
pub(crate) mod thunderbolt_settings_key;

pub use crate::definition::thunderbolt::thunderbolt::Thunderbolt;
pub use crate::definition::thunderbolt::thunderbolt_collection::ThunderboltCollection;
pub use crate::definition::thunderbolt::thunderbolt_key::ThunderboltKey;
pub use crate::definition::thunderbolt::thunderbolt_settings::ThunderboltSettings;
pub use crate::definition::thunderbolt::thunderbolt_settings_key::ThunderboltSettingsKey;

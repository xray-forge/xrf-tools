use crate::definition::thunderbolt::thunderbolt_settings_key::ThunderboltSettingsKey;
use crate::section::EnvironmentSection;

/// `environment.ltx`'s `[environment]`: the settings for where bolts strike.
pub type ThunderboltSettings = EnvironmentSection<ThunderboltSettingsKey>;

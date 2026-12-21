#![doc = include_str!("../README.md")]

pub(crate) mod game_audio_settings;
pub(crate) mod game_binding_settings;
pub(crate) mod game_cache_settings;
pub(crate) mod game_input_settings;
pub(crate) mod game_interface_settings;
pub(crate) mod game_item_picture_settings;
pub(crate) mod game_item_picture_source;
pub(crate) mod game_loaded_settings;
pub(crate) mod game_preset;
pub(crate) mod game_setting_entry;
pub(crate) mod game_setting_help;
pub(crate) mod game_setting_override;
pub(crate) mod game_settings;
pub(crate) mod game_settings_bounds;
pub(crate) mod game_settings_changes;
pub(crate) mod game_settings_group;
pub(crate) mod game_settings_load;
pub(crate) mod game_settings_merge;
pub(crate) mod game_settings_paths;
pub(crate) mod game_settings_save;
pub(crate) mod game_settings_schema;
pub(crate) mod game_settings_store;
pub(crate) mod game_streaming_settings;
pub(crate) mod game_window_mode;
pub(crate) mod game_window_settings;
#[cfg(test)]
mod tests;

pub use crate::game_audio_settings::GameAudioSettings;
pub use crate::game_binding_settings::GameBindingSettings;
pub use crate::game_cache_settings::GameCacheSettings;
pub use crate::game_input_settings::GameInputSettings;
pub use crate::game_interface_settings::GameInterfaceSettings;
pub use crate::game_item_picture_settings::GameItemPictureSettings;
pub use crate::game_item_picture_source::GameItemPictureSource;
pub use crate::game_loaded_settings::GameLoadedSettings;
pub use crate::game_preset::GamePreset;
pub use crate::game_setting_entry::GameSettingEntry;
pub use crate::game_setting_help::GameSettingHelp;
pub use crate::game_settings::GameSettings;
pub use crate::game_settings_changes::GameSettingsChanges;
pub use crate::game_settings_group::GameSettingsGroup;
pub use crate::game_settings_store::GameSettingsStore;
pub use crate::game_streaming_settings::GameStreamingSettings;
pub use crate::game_window_mode::GameWindowMode;
pub use crate::game_window_settings::GameWindowSettings;

//! What decides a model's icon beside the model itself: how it is turned, and how it is lit.

#[cfg(feature = "typescript-bindings")]
mod icon_constants;
mod icon_preset;
mod icon_preset_entry;
mod icon_quality;
mod icon_render_config;
mod icon_settings;
mod icon_view;
mod model_rest;

pub use icon_preset::IconPreset;
pub use icon_preset_entry::IconPresetEntry;
pub use icon_quality::IconQuality;
pub use icon_render_config::IconRenderConfig;
pub use icon_settings::IconSettings;
pub use icon_view::IconView;
pub use model_rest::ModelRest;

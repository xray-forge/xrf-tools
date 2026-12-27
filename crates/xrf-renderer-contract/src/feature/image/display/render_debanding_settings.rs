use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

use crate::feature::image::display::render_debanding_mode::RenderDebandingMode;

/// Sky debanding settings.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderDebandingSettings {
  /// Smoothing of visible colour bands in the sky and its clouds.
  pub mode: RenderDebandingMode,
}

impl RenderDebandingSettings {
  /// Returns whether the sky is debanded.
  pub fn is_drawn(&self) -> bool {
    self.mode == RenderDebandingMode::Smoothed
  }
}

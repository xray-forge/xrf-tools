use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Source of the light that surfaces bounce onto each other.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderIndirectLightMode {
  /// No bounced light, only the hemisphere and ambient light, as in X-Ray.
  #[default]
  Ambient,
  /// Sunlight and lamplight on visible surfaces, bounced once onto the surfaces facing them.
  ScreenSpace,
}

use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Whether small shadows are added from the frame's depth.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderContactShadowMode {
  /// Shadow maps only, as in the engine.
  #[default]
  CascadesOnly,
  /// Contact shadows on top of the shadow maps: each pixel marches a ray towards the light over the frame's depth.
  ScreenSpace,
}

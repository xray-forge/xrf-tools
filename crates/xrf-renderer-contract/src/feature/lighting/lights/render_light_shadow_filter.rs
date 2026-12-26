use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Filtering of local lights' shadow maps.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderLightShadowFilter {
  /// Vanilla `shadow_hw`: four bilinear comparisons 0.6 of a texel from the point, at the `r2_ls_depth_bias` of
  /// -0.0003.
  #[default]
  Engine,
  /// The extended engine's `shadow_pcss`: a blocker search and a penumbra of twelve comparisons, at its bias of -0.001.
  Soft,
}

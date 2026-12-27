use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Filtering of local lights' shadow maps.
///
/// `Engine` is vanilla `shadow_hw`: four bilinear comparisons 0.6 of a texel from the point, at the `r2_ls_depth_bias`
/// of -0.0003. `Soft` is the extended engine's `shadow_pcss`: a blocker search and a penumbra of twelve comparisons, at
/// its bias of -0.001.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderLightShadowFilter {
  /// X-Ray's filter (`shadow_hw`), which leaves shadows with narrow edges.
  #[default]
  Engine,
  /// Shadow edges that widen with the distance from what casts them (`shadow_pcss`).
  Soft,
}

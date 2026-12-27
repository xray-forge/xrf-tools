use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Search method of the ambient occlusion.
///
/// `Gtao` follows XeGTAO.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderAmbientOcclusionMethod {
  /// Horizon search (GTAO), which treats every visible surface as infinitely thick.
  #[default]
  Gtao,
  /// Visibility bitmask (VBAO), which gives every occluder a set thickness, so light passes behind thin things.
  Vbao,
  /// Short rays traced against the level's geometry (RTAO), so geometry that is hidden or off screen occludes too. A
  /// GPU without ray tracing uses VBAO instead.
  Rtao,
}

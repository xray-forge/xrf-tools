use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Search method of the ambient occlusion.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderAmbientOcclusionMethod {
  /// GTAO, as XeGTAO computes it: every visible surface is treated as infinitely thick.
  #[default]
  Gtao,
  /// VBAO, visibility-bitmask ambient occlusion: every occluder has a set thickness, so light passes behind thin
  /// things.
  Vbao,
  /// RTAO: short rays traced against the level's geometry by hardware ray query, so off-screen and hidden geometry
  /// occludes too.
  ///
  /// A GPU without ray tracing uses VBAO instead.
  Rtao,
}

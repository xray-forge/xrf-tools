use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Motion of trees and grass in the wind.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderFoliageMode {
  /// X-Ray's motion: trees lean with a wind that turns as the weather's `trees_*` keys say, and grass waves in place.
  #[default]
  Sway,
  /// Trunks swing downwind, and a flow field drifting with the weather's wind carries branches and grass.
  FlowField,
}

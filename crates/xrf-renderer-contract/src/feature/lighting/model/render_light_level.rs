use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Brightness of linear lighting's sources relative to each other and to daylight.
///
/// Under `Anchored`, open shade matches the engine's decoded hemisphere and ambient, full sun its decoded sum, and a
/// lamp its decoded colour over the ambient. `Authored` instead decodes the sum of all lights once, as the engine's
/// display does.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderLightLevel {
  /// Weathers and lamps as authored: a night as bright as in X-Ray, and lamps about a thousand times as bright as real
  /// ones.
  #[default]
  Authored,
  /// Authored brightness converted to light that adds linearly, so open shade and full sun each match X-Ray's.
  Anchored,
  /// Real-world brightness: nights dim to a fraction of a lux, and lamps and self-lit surfaces match real ones.
  /// Exposure never shows the dark more than a few stops under middle grey.
  Physical,
}

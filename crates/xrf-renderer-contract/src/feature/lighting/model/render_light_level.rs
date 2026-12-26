use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Brightness of linear lighting's sources relative to each other and to daylight.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderLightLevel {
  /// Weathers and lamps as authored: a night as bright as in the game, and lamps about a thousand times a real one.
  #[default]
  Authored,
  /// Authored brightness converted per channel to light that adds linearly.
  ///
  /// Open shade matches the engine's decoded hemisphere and ambient, full sun its decoded sum, and a lamp its decoded
  /// colour over the ambient. `Authored` instead decodes the sum of all lights once, as the engine's display does.
  Anchored,
  /// Real-world brightness: nights dim to a fraction of a lux, and lamps and self-lit surfaces match real ones.
  ///
  /// Exposure never shows the dark more than a few stops under middle grey.
  Physical,
}

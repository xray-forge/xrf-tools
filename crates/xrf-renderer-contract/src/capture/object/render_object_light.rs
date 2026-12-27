use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Studio light of an object picture, distant enough to light the whole object evenly.
///
/// It is placed relative to the picture, so it stays in place when the object turns.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderObjectLight {
  /// Direction of the light around the picture in degrees counter-clockwise: 0 is right, 90 is top.
  #[setting(min = -180, max = 180)]
  pub angle: f32,
  /// Elevation from the picture's plane in degrees: 90 lights from the viewer, negative values from behind the object.
  #[setting(min = -90, max = 90)]
  pub elevation: f32,
  /// Brightness of the light; 0 switches it off.
  #[setting(min = 0, max = 12)]
  pub intensity: f32,
  /// Colour of the light, as red, green and blue.
  #[setting(list, min = 0, max = 1)]
  pub color: [f32; 3],
}

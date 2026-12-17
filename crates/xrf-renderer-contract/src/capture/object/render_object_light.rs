use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// A studio light on a captured object, standing about its picture rather than the object, so turning the object keeps
/// the light where it was: so far away it lights the whole object alike.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderObjectLight {
  /// Degrees counter-clockwise around the picture the light stands at, zero its right, ninety its top.
  #[setting(min = -180, max = 180)]
  pub angle: f32,
  /// Degrees towards the viewer it is raised from the picture's plane: ninety from the viewer's eye, below zero from
  /// behind the object.
  #[setting(min = -90, max = 90)]
  pub elevation: f32,
  /// Zero for a light switched off.
  #[setting(min = 0, max = 12)]
  pub intensity: f32,
  #[setting(list, min = 0, max = 1)]
  pub color: [f32; 3],
}

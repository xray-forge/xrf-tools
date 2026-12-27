use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

use crate::capture::object::render_object_light::RenderObjectLight;
use crate::feature::image::display::render_display_transform::RenderDisplayTransform;
use crate::feature::lighting::model::render_color_space::RenderColorSpace;

/// Lighting and grading of an object picture: three studio lights over a uniform ambient, occlusion, and the display
/// transform.
///
/// It uses nothing of the viewport, so a look gives the same picture everywhere.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderObjectLook {
  /// Main light, the only one that casts shadows.
  pub key: RenderObjectLight,
  /// Light that lifts the shadows of the key light.
  pub fill: RenderObjectLight,
  /// Light that separates the object's edge from the background.
  pub rim: RenderObjectLight,
  /// Brightness of the uniform ambient light; 0 for none.
  #[setting(min = 0, max = 4)]
  pub ambient_intensity: f32,
  /// Colour of the ambient light, as red, green and blue.
  #[setting(list, min = 0, max = 1)]
  pub ambient_color: [f32; 3],
  /// Strength of light bounced between the object's own surfaces; 0 for none.
  #[setting(min = 0, max = 4)]
  pub bounce: f32,
  /// Strength of reflections of studio light panels around the viewer; 1 is natural, 0 for none.
  #[setting(min = 0, max = 3)]
  pub reflections: f32,
  /// Radius around a point within which geometry darkens it, in metres.
  #[setting(min = 0.01, max = 0.3)]
  pub occlusion_radius: f32,
  /// Strength of that darkening; 0 for none.
  #[setting(min = 0, max = 2)]
  pub occlusion_strength: f32,
  /// Space the light is computed in: linear light, or the engine's display values.
  pub color_space: RenderColorSpace,
  /// Transform that brings linear light to the display.
  pub display_transform: RenderDisplayTransform,
  /// Contrast of linear light before the display transform; 1 leaves it unchanged.
  #[setting(min = 0.5, max = 2)]
  pub contrast: f32,
  /// Saturation of linear light before the display transform; 0 is grey, 1 is unchanged.
  #[setting(min = 0, max = 2)]
  pub saturation: f32,
  /// Sharpening applied after the picture is reduced to its pixels; 0 for none. The live view does not show it.
  #[setting(min = 0, max = 1)]
  pub sharpness: f32,
  /// Multiplier of additive glow, which covers nothing; 1 keeps the brightness it adds over black.
  ///
  /// A higher value keeps a glow visible over a light background.
  #[setting(min = 1, max = 8)]
  pub glow: f32,
}

impl Default for RenderObjectLook {
  /// Returns a product shot: a white key light from the top left and a white rim from the bottom right.
  ///
  /// They are dim enough that pale paper or plastic does not wash out, and the contrast is low enough that dark metal
  /// stays visible. Nothing tints the object.
  fn default() -> Self {
    Self {
      key: RenderObjectLight {
        angle: 125.0,
        elevation: 36.0,
        intensity: 1.5,
        color: [1.0; 3],
      },
      // Off by default, but placed opposite the key light, where it lifts the shadows once it is raised.
      fill: RenderObjectLight {
        angle: 180.0,
        elevation: 30.0,
        intensity: 0.0,
        color: [1.0; 3],
      },
      rim: RenderObjectLight {
        angle: -35.0,
        elevation: 5.0,
        intensity: 1.8,
        color: [1.0; 3],
      },
      ambient_intensity: 0.8,
      ambient_color: [1.0; 3],
      bounce: 1.0,
      reflections: 1.0,
      occlusion_radius: 0.06,
      occlusion_strength: 1.0,
      color_space: RenderColorSpace::Linear,
      display_transform: RenderDisplayTransform::Agx,
      contrast: 1.0,
      saturation: 1.0,
      sharpness: 0.0,
      glow: 1.0,
    }
  }
}

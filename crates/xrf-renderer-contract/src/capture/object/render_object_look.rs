use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

use crate::capture::object::render_object_light::RenderObjectLight;
use crate::feature::image::display::render_display_transform::RenderDisplayTransform;
use crate::feature::lighting::model::render_color_space::RenderColorSpace;

/// How a captured object is lit and developed: a studio's three lights over a uniform ambient, how its surfaces shade
/// each other, and how the picture is graded. It takes nothing from the viewport, so one look draws one picture
/// wherever it is drawn.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderObjectLook {
  /// The main light, the only one casting shadows.
  pub key: RenderObjectLight,
  /// What lifts the shadows the key light leaves.
  pub fill: RenderObjectLight,
  /// What draws the object's edge out of the background.
  pub rim: RenderObjectLight,
  #[setting(min = 0, max = 4)]
  pub ambient_intensity: f32,
  #[setting(list, min = 0, max = 1)]
  pub ambient_color: [f32; 3],
  /// How much of the light the object's surfaces bounce onto each other is added, zero for none.
  #[setting(min = 0, max = 4)]
  pub bounce: f32,
  /// How strongly the object's surfaces reflect the light panels of a studio about the viewer, beside its lights: one
  /// as a photographer's would, zero for none.
  #[setting(min = 0, max = 3)]
  pub reflections: f32,
  /// Metres around a point that what stands there darkens it from.
  #[setting(min = 0.01, max = 0.3)]
  pub occlusion_radius: f32,
  /// How dark that goes, zero for not at all.
  #[setting(min = 0, max = 2)]
  pub occlusion_strength: f32,
  /// Whether the light is computed in linear light, or in the display values the engine lights in.
  pub color_space: RenderColorSpace,
  /// What linear light is shown through.
  pub display_transform: RenderDisplayTransform,
  /// How linear light is graded before it is shown, one leaving each.
  #[setting(min = 0.5, max = 2)]
  pub contrast: f32,
  #[setting(min = 0, max = 2)]
  pub saturation: f32,
  /// How much the picture's detail is crispened once it is reduced to its pixels, zero for none: no part of the live
  /// view, which is drawn at the viewport's.
  #[setting(min = 0, max = 1)]
  pub sharpness: f32,
  /// How many times as strong additive glow, which covers nothing, is kept: one as bright as it adds over black, more
  /// for a glow that still shows over a light background.
  #[setting(min = 1, max = 8)]
  pub glow: f32,
}

impl Default for RenderObjectLook {
  /// A product shot's: a white key light from the top left, a white rim from the bottom right, neither so bright that
  /// pale paper or plastic washes out, nor the contrast so high that dark metal sinks. Nothing in it tints the object,
  /// whose textures keep their own colours.
  fn default() -> Self {
    Self {
      key: RenderObjectLight {
        angle: 125.0,
        elevation: 36.0,
        intensity: 1.5,
        color: [1.0; 3],
      },
      // Switched off, but standing opposite the key light, where it lifts the shadows once it is raised.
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

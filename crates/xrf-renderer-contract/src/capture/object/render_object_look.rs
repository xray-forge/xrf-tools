use serde::{Deserialize, Serialize};

use crate::capture::object::render_object_light::RenderObjectLight;
use crate::feature::image::display::render_display_transform::RenderDisplayTransform;
use crate::feature::lighting::model::render_color_space::RenderColorSpace;

/// How a captured object is lit and developed: a studio's three lights over a uniform ambient, how its surfaces shade
/// each other, and how the picture is graded. It takes nothing from the viewport, so one look draws one picture
/// wherever it is drawn.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderObjectLook {
  /// The main light, the only one casting shadows.
  pub key: RenderObjectLight,
  /// What lifts the shadows the key light leaves.
  pub fill: RenderObjectLight,
  /// What draws the object's edge out of the background.
  pub rim: RenderObjectLight,
  pub ambient_intensity: f32,
  /// Each channel zero to one.
  pub ambient_color: [f32; 3],
  /// How much of the light the object's surfaces bounce onto each other is added, zero for none.
  pub bounce: f32,
  /// Metres around a point that what stands there darkens it from.
  pub occlusion_radius: f32,
  /// How dark that goes, zero for not at all.
  pub occlusion_strength: f32,
  /// Whether the light is computed in linear light, or in the display values the engine lights in.
  pub color_space: RenderColorSpace,
  /// What linear light is shown through.
  pub display_transform: RenderDisplayTransform,
  /// How linear light is graded before it is shown, one leaving each.
  pub contrast: f32,
  pub saturation: f32,
}

impl Default for RenderObjectLook {
  /// A product shot's: a key light from the top left, a warm rim from the bottom right, high contrast.
  fn default() -> Self {
    Self {
      key: RenderObjectLight {
        angle: 125.0,
        elevation: 36.0,
        intensity: 2.6,
        color: [1.0; 3],
      },
      fill: RenderObjectLight::OFF,
      rim: RenderObjectLight {
        angle: -35.0,
        elevation: 5.0,
        intensity: 4.7,
        color: [1.0, 0.7, 0.4],
      },
      ambient_intensity: 1.0,
      ambient_color: [1.0; 3],
      bounce: 1.5,
      occlusion_radius: 0.06,
      occlusion_strength: 1.0,
      color_space: RenderColorSpace::Linear,
      display_transform: RenderDisplayTransform::Agx,
      contrast: 1.3,
      saturation: 1.2,
    }
  }
}

use xrf_game_definition::Definition;
use xrf_math::Vector3d;
use xrf_math::glam::Vec3;
use xrf_visual::{LightVolumetric, ObjectAmbientLight, ObjectLight};

use crate::ambient_light_part::AmbientLightPart;
use crate::light_shafts_part::LightShaftsPart;
use crate::light_type::LightType;

/// Light that a placed object gives, such as a lamp's.
#[derive(Clone, Debug, Definition, PartialEq)]
pub struct LightPart {
  /// Where it goes.
  #[field(default = "point")]
  pub r#type: LightType,
  /// Red, green and blue. An animation replaces it.
  #[field(default = "1, 1, 1", min = 0, max = 1)]
  pub color: Vec3,
  /// Factor of its colour.
  #[field(default = 1, min = 0)]
  pub intensity: f32,
  /// Distance that it reaches.
  #[field(above = 0, unit = "metres")]
  pub range: f32,
  /// Bone of the object's visual that it hangs on. Without one it is at the object's own place.
  pub bone: Option<String>,
  /// Colour animation of `lanims.xr` that it plays, such as `light\light_galogen_idle`.
  pub animation: Option<String>,
  /// Whole angle of a spot's cone.
  #[field(default = 120, above = 0, max = 120, unit = "degrees")]
  pub cone_angle: f32,
  /// Distance from a spot at which its light starts.
  #[field(default = 0.1, above = 0, unit = "metres")]
  pub near_plane: f32,
  /// Texture that a spot casts, in place of the round one it has.
  pub projector: Option<String>,
  /// Whether it casts shadows.
  #[field(default = false)]
  pub casts_shadows: bool,
  /// Shafts it draws in the air.
  pub shafts: Option<LightShaftsPart>,
  /// Second light, all around.
  pub ambient: Option<AmbientLightPart>,
}

impl LightPart {
  /// Creates the light of an object at `position`, turned by `rotation` in radians, whose visual is `visual`.
  pub fn create_light(&self, position: Vec3, rotation: Vec3, visual: Option<&str>) -> ObjectLight {
    ObjectLight {
      position: Vector3d::from(position),
      direction: Vector3d::from(rotation),
      visual: visual.map(String::from),
      kind: self.r#type.into(),
      color: self.color.to_array(),
      brightness: self.intensity,
      range: self.range,
      bone: self.bone.clone().unwrap_or_default(),
      animation: self.animation.clone().unwrap_or_default(),
      cone: self.cone_angle.to_radians(),
      near: self.near_plane,
      projector: self.projector.clone().unwrap_or_default(),
      is_shadowed: self.casts_shadows,
      volumetric: self.shafts.map_or(
        LightVolumetric {
          is_asked: false,
          quality: 1.0,
          intensity: 1.0,
          distance: 1.0,
        },
        |shafts| LightVolumetric {
          is_asked: true,
          quality: shafts.quality,
          intensity: shafts.intensity,
          distance: shafts.distance,
        },
      ),
      ambient: self.ambient.as_ref().map(|ambient| ObjectAmbientLight {
        bone: ambient.bone.clone().unwrap_or_default(),
        power: ambient.intensity,
        range: ambient.range,
        is_shadowed: ambient.casts_shadows,
      }),
    }
  }
}

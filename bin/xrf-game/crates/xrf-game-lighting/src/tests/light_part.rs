//! The renderer's light of an object's part.

use xrf_math::Vector3d;
use xrf_math::glam::Vec3;
use xrf_visual::{LightKind, ObjectLight};

use crate::ambient_light_part::AmbientLightPart;
use crate::light_part::LightPart;
use crate::light_shafts_part::LightShaftsPart;
use crate::light_type::LightType;

#[test]
fn stands_at_the_object_with_its_glow_and_shafts() {
  let part: LightPart = LightPart {
    r#type: LightType::Spot,
    color: Vec3::new(1.0, 0.5, 0.0),
    intensity: 0.8,
    range: 8.0,
    bone: Some(String::from("bone_lamp")),
    animation: None,
    cone_angle: 90.0,
    near_plane: 0.1,
    projector: None,
    casts_shadows: true,
    shafts: None,
    ambient: Some(AmbientLightPart {
      bone: None,
      intensity: 0.25,
      range: 2.0,
      casts_shadows: false,
    }),
  };
  let light: ObjectLight = part.create_light(Vec3::X, Vec3::Y, Some("lamp"));

  assert_eq!(light.kind, LightKind::Spot);
  assert_eq!(light.position, Vector3d::new(1.0, 0.0, 0.0));
  assert_eq!(light.direction, Vector3d::new(0.0, 1.0, 0.0));
  assert_eq!(light.visual.as_deref(), Some("lamp"));
  assert_eq!((light.bone.as_str(), light.projector.as_str()), ("bone_lamp", ""));
  assert_eq!(light.cone, std::f32::consts::FRAC_PI_2);
  assert!(light.is_shadowed);
  assert!(!light.volumetric.is_asked);
  assert_eq!(light.volumetric.intensity, 1.0);
  assert_eq!(light.ambient.as_ref().map(|ambient| ambient.power), Some(0.25));

  let shafts: ObjectLight = LightPart {
    shafts: Some(LightShaftsPart {
      quality: 1.0,
      intensity: 0.5,
      distance: 1.0,
    }),
    ..part
  }
  .create_light(Vec3::ZERO, Vec3::ZERO, None);

  assert!(shafts.volumetric.is_asked);
  assert_eq!(shafts.volumetric.intensity, 0.5);
}

use std::sync::Arc;

use xrf_math::Vector3d;
use xrf_math::glam::{Mat4, Vec3};

use crate::data::lights::light_animator_description::LightAnimatorDescription;
use crate::data::lights::light_kind::LightKind;
use crate::data::lights::light_source::LightSource;
use crate::data::lights::light_volumetric::LightVolumetric;

/// One light in renderer space, relative to the world, or to its object until it is placed ([`Self::placed_at`]).
#[derive(Clone, Debug, PartialEq)]
pub struct LightDescription {
  pub kind: LightKind,
  pub position: Vector3d,
  /// Direction of a spot: the third axis of its bone.
  pub direction: Vector3d,
  /// First axis of the bone, which orients a spot's projector around its direction.
  pub right: Vector3d,
  /// Raw colour times the lamp's brightness, as the engine passes it to the shaders.
  pub color: [f32; 3],
  pub range: f32,
  /// Largest random change of the range each frame, either way: a zone's `idle_light_range_delta`.
  pub range_jitter: f32,
  /// Full cone angle of a spot, in radians.
  pub cone: f32,
  /// Near plane of a spot's projection: the lamp's virtual size.
  pub near: f32,
  /// Projector texture of a spot, as its lamp names it.
  pub projector: Option<Arc<str>>,
  /// Animation replacing the colour, shared by the lights it drives.
  pub animator: Option<Arc<LightAnimatorDescription>>,
  /// Factor for the animated colour, whose channels are in `[0, 255]`.
  pub animator_scale: f32,
  /// Whether the light casts shadows; the engine also fades shadowed lights out with distance.
  pub is_shadowed: bool,
  /// Light source with its source-specific data.
  pub source: LightSource,
  /// Light shaft settings, or `None` for a light whose owner never sets them: a level file light, or a zone's idle
  /// light that does not ask for shafts.
  ///
  /// Even the extended engine, which forces shafts, draws none for such a light.
  pub volumetric: Option<LightVolumetric>,
}

impl LightDescription {
  /// Returns this light of an object, given in the object's space, as the object stands at `transform`.
  pub fn placed_at(&self, transform: &Mat4) -> Self {
    let turn = |axis: Vector3d| Vector3d::from(transform.transform_vector3(Vec3::from(axis)));

    Self {
      position: Vector3d::from(transform.transform_point3(Vec3::from(self.position))),
      direction: turn(self.direction),
      right: turn(self.right),
      ..self.clone()
    }
  }
}

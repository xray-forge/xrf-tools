use xrf_math::Vector3d;

use crate::data::lights::light_kind::LightKind;
use crate::data::lights::light_source::LightSource;
use crate::data::lights::light_volumetric::LightVolumetric;

/// One light of a level, in renderer space.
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
  /// Projector of a spot, as an index into the description's projectors.
  pub projector: Option<u32>,
  /// Animation replacing the colour, as an index into the description's animators.
  pub animator: Option<u32>,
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

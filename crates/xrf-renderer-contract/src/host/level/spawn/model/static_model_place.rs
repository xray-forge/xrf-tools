use xrf_math::glam::Mat4;

use crate::host::level::spawn::model::static_model_mobility::StaticModelMobility;
use crate::host::level::spawn::model::static_object_hemisphere::StaticObjectHemisphere;

/// Spawned object model placement: position, lighting, visibility group and mobility.
#[derive(Clone, Copy, Debug)]
pub struct StaticModelPlace {
  /// The object, by its index among the level's spawned objects.
  pub object: u32,
  /// Its `XFORM`, in renderer space.
  pub transform: Mat4,
  /// How the level lights it, where its lighting was estimated.
  pub lighting: Option<StaticObjectHemisphere>,
  /// The visibility group it is shown in, from one; zero for always.
  pub group: u32,
  pub mobility: StaticModelMobility,
}

use xrf_math::glam::Mat4;

use crate::host::level::spawn::model::static_model_mobility::StaticModelMobility;
use crate::host::level::spawn::model::static_object_hemisphere::StaticObjectHemisphere;

/// Placement of a spawned object's model.
#[derive(Clone, Copy, Debug)]
pub struct StaticModelPlace {
  /// Index of the object among the level's spawned objects.
  pub object: u32,
  /// `XFORM` of the object, in renderer space.
  pub transform: Mat4,
  /// Light the level gives the object, or `None` when it was not estimated.
  pub lighting: Option<StaticObjectHemisphere>,
  /// Visibility group from 1, or 0 for an object that always shows.
  pub group: u32,
  pub mobility: StaticModelMobility,
}

use xrf_math::glam::Mat4;

use crate::model::object::static_model_mobility::StaticModelMobility;
use crate::model::object::static_object_sky_visibility::StaticObjectSkyVisibility;

/// Placement of an object's model.
#[derive(Clone, Copy, Debug)]
pub struct StaticModelPlace {
  /// Index of the object among the level's spawned objects.
  pub object: u32,
  /// Transform of the object, in renderer space.
  pub transform: Mat4,
  /// Light the level gives the object, or `None` when it was not estimated.
  pub lighting: Option<StaticObjectSkyVisibility>,
  /// Visibility group from 1, or 0 for an object that always shows.
  pub group: u32,
  pub mobility: StaticModelMobility,
}

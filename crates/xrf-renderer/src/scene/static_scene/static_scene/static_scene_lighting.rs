use xrf_math::glam::UVec4;

use crate::host::level::spawn::model::static_model_mobility::StaticModelMobility;
use crate::host::level::spawn::model::static_object_lighting::StaticObjectLighting;
use crate::scene::static_scene::static_scene::StaticScene;

impl StaticScene {
  /// Rewrites each movable object's place with its updated hemisphere cube, which later transform updates keep.
  /// Lighting moves no shadow, so this is neither a content change nor a movable one; updates of removed or static
  /// objects are ignored.
  pub(crate) fn update_lighting(&mut self, updates: &[StaticObjectLighting]) {
    for StaticObjectLighting { handle, lighting } in updates {
      let Some(object) = self
        .objects
        .get_mut(*handle)
        .filter(|object| object.mobility == StaticModelMobility::Movable)
      else {
        log::debug!("Native viewport updated the lighting of {handle:?}, which is static or gone");

        continue;
      };

      object.cube = lighting.map_or(UVec4::ZERO, Self::pack_cube);
      self.geometry.places.write(
        &object.place,
        0,
        bytemuck::bytes_of(&Self::create_object_place(object.transform, object.cube, object.skin)),
      );
    }
  }
}

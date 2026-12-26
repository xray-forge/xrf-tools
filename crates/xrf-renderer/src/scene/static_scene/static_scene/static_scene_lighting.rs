use xrf_math::glam::UVec4;
use xrf_renderer_contract::StaticObjectLighting;

use crate::scene::static_scene::static_scene::StaticScene;

impl StaticScene {
  /// Rewrites the places of movable and first-person objects with their new hemisphere cubes, which later transform
  /// updates keep.
  ///
  /// This counts as no change, since lighting moves no shadow. Updates of removed or static objects are ignored.
  pub(crate) fn update_lighting(&mut self, updates: &[StaticObjectLighting]) {
    for StaticObjectLighting { handle, lighting } in updates {
      let Some(object) = self
        .objects
        .get_mut(*handle)
        .filter(|object| object.mobility.is_moving())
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

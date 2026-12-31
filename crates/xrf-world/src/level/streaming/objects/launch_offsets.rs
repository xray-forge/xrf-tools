use xrf_collections::HashMap;
use xrf_math::glam::Vec3;

use crate::host::object::world_host_launch::WorldHostLaunch;
use crate::host::object::world_object_frame::WorldObjectFrame;
use crate::host::object::world_object_key::WorldObjectKey;
use crate::level::effects::anchor_places::AnchorPlaces;

/// Ways from launched objects to the sockets they are drawn as leaving, each measured on the first frame that lists its
/// launch.
#[derive(Default)]
pub(crate) struct LaunchOffsets {
  offsets: HashMap<WorldObjectKey, Vec3>,
}

impl LaunchOffsets {
  /// Moves the objects that `frame` lists as launched by their shares of their ways, before anything follows them.
  ///
  /// A socket is where the camera shows it, since the launched object is seen without the first-person lens.
  pub(crate) fn apply(&mut self, frame: &mut WorldObjectFrame, places: &mut AnchorPlaces<'_>) {
    let WorldObjectFrame {
      launches,
      objects,
      transforms,
      ..
    } = frame;

    self
      .offsets
      .retain(|object, _| launches.iter().any(|launch| launch.object == *object));

    for WorldHostLaunch { object, from, share } in launches {
      let Some(moved) = transforms.iter_mut().find(|moved| moved.key == *object) else {
        continue;
      };
      let offset: Vec3 = *self.offsets.entry(*object).or_insert_with(|| {
        places
          .find_socket(from)
          .map_or(Vec3::ZERO, |place| place.shown - moved.transform.w_axis.truncate())
      });

      moved.transform.w_axis += (offset * *share).extend(0.0);

      if let Some(hosted) = objects.iter_mut().find(|hosted| hosted.key == *object) {
        hosted.transform = moved.transform;
      }
    }
  }
}

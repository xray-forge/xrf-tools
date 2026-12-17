use std::sync::Arc;

use xrf_math::glam::Mat4;
use xrf_renderer_contract::CameraFrame;

use crate::host::object::world_host_socket::WorldHostSocket;
use crate::host::world_level_source::WorldLevelSource;
use crate::level::animation::level_animation::LevelAnimation;
use crate::level::effects::socket_place::SocketPlace;
use crate::level::streaming::objects::level_objects::LevelObjects;
use crate::level::streaming::objects::wanted_object::WantedObject;

/// Finds where sockets stand this frame, once the scene's objects are posed: a world object's in the world, a
/// first-person one's before the driving camera.
pub(crate) struct SocketPlaces<'a> {
  pub objects: &'a LevelObjects,
  pub animation: &'a mut LevelAnimation,
  pub source: &'a Arc<dyn WorldLevelSource>,
  pub camera: CameraFrame,
}

impl SocketPlaces<'_> {
  /// Where `socket` stands; none while its object or bone is not there, or for a first-person object while the camera
  /// has no first-person lens.
  pub(crate) fn find(&mut self, socket: &WorldHostSocket) -> Option<SocketPlace> {
    let object: &WantedObject = self.objects.find_object(socket.object)?;
    let bone: Mat4 = self.animation.find_bone(object.standing?, &socket.bone, self.source)?;
    let place: Mat4 = bone * Mat4::from_translation(socket.offset);

    Some(if object.is_first_person() {
      SocketPlace {
        transform: self.camera.view.inverse() * place,
        shown: self.camera.place_first_person(place.w_axis.truncate())?,
        is_first_person: true,
      }
    } else {
      SocketPlace {
        transform: place,
        shown: place.w_axis.truncate(),
        is_first_person: false,
      }
    })
  }
}

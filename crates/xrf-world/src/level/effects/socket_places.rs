use std::sync::Arc;

use xrf_math::glam::{Mat4, Vec3};
use xrf_renderer::{CameraFrame, StaticObjectProxy};
use xrf_renderer_core::ProxyHandle;

use crate::host::object::world_host_socket::WorldHostSocket;
use crate::host::world_level_source::WorldLevelSource;
use crate::level::animation::level_animation::LevelAnimation;
use crate::level::streaming::objects::level_objects::LevelObjects;

/// Where sockets stand this frame, once the scene's objects are posed, turned as their bones are: a world object's in
/// the world, a first-person one's where the driving camera shows it through the first-person lens.
pub(crate) struct SocketPlaces<'a> {
  pub objects: &'a LevelObjects,
  pub animation: &'a mut LevelAnimation,
  pub source: &'a Arc<dyn WorldLevelSource>,
  pub camera: CameraFrame,
}

impl SocketPlaces<'_> {
  /// Where `socket` stands in renderer space, turned as its bone; none while its object or bone is not there, or for a
  /// first-person object while the camera has no first-person lens. A first-person socket's turn is its bone's in the
  /// eye carried into the world, the lens's stretch left out.
  pub(crate) fn find(&mut self, socket: &WorldHostSocket) -> Option<Mat4> {
    let (handle, is_first_person): (ProxyHandle<StaticObjectProxy>, bool) =
      self.objects.find_socket_object(socket.object)?;
    let place: Mat4 =
      self.animation.find_bone(handle, &socket.bone, self.source)? * Mat4::from_translation(socket.offset);

    if !is_first_person {
      return Some(place);
    }

    let shown: Vec3 = self.camera.place_first_person(place.w_axis.truncate())?;
    let mut world: Mat4 = self.camera.view.inverse() * place;

    world.w_axis = shown.extend(1.0);

    Some(world)
  }
}

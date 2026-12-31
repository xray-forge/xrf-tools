use std::sync::Arc;

use xrf_math::glam::{Mat4, Vec3};
use xrf_renderer_contract::CameraFrame;

use crate::host::object::world_host_anchor::WorldHostAnchor;
use crate::host::object::world_host_socket::WorldHostSocket;
use crate::host::world_level_source::WorldLevelSource;
use crate::level::animation::level_animation::LevelAnimation;
use crate::level::effects::anchor_place::AnchorPlace;
use crate::level::streaming::objects::wanted_object::WantedObject;
use crate::level::streaming::objects::wanted_objects::WantedObjects;

/// Finder of anchors' places this frame. The bones are those last posed.
pub(crate) struct AnchorPlaces<'a> {
  pub objects: &'a WantedObjects,
  pub animation: &'a mut LevelAnimation,
  pub source: &'a Arc<dyn WorldLevelSource>,
  pub camera: CameraFrame,
}

impl AnchorPlaces<'_> {
  /// Finds the place of `anchor`; `None` for a socket that [`Self::find_socket`] does not find, and for an object that
  /// is missing or attached to another.
  pub(crate) fn find(&mut self, anchor: &WorldHostAnchor) -> Option<AnchorPlace> {
    match anchor {
      WorldHostAnchor::Socket(socket) => self.find_socket(socket),
      WorldHostAnchor::Object { object, offset } => {
        let object: &WantedObject = self.objects.find(*object)?;

        object
          .attachment
          .is_none()
          .then(|| self.show(object, object.place.transform * *offset))?
      }
      WorldHostAnchor::Position(position) => Some(Self::place(Mat4::from_translation(*position))),
    }
  }

  /// Finds the place of `socket`; `None` when its object or bone is missing, or for a first-person object when the
  /// camera has no first-person lens.
  pub(crate) fn find_socket(&mut self, socket: &WorldHostSocket) -> Option<AnchorPlace> {
    let object: &WantedObject = self.objects.find(socket.object)?;
    let bone: Mat4 = self.animation.find_bone(object.standing?, &socket.bone, self.source)?;

    self.show(object, bone * Mat4::from_translation(socket.offset))
  }

  /// Returns the place at `transform` of `object`'s space, that of the eye for a first-person object; `None` for such
  /// an object when the camera has no first-person lens.
  fn show(&self, object: &WantedObject, transform: Mat4) -> Option<AnchorPlace> {
    Some(if object.is_first_person() {
      AnchorPlace {
        transform: self.camera.view.inverse() * transform,
        shown: self.camera.place_first_person(transform.w_axis.truncate())?,
        is_first_person: true,
      }
    } else {
      Self::place(transform)
    })
  }

  /// Returns the place at `transform` in the world.
  fn place(transform: Mat4) -> AnchorPlace {
    let shown: Vec3 = transform.w_axis.truncate();

    AnchorPlace {
      transform,
      shown,
      is_first_person: false,
    }
  }
}

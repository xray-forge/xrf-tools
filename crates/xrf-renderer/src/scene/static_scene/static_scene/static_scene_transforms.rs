use xrf_math::glam::{Mat4, UVec4, Vec4};
use xrf_renderer_contract::{RenderObject, StaticModelMobility, StaticObjectTransform};
use xrf_renderer_core::ProxyHandle;

use crate::scene::static_scene::item::object::static_object_proxy::StaticObjectProxy;
use crate::scene::static_scene::item::static_place::StaticPlace;
use crate::scene::static_scene::static_scene::StaticScene;

impl StaticScene {
  /// Moves movable and first-person objects to their updated transforms: place, row and object spheres, and last
  /// frame's transform on the first update this frame.
  ///
  /// A teleported object takes the new transform as last frame's. A movable object counts as a movable change at both
  /// spheres, never as a content change. Updates of removed or static objects are ignored.
  pub(crate) fn update_transforms(&mut self, updates: &[StaticObjectTransform]) {
    let frame: u64 = self.frame;
    let mut is_updated: bool = false;

    for StaticObjectTransform {
      handle,
      transform,
      is_teleport,
    } in updates
    {
      let Some(object) = self
        .objects
        .get_mut(*handle)
        .filter(|object| object.mobility.is_moving())
      else {
        log::debug!("Native viewport updated the transform of {handle:?}, which is static or gone");

        continue;
      };
      let Some(model) = self.models.get(object.model) else {
        continue;
      };
      let placed: Vec4 = transform
        .transform_point3(model.sphere.truncate())
        .extend(model.sphere.w * Self::get_scale(transform));

      // Last frame's transform precedes this frame's first update; after a teleport it is the new one, without a
      // streak.
      if let Some(bones) = &object.bones
        && (*is_teleport || object.updated_at != frame)
      {
        let before: &Mat4 = if *is_teleport { transform } else { &object.transform };

        self.geometry.bones.write(
          &bones.rows,
          bones.count * 2 * 3,
          bytemuck::cast_slice(&[Self::get_transform_rows(before)]),
        );
      }

      self.geometry.places.write(
        &object.place,
        0,
        bytemuck::bytes_of(&Self::create_object_place(*transform, object.cube, object.skin)),
      );

      for row in &object.rows {
        if let Some(row) = self.geometry.get_row_mut(*row) {
          row.sphere = placed;
        }
      }

      let before: Vec4 = object.sphere;

      object.transform = *transform;
      object.sphere = placed;
      object.updated_at = frame;
      self.updated.push(*handle);

      // A movable object changes what is drawn both where it was and where it is now.
      if object.mobility == StaticModelMobility::Movable {
        self.note_movable_change(before);
        self.note_movable_change(placed);
      }

      is_updated = true;
    }

    if is_updated {
      self.transform_updates += 1;
    }
  }

  /// Settles last frame's transform onto the current one for objects updated last frame but not this one, so stopped
  /// objects show no motion, and starts the next frame.
  pub(super) fn settle_previous_transforms(&mut self) {
    let frame: u64 = self.frame;

    for handle in std::mem::take(&mut self.previously_updated) {
      let Some(StaticObjectProxy {
        bones: Some(bones),
        transform,
        updated_at,
        ..
      }) = self.objects.get(handle)
      else {
        continue;
      };

      if *updated_at != frame {
        self.geometry.bones.write(
          &bones.rows,
          bones.count * 2 * 3,
          bytemuck::cast_slice(&[Self::get_transform_rows(transform)]),
        );
      }
    }

    self.previously_updated = std::mem::take(&mut self.updated);
    self.frame += 1;
  }

  /// Returns the number of frames with movable transform updates. Data built from object positions, such as helper
  /// boxes, is keyed by it together with [`Self::get_contents`].
  pub(crate) fn get_transform_updates(&self) -> usize {
    self.transform_updates
  }

  /// Returns the number of movable objects.
  pub(crate) fn get_movable_count(&self) -> u32 {
    self.objects.get_movable_count() as u32
  }

  /// Lists every movable object by handle.
  pub(crate) fn list_movable(&self) -> impl Iterator<Item = (ProxyHandle<RenderObject>, &StaticObjectProxy)> {
    self.objects.list_movable()
  }

  /// Creates a spawned object's place at `transform` with hemisphere `cube` and `skin` words.
  pub(super) fn create_object_place(transform: Mat4, cube: UVec4, skin: UVec4) -> StaticPlace {
    StaticPlace {
      transform,
      // A model's normals carry no hemisphere, so without a cube the bias is its whole hemisphere: half, as the engine
      // lights an object before its first estimate (`CROS_impl`'s `hemi_value` and `hemi_smooth`).
      info: Vec4::new(1.0, 0.5, -1.0, Self::get_scale(&transform)),
      cube,
      skin,
    }
  }

  /// Returns a transform as three row-major 3x4 rows, as the bones arena stores bones.
  pub(super) fn get_transform_rows(transform: &Mat4) -> [Vec4; 3] {
    let rows: Mat4 = transform.transpose();

    [rows.x_axis, rows.y_axis, rows.z_axis]
  }
}

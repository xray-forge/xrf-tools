use xrf_math::glam::{Mat4, UVec4, Vec4};
use xrf_renderer_core::ProxyHandle;

use crate::host::level::spawn::model::static_model_mobility::StaticModelMobility;
use crate::host::level::spawn::model::static_object_transform::StaticObjectTransform;
use crate::scene::static_scene::item::object::static_object_proxy::StaticObjectProxy;
use crate::scene::static_scene::item::static_place::StaticPlace;
use crate::scene::static_scene::static_scene::StaticScene;

impl StaticScene {
  /// Stands each movable object where its transform update puts it: its place, its last frame's transform where it was
  /// updated first this frame (its new one where it was teleported), and its rows' and its own sphere. A transform
  /// update changes nothing a cache of the scene holds, which leaves every movable object out, so it counts no change
  /// of what the scene holds; an update of an object gone or static is let be.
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
        .filter(|object| object.mobility == StaticModelMobility::Movable)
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

      // The transform it was drawn at last frame, which its motion is measured from: the one before this frame's first
      // update, or where it is teleported, so a teleport draws no streak.
      if let Some((bones, count)) = &object.bones
        && (*is_teleport || object.updated_at != frame)
      {
        let before: &Mat4 = if *is_teleport { transform } else { &object.transform };

        self.geometry.bones.write(
          bones,
          *count * 2 * 3,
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

      object.transform = *transform;
      object.sphere = placed;
      object.updated_at = frame;
      self.updated.push(*handle);
      is_updated = true;
    }

    if is_updated {
      self.transform_updates += 1;
    }
  }

  /// Settles the last frame's transform of each object updated the frame before and not in this one onto where it
  /// stands, so one that stopped draws no motion; then starts the next frame.
  pub(super) fn settle_previous_transforms(&mut self) {
    let frame: u64 = self.frame;

    for handle in std::mem::take(&mut self.previously_updated) {
      let Some(StaticObjectProxy {
        bones: Some((bones, count)),
        transform,
        updated_at,
        ..
      }) = self.objects.get(handle)
      else {
        continue;
      };

      if *updated_at != frame {
        self.geometry.bones.write(
          bones,
          *count * 2 * 3,
          bytemuck::cast_slice(&[Self::get_transform_rows(transform)]),
        );
      }
    }

    self.previously_updated = std::mem::take(&mut self.updated);
    self.frame += 1;
  }

  /// Transform updates of movable objects so far, by frames any was updated in: what a view builds from where objects
  /// stand but no cache keeps, such as the helpers' boxes, is keyed by it beside [`Self::get_contents`].
  pub(crate) fn get_transform_updates(&self) -> usize {
    self.transform_updates
  }

  /// The movable objects standing.
  pub(crate) fn get_movable_count(&self) -> u32 {
    self
      .objects
      .as_slice()
      .iter()
      .filter(|object| object.mobility == StaticModelMobility::Movable)
      .count() as u32
  }

  /// Every movable object standing, by its handle.
  pub(crate) fn list_movable(&self) -> impl Iterator<Item = (ProxyHandle<StaticObjectProxy>, &StaticObjectProxy)> {
    self
      .objects
      .iter()
      .filter(|(_, object)| object.mobility == StaticModelMobility::Movable)
  }

  /// A spawned object's place record, standing at `transform` with its hemisphere `cube` and its `skin` words.
  pub(super) fn create_object_place(transform: Mat4, cube: UVec4, skin: UVec4) -> StaticPlace {
    StaticPlace {
      transform,
      // A model's normals carry no hemisphere, so the bias is its whole hemisphere where no cube lights it: half, as
      // the engine lights an object before its first estimate (`CROS_impl`'s `hemi_value` and `hemi_smooth`).
      info: Vec4::new(1.0, 0.5, -1.0, Self::get_scale(&transform)),
      cube,
      skin,
    }
  }

  /// A transform as three rows of a row-major 3x4, as the bones arena holds a bone's.
  pub(super) fn get_transform_rows(transform: &Mat4) -> [Vec4; 3] {
    let rows: Mat4 = transform.transpose();

    [rows.x_axis, rows.y_axis, rows.z_axis]
  }
}

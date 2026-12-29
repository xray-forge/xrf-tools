use xrf_error::{XrfError, XrfResult};
use xrf_math::glam::{Mat4, UVec4, Vec4};
use xrf_renderer_contract::{RenderModel, RenderObject, StaticModelMobility, StaticModelPlace};
use xrf_renderer_core::{FrameEncoder, ProxyHandle, Span};

use crate::scene::static_scene::draw::slot::static_row::StaticRow;
use crate::scene::static_scene::draw::static_list_capacities::StaticListCapacities;
use crate::scene::static_scene::item::model::static_model_skin::StaticModelSkin;
use crate::scene::static_scene::item::object::static_object_bones::StaticObjectBones;
use crate::scene::static_scene::item::object::static_object_proxy::StaticObjectProxy;
use crate::scene::static_scene::item::static_place::StaticPlace;
use crate::scene::static_scene::static_scene::StaticScene;

impl StaticScene {
  /// Adds a spawned object at the handle the world allocated: a place, its bone rows, in the bind pose when skinned,
  /// and a row in each slot of its model.
  ///
  /// # Errors
  ///
  /// Returns an error when the handle is taken, the model is not in the scene, or a buffer would outgrow the device's
  /// limit; the scene is then unchanged.
  pub(crate) fn add_object(
    &mut self,
    device: &wgpu::Device,
    encoder: &mut FrameEncoder,
    handle: ProxyHandle<RenderObject>,
    model: ProxyHandle<RenderModel>,
    place: &StaticModelPlace,
  ) -> XrfResult {
    if self.objects.is_held(handle) {
      return Err(XrfError::invalid(format!(
        "Object posted at {handle:?}, which holds one already"
      )));
    }

    let Some(proxy) = self.models.get(model) else {
      return Err(XrfError::invalid(format!(
        "Spawned object {} stands as a model no longer in the scene",
        place.object
      )));
    };
    let slots: Vec<u32> = proxy.slots.iter().map(|it| it.slot).collect();
    let capacities: StaticListCapacities = proxy.count_capacities();
    let sphere: Vec4 = proxy.sphere;
    let vertex_start: u32 = proxy.vertex_start;
    let model_skin: Option<StaticModelSkin> = proxy.skin;
    let matrix: Mat4 = place.transform;
    let placed: Vec4 = matrix
      .transform_point3(sphere.truncate())
      .extend(sphere.w * Self::get_scale(&matrix));

    self.cull.check_capacities(device, &capacities)?;

    let span: Span = self.geometry.places.allocate(device, encoder, 1)?;
    let skeleton: Option<u32> = model_skin.map(|skin| skin.bones);
    let bones: Option<StaticObjectBones> = match self.put_bones(device, encoder, place, skeleton) {
      Ok(bones) => bones,
      Err(error) => {
        self.geometry.places.free(span);

        return Err(error);
      }
    };
    let cube: UVec4 = place.lighting.map_or(UVec4::ZERO, Self::pack_cube);
    let flags: u32 = StaticPlace::get_mobility_flags(place.mobility);
    let skin: UVec4 = match (&bones, model_skin) {
      (Some(bones), Some(skin)) => UVec4::new(
        bones.rows.get_offset(),
        skin.first_link,
        vertex_start,
        (bones.count & StaticPlace::BONES) | flags,
      ),
      (Some(bones), None) => UVec4::new(bones.rows.get_offset(), 0, 0, flags),
      _ => UVec4::ZERO,
    };

    self.geometry.places.write(
      &span,
      0,
      bytemuck::bytes_of(&Self::create_object_place(matrix, cube, skin)),
    );

    let rows: Vec<ProxyHandle<StaticRow>> = slots
      .into_iter()
      .map(|slot| {
        self.geometry.add_row(StaticRow {
          sphere: placed,
          place: span.get_offset(),
          slot,
          lod: StaticRow::NO_LOD,
          band: StaticRow::pack_band(0, 1, 1) | StaticRow::get_mobility_flags(place.mobility),
        })
      })
      .collect();

    self.cull.add_capacities(&capacities);
    self.note_object_change(model, place.mobility, placed);

    let replaced: Option<ProxyHandle<RenderObject>> = self.objects.insert(
      handle,
      StaticObjectProxy {
        object: place.object,
        model,
        place: span,
        bones,
        rows,
        capacities,
        transform: matrix,
        sphere: placed,
        mobility: place.mobility,
        cube,
        skin,
        updated_at: 0,
      },
    );

    // An object added again replaces the earlier one.
    if let Some(replaced) = replaced {
      self.remove_object(replaced);
    }

    Ok(())
  }

  /// Removes a spawned object with its place, bone rows and rows. Returns false if it is already gone.
  pub(crate) fn remove_object(&mut self, handle: ProxyHandle<RenderObject>) -> bool {
    let Some(object) = self.objects.remove(handle) else {
      return false;
    };

    for row in object.rows {
      self.geometry.remove_row(row);
    }

    self.cull.remove_capacities(&object.capacities);
    self.geometry.places.free(object.place);

    if let Some(bones) = object.bones {
      self.geometry.bones.free(bones.rows);
    }

    self.note_object_change(object.model, object.mobility, object.sphere);

    true
  }

  /// Allocates the bone rows of a spawned object, or returns `None` when it needs none.
  ///
  /// A skinned model gets `bones` for this frame and the last, in the bind pose until a pose is written. A movable
  /// object then gets last frame's transform, set to its current one.
  fn put_bones(
    &mut self,
    device: &wgpu::Device,
    encoder: &mut FrameEncoder,
    place: &StaticModelPlace,
    bones: Option<u32>,
  ) -> XrfResult<Option<StaticObjectBones>> {
    let count: u32 = bones.map_or(0, |bones| bones.max(1));
    let mut written: Vec<[Vec4; 3]> = vec![[Vec4::X, Vec4::Y, Vec4::Z]; count as usize * 2];

    if place.mobility.is_moving() {
      written.push(Self::get_transform_rows(&place.transform));
    }

    if written.is_empty() {
      return Ok(None);
    }

    let rows: Span = self
      .geometry
      .bones
      .allocate(device, encoder, written.len() as u32 * 3)?;

    self.geometry.bones.write(&rows, 0, bytemuck::cast_slice(&written));

    Ok(Some(StaticObjectBones { rows, count }))
  }

  /// Records that an object of `model` was added or removed, at its sphere.
  fn note_object_change(&mut self, model: ProxyHandle<RenderModel>, mobility: StaticModelMobility, sphere: Vec4) {
    // A first-person object has no place in the world, so no cache, shadow or ray meets it.
    if mobility != StaticModelMobility::FirstPerson {
      self.note_change(sphere, self.is_model_traced(model));
    }

    if mobility == StaticModelMobility::Movable {
      self.note_movable_change(sphere);
    }
  }
}

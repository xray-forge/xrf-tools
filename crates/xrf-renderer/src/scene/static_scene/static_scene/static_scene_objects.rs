use xrf_error::{XrfError, XrfResult};
use xrf_math::glam::{Mat4, UVec4, Vec4};
use xrf_renderer_contract::{RenderModel, RenderObject, StaticModelMobility, StaticModelPlace};
use xrf_renderer_core::{ProxyHandle, Span};

use crate::scene::static_scene::draw::slot::static_row::StaticRow;
use crate::scene::static_scene::draw::static_batch::StaticBatch;
use crate::scene::static_scene::item::model::static_model_skin::StaticModelSkin;
use crate::scene::static_scene::item::object::static_object_bones::StaticObjectBones;
use crate::scene::static_scene::item::object::static_object_proxy::StaticObjectProxy;
use crate::scene::static_scene::item::static_place::StaticPlace;
use crate::scene::static_scene::static_scene::StaticScene;

impl StaticScene {
  /// Stands a spawned object as a model in the scene at the handle its poster allocated: a place, its bone matrices in
  /// the bind pose where the model is skinned, and a row a slot of the model.
  ///
  /// # Errors
  ///
  /// Returns an error for a handle that holds an object already, a model no longer in the scene, or when a buffer would
  /// outgrow what the device allows; the scene is left as it was.
  pub(crate) fn add_object(
    &mut self,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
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
    let capacities: [u32; StaticBatch::LIST_COUNT] = proxy.count_capacities();
    let sphere: Vec4 = proxy.sphere;
    let vertex_start: u32 = proxy.vertex_start;
    let model_skin: Option<StaticModelSkin> = proxy.skin;
    let matrix: Mat4 = place.transform;
    let placed: Vec4 = matrix
      .transform_point3(sphere.truncate())
      .extend(sphere.w * Self::get_scale(&matrix));

    self.cull.check_capacities(device, &capacities)?;

    let span: Span = self.geometry.places.allocate(device, queue, 1)?;
    let skeleton: Option<u32> = model_skin.map(|skin| skin.bones);
    let bones: Option<StaticObjectBones> = match self.put_bones(device, queue, place, skeleton) {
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

    // An object stood again replaces where it stood.
    if let Some(replaced) = replaced {
      self.remove_object(replaced);
    }

    Ok(())
  }

  /// Takes a spawned object out of the scene: its place, bone matrices and rows; false for one already gone.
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

  /// Takes the bone rows a spawned object needs: a skinned model's `bones`, this frame's and the last's, then a movable
  /// object's last frame's transform; `None` for one that needs none. Both hold the bind pose until a pose is written,
  /// and the last frame's transform where the object stands now.
  fn put_bones(
    &mut self,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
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

    let rows: Span = self.geometry.bones.allocate(device, queue, written.len() as u32 * 3)?;

    self.geometry.bones.write(&rows, 0, bytemuck::cast_slice(&written));

    Ok(Some(StaticObjectBones { rows, count }))
  }

  /// Counts the coming or going of a spawned object standing as `model`, at its sphere.
  fn note_object_change(&mut self, model: ProxyHandle<RenderModel>, mobility: StaticModelMobility, sphere: Vec4) {
    // A first-person object stands nowhere in the world, so no cache, shadow or ray meets it.
    if mobility != StaticModelMobility::FirstPerson {
      self.note_change(sphere, self.is_model_traced(model));
    }

    if mobility == StaticModelMobility::Movable {
      self.note_movable_change(sphere);
    }
  }
}

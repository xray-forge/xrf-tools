use xrf_math::glam::Vec4;
use xrf_math::{Aabb, Vector3d};
use xrf_renderer_contract::{
  CameraFrustum, RenderModel, RenderObject, RenderPoolUse, RenderSector, RenderStaticReport, StaticLayout,
  StaticModelMobility,
};
use xrf_renderer_core::{FrameEncoder, ProxyHandle, ProxyStore};

use crate::scene::static_scene::draw::static_cull_scratch::StaticCullScratch;
use crate::scene::static_scene::draw::static_sight::StaticSight;
use crate::scene::static_scene::draw::static_sight_sphere::StaticSightSphere;
use crate::scene::static_scene::geometry::static_geometry::StaticGeometry;
use crate::scene::static_scene::item::model::static_model_proxy::StaticModelProxy;
use crate::scene::static_scene::item::object::static_object_proxy::StaticObjectProxy;
use crate::scene::static_scene::item::object::static_objects::StaticObjects;
use crate::scene::static_scene::item::sector::static_sector_proxy::StaticSectorProxy;
use crate::scene::static_scene::item::static_sorted_place::StaticSortedPlace;
use crate::scene::static_scene::item::static_swaying_place::StaticSwayingPlace;
use crate::scene::static_scene::static_change_log::StaticChangeLog;
use crate::scene::static_scene::surface::static_surfaces::StaticSurfaces;
use crate::scene::static_scene::trace::static_trace_model::StaticTraceModel;
use crate::scene::static_scene::trace::static_trace_object::StaticTraceObject;
use crate::scene::static_scene::trace::static_trace_sector::StaticTraceSector;

mod static_scene_lighting;
mod static_scene_models;
mod static_scene_objects;
mod static_scene_picks;
mod static_scene_sectors;
mod static_scene_transforms;

/// Most clusters in a spawned model's row, since the row cull walks them on one thread.
const MODEL_ROW_CLUSTERS: usize = 32;

/// Static geometry of a level on the GPU, with its sectors, spawned models and objects found by handle.
///
/// Items take ranges of shared buffers and share their surfaces.
pub(crate) struct StaticScene {
  pub geometry: StaticGeometry,
  pub surfaces: StaticSurfaces,
  pub cull: StaticCullScratch,
  sectors: ProxyStore<StaticSectorProxy, RenderSector>,
  models: ProxyStore<StaticModelProxy, RenderModel>,
  objects: StaticObjects,
  /// Every place that sways.
  swaying: Vec<StaticSwayingPlace>,
  /// Farthest reach of any swaying vertex from its tree's foot, weighted by rigidity and scaled by its place.
  sway_reach: f32,
  /// Items added and removed, for which kept views are redrawn. A model alone has no position, so its sphere touches
  /// nothing.
  contents: StaticChangeLog,
  /// Movable objects moved, posed, added and removed, at their spheres before and after the change.
  movable_contents: StaticChangeLog,
  /// Changes to the traced geometry (`get_traced_contents`).
  traced_contents: usize,
  /// Frames with any movable transform update.
  transform_updates: usize,
  /// Movable objects updated this frame and the previous one. Those not updated again get last frame's transform
  /// settled onto their current one.
  updated: Vec<ProxyHandle<RenderObject>>,
  previously_updated: Vec<ProxyHandle<RenderObject>>,
  /// Frames prepared so far, which stamp a movable object's last update.
  frame: u64,
}

impl StaticScene {
  /// Sphere of a change without a position.
  const NOWHERE: Vec4 = Vec4::new(0.0, 0.0, 0.0, -1.0);

  pub(crate) fn new(device: &wgpu::Device) -> Self {
    Self {
      geometry: StaticGeometry::new(device),
      surfaces: StaticSurfaces::new(device),
      cull: StaticCullScratch::new(device),
      sectors: ProxyStore::new(),
      models: ProxyStore::new(),
      objects: StaticObjects::default(),
      swaying: Vec::new(),
      sway_reach: 0.0,
      contents: StaticChangeLog::default(),
      movable_contents: StaticChangeLog::default(),
      traced_contents: 0,
      transform_updates: 0,
      updated: Vec::new(),
      previously_updated: Vec::new(),
      frame: 1,
    }
  }

  /// Returns the use of the scene's pools, the start of its static report.
  pub(crate) fn get_pools(&self) -> RenderStaticReport {
    RenderStaticReport {
      surface_list: RenderPoolUse {
        used: 0,
        capacity: self.cull.get_list_capacity(),
      },
      movable_objects: self.get_movable_count(),
      ..self.geometry.get_pools()
    }
  }

  /// Writes a skinned object's pose as bone matrices from the bind pose, three rows a bone, for this frame and the
  /// last.
  ///
  /// Bones missing from a slice get the identity. A movable object's pose counts as a change of it.
  pub(crate) fn write_pose(
    &mut self,
    handle: ProxyHandle<RenderObject>,
    current: &[[Vec4; 3]],
    previous: &[[Vec4; 3]],
  ) {
    let Some(object) = self.objects.get(handle) else {
      return;
    };
    let Some(bones) = object.bones.as_ref() else {
      return;
    };
    let movable: Option<Vec4> = (object.mobility == StaticModelMobility::Movable).then_some(object.sphere);
    let count: usize = bones.count as usize;
    let mut rows: Vec<[Vec4; 3]> = vec![[Vec4::X, Vec4::Y, Vec4::Z]; count * 2];

    for (to, from) in rows[..count].iter_mut().zip(current) {
      *to = *from;
    }

    for (to, from) in rows[count..].iter_mut().zip(previous) {
      *to = *from;
    }

    self.geometry.bones.write(&bones.rows, 0, bytemuck::cast_slice(&rows));

    if let Some(sphere) = movable {
      self.note_movable_change(sphere);
    }
  }

  /// Returns whether the device traces rays, so the vertices and indices are also acceleration structure input.
  pub(crate) fn is_traced(&self) -> bool {
    self.geometry.is_traced()
  }

  /// Returns every sector with its traced geometry: deferred baked sections and instanced meshes.
  pub(crate) fn list_trace_sectors(&self) -> impl Iterator<Item = StaticTraceSector<'_>> {
    self.sectors.iter().map(|(_, sector)| StaticTraceSector {
      sector: sector.sector,
      sections: sector.trace_geometries.as_slice(),
      groups: sector.trace_groups.as_slice(),
    })
  }

  /// Returns every traced model that objects of the scene use, with its traced parts.
  pub(crate) fn list_trace_models(&self) -> impl Iterator<Item = StaticTraceModel<'_>> {
    self
      .models
      .iter()
      .filter(|(_, model)| !model.trace_geometries.is_empty())
      .map(|(handle, model)| StaticTraceModel {
        model: handle,
        geometries: model.trace_geometries.as_slice(),
      })
  }

  /// Returns every static traced object, each an instance of the scene's trace.
  pub(crate) fn list_trace_objects(&self) -> impl Iterator<Item = StaticTraceObject<'_>> {
    self.list_traced(
      self
        .objects
        .iter()
        .filter(|(_, object)| object.mobility == StaticModelMobility::Static),
    )
  }

  /// Returns every movable traced object. A view's top level places them each frame; the scene's trace holds none.
  pub(crate) fn list_traced_movable(&self) -> impl Iterator<Item = StaticTraceObject<'_>> {
    self.list_traced(self.objects.list_movable())
  }

  /// Returns whether a model is traced: it is in the scene and has a rigid part. Skinned models are not traced.
  fn is_model_traced(&self, model: ProxyHandle<RenderModel>) -> bool {
    self
      .models
      .get(model)
      .is_some_and(|model| !model.trace_geometries.is_empty())
  }

  /// Returns the traced ones of `objects`.
  fn list_traced<'s>(
    &'s self,
    objects: impl Iterator<Item = (ProxyHandle<RenderObject>, &'s StaticObjectProxy)> + 's,
  ) -> impl Iterator<Item = StaticTraceObject<'s>> + 's {
    objects
      .filter(|(_, object)| self.is_model_traced(object.model))
      .map(|(_, object)| StaticTraceObject {
        model: object.model,
        place: object.place.get_offset(),
        transform: &object.transform,
      })
  }

  /// Returns the items added and removed so far, which a cache stores and passes to `is_changed_since`.
  pub(crate) fn get_contents(&self) -> usize {
    self.contents.get_count()
  }

  /// Returns whether an item was added or removed after the count `since` with a sphere that `touches` accepts. Always
  /// true when the log no longer reaches back that far.
  pub(crate) fn is_changed_since(&self, since: usize, touches: impl Fn(Vec4) -> bool) -> bool {
    self.contents.is_changed_since(since, touches)
  }

  /// Returns the changes so far to the traced geometry: sectors, rigid models and their objects. Skinned models and
  /// their objects do not count.
  pub(crate) fn get_traced_contents(&self) -> usize {
    self.traced_contents
  }

  /// Returns the movable objects' changes so far (moved, posed, added, removed), which a draw stores and passes to
  /// `is_movable_changed_since`.
  pub(crate) fn get_movable_contents(&self) -> usize {
    self.movable_contents.get_count()
  }

  /// Returns whether a movable object changed after the count `since` with a sphere, before or after the change, that
  /// `touches` accepts. Always true past the log's reach.
  pub(crate) fn is_movable_changed_since(&self, since: usize, touches: impl Fn(Vec4) -> bool) -> bool {
    self.movable_contents.is_changed_since(since, touches)
  }

  /// Records an item added or removed at `sphere`, and a change of the traced geometry when `is_traced`.
  fn note_change(&mut self, sphere: Vec4, is_traced: bool) {
    self.contents.note(sphere);
    self.traced_contents += usize::from(is_traced);
  }

  /// Records a change of a movable object at a sphere it stood at.
  fn note_movable_change(&mut self, sphere: Vec4) {
    self.movable_contents.note(sphere);
  }

  /// Uploads the changes since the last frame and prepares the culls' buffers.
  pub(crate) fn prepare_draws(&mut self, device: &wgpu::Device, encoder: &mut FrameEncoder) {
    self.settle_previous_transforms();
    self.geometry.flush(device, encoder);
    self.cull.prepare(encoder);
  }

  /// Returns every place that sways.
  pub(crate) fn list_swaying(&self) -> &[StaticSwayingPlace] {
    &self.swaying
  }

  /// Returns the boxes the level stands in: its sectors', or where none has bounds the one around its objects.
  ///
  /// First-person objects are left out, since their places are in the eye's space.
  pub(crate) fn list_level_bounds(&self) -> Vec<Aabb> {
    let sectors: Vec<Aabb> = self
      .sectors
      .as_slice()
      .iter()
      .filter_map(|sector| sector.bounds)
      .collect();

    if !sectors.is_empty() {
      return sectors;
    }

    self
      .objects
      .as_slice()
      .iter()
      .filter(|object| object.mobility != StaticModelMobility::FirstPerson)
      .map(|object| Aabb {
        min: Vector3d::from(object.sphere.truncate() - object.sphere.w),
        max: Vector3d::from(object.sphere.truncate() + object.sphere.w),
      })
      .reduce(|held, other| held.merge(&other))
      .into_iter()
      .collect()
  }

  /// Returns the factor that turns the wind's amplitude into the farthest lean of any tree, in metres.
  pub(crate) fn get_sway_reach(&self) -> f32 {
    self.sway_reach
  }

  /// Returns the parts with their own passes that may be seen through `frustum`.
  pub(crate) fn get_sight(&self, frustum: &CameraFrustum) -> StaticSight {
    let mut seen: StaticSight = StaticSight::default();

    for StaticSightSphere { sphere, sight } in self.list_sights() {
      if (seen | sight) != seen && frustum.reaches(sphere) {
        seen |= sight;

        if seen == StaticSight::ALL {
          break;
        }
      }
    }

    seen
  }

  /// Returns whether any of the loaded sectors and objects has water, in sight or not.
  pub(crate) fn has_water(&self) -> bool {
    self.list_sights().any(|it| it.sight.is_water())
  }

  /// Returns the bounding spheres in `frustum` of the sector slots and objects whose sight `is_wanted` accepts.
  pub(crate) fn list_seen_spheres<'s>(
    &'s self,
    frustum: &'s CameraFrustum,
    is_wanted: impl Fn(StaticSight) -> bool + 's,
  ) -> impl Iterator<Item = Vec4> + 's {
    self
      .list_sights()
      .filter(move |it| is_wanted(it.sight) && frustum.reaches(it.sphere))
      .map(|it| it.sphere)
  }

  /// Returns the sector slots and objects with their own passes, each with its bounding sphere.
  fn list_sights(&self) -> impl Iterator<Item = StaticSightSphere> {
    let sectors = self
      .sectors
      .as_slice()
      .iter()
      .flat_map(|sector| sector.sights.iter().copied());
    // A first-person object's sphere is in the eye's space, so no view's frustum can test it.
    let objects = self
      .objects
      .as_slice()
      .iter()
      .filter(|object| object.mobility != StaticModelMobility::FirstPerson)
      .filter_map(|object| {
        let model: &StaticModelProxy = self.models.get(object.model)?;

        (!model.sight.is_empty()).then_some(StaticSightSphere {
          sphere: object.sphere,
          sight: model.sight,
        })
      });

    sectors.chain(objects)
  }

  /// Returns the spawned objects with translucent surfaces and the level's strictly sorted runs, which a view sorts
  /// back to front.
  ///
  /// A first-person object's translucent parts are not drawn: its sphere is in the eye's space, so it would be culled
  /// and sorted as if it stood near the world's origin.
  pub(crate) fn list_sorted_places(&self) -> impl Iterator<Item = StaticSortedPlace<'_>> {
    let objects = self
      .objects
      .as_slice()
      .iter()
      .filter(|object| object.mobility != StaticModelMobility::FirstPerson)
      .filter_map(|object| {
        let model: &StaticModelProxy = self.models.get(object.model)?;

        (!model.sorted.is_empty()).then(|| StaticSortedPlace {
          sphere: object.sphere,
          place: object.place.get_offset(),
          layout: StaticLayout::Model,
          clusters: &model.sorted,
        })
      });
    let runs = self
      .sectors
      .as_slice()
      .iter()
      .flat_map(|sector| sector.sorted_runs.iter())
      .map(|run| StaticSortedPlace {
        sphere: run.sphere,
        place: run.place.unwrap_or(self.geometry.get_origin()),
        layout: run.layout,
        clusters: std::slice::from_ref(&run.clusters),
      });

    objects.chain(runs)
  }
}

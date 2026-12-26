use xrf_math::glam::{Vec3, Vec4};
use xrf_renderer_contract::{
  CameraFrustum, RenderModel, RenderObject, RenderPoolUse, RenderSector, RenderStaticReport, StaticLayout,
  StaticModelMobility,
};
use xrf_renderer_core::{ProxyHandle, ProxyStore};

use crate::frame::frame_encoder::FrameEncoder;
use crate::scene::static_scene::draw::static_cull_scratch::StaticCullScratch;
use crate::scene::static_scene::draw::static_sight::StaticSight;
use crate::scene::static_scene::draw::static_sight_sphere::StaticSightSphere;
use crate::scene::static_scene::geometry::static_geometry::StaticGeometry;
use crate::scene::static_scene::item::model::static_model_proxy::StaticModelProxy;
use crate::scene::static_scene::item::object::static_object_proxy::StaticObjectProxy;
use crate::scene::static_scene::item::object::static_objects::StaticObjects;
use crate::scene::static_scene::item::static_sector_proxy::StaticSectorProxy;
use crate::scene::static_scene::item::static_sorted_place::StaticSortedPlace;
use crate::scene::static_scene::item::static_swaying_place::StaticSwayingPlace;
use crate::scene::static_scene::static_change_log::StaticChangeLog;
use crate::scene::static_scene::static_depth_range::StaticDepthRange;
use crate::scene::static_scene::surface::static_surfaces::StaticSurfaces;
use crate::scene::static_scene::trace::static_trace_model::StaticTraceModel;
use crate::scene::static_scene::trace::static_trace_object::StaticTraceObject;
use crate::scene::static_scene::trace::static_trace_sector::StaticTraceSector;

mod static_band_slots;
mod static_instanced_mesh;
mod static_scene_impostors;
mod static_scene_instances;
mod static_scene_lighting;
mod static_scene_models;
mod static_scene_objects;
mod static_scene_picks;
mod static_scene_sectors;
mod static_scene_transforms;

/// Clusters a spawned model's row holds at most: the row cull walks a row's clusters on one thread.
const MODEL_ROW_CLUSTERS: usize = 32;

/// A level's static geometry on the GPU, as sectors, spawned models and the objects standing as them are added and
/// removed: the geometry's buffers each item takes ranges of, the surfaces every item shares, what a frame's culls
/// write into, and the items themselves, found by handle.
pub(crate) struct StaticScene {
  pub geometry: StaticGeometry,
  pub surfaces: StaticSurfaces,
  pub cull: StaticCullScratch,
  sectors: ProxyStore<StaticSectorProxy, RenderSector>,
  models: ProxyStore<StaticModelProxy, RenderModel>,
  objects: StaticObjects,
  /// Every place that sways.
  swaying: Vec<StaticSwayingPlace>,
  /// The farthest any swaying vertex reaches from its tree's foot, weighted by its rigidity and scaled by its place.
  sway_reach: f32,
  /// Items added and removed, which a view drawn with another count is drawn again for; an item standing nowhere, a
  /// model alone, is logged nowhere.
  contents: StaticChangeLog,
  /// Movable objects moved, posed, added and removed, at their spheres before and after, which what draws them over a
  /// kept layer draws again for.
  movable_contents: StaticChangeLog,
  /// Changes of what rays are traced against (`get_traced_contents`).
  traced_contents: usize,
  /// Frames with any movable transform update; no cache counts them.
  transform_updates: usize,
  /// Movable objects updated this frame and the previous one; those not updated again get last frame's transform
  /// settled onto their current one.
  updated: Vec<ProxyHandle<RenderObject>>,
  previously_updated: Vec<ProxyHandle<RenderObject>>,
  /// Frames prepared so far, used to stamp a movable object's last update.
  frame: u64,
}

impl StaticScene {
  /// Where an item standing nowhere of its own changes the scene: no sphere reaches it.
  const NOWHERE: Vec4 = Vec4::new(0.0, 0.0, 0.0, -1.0);

  pub(crate) fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
    Self {
      geometry: StaticGeometry::new(device, queue),
      surfaces: StaticSurfaces::new(device, queue),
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

  /// How full the scene's pools are: what a report of its static draws starts from.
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

  /// Stands a skinned object in a pose: each bone's matrix as three rows, from its bind to where it stands, this frame
  /// and the last, as many as its model has bones each; written with the scene's other changes. A movable one's pose
  /// counts as its change.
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

  /// Whether the device traces rays, so the vertices and indices are acceleration structures' input.
  pub(crate) fn is_traced(&self) -> bool {
    self.geometry.is_traced()
  }

  /// Every sector in the scene with its deferred baked sections and instanced meshes, which the level's acceleration
  /// structures take.
  pub(crate) fn list_trace_sectors(&self) -> impl Iterator<Item = StaticTraceSector<'_>> {
    self.sectors.iter().map(|(_, sector)| StaticTraceSector {
      sector: sector.sector,
      sections: sector.trace_geometries.as_slice(),
      groups: sector.trace_groups.as_slice(),
    })
  }

  /// Every spawned model the scene's objects stand as that the level's acceleration structures take, with its traced
  /// parts.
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

  /// Lists every static spawned object rays are traced against, which the scene's trace holds an instance of.
  pub(crate) fn list_trace_objects(&self) -> impl Iterator<Item = StaticTraceObject<'_>> {
    self.list_traced(
      self
        .objects
        .iter()
        .filter(|(_, object)| object.mobility == StaticModelMobility::Static),
    )
  }

  /// Lists every movable traced object. A view's top level places them each frame; the scene's trace holds none.
  pub(crate) fn list_traced_movable(&self) -> impl Iterator<Item = StaticTraceObject<'_>> {
    self.list_traced(self.objects.list_movable())
  }

  /// Whether rays are traced against a model: one in the scene with a rigid part, as a skinned one is left out.
  fn is_model_traced(&self, model: ProxyHandle<RenderModel>) -> bool {
    self
      .models
      .get(model)
      .is_some_and(|model| !model.trace_geometries.is_empty())
  }

  /// Lists the traced ones of `objects`.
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

  /// Items added and removed so far: what a cache notes it was drawn with, and asks `is_changed_since` about.
  pub(crate) fn get_contents(&self) -> usize {
    self.contents.get_count()
  }

  /// Whether an item added or removed since the scene held `since` changes stands where `touches` says a sphere in the
  /// world reaches what a cache holds; anything did where the log no longer reaches back that far.
  pub(crate) fn is_changed_since(&self, since: usize, touches: impl Fn(Vec4) -> bool) -> bool {
    self.contents.is_changed_since(since, touches)
  }

  /// Changes so far of what rays are traced against: the sectors, the rigid models and the objects standing as those. A
  /// skinned model or its object coming or going, as a level's creatures do, is none.
  pub(crate) fn get_traced_contents(&self) -> usize {
    self.traced_contents
  }

  /// Movable objects' changes so far (moved, posed, added, removed): what a draw of them over a kept layer notes it was
  /// drawn with, and asks `is_movable_changed_since` about.
  pub(crate) fn get_movable_contents(&self) -> usize {
    self.movable_contents.get_count()
  }

  /// Whether a movable object changed since the scene held `since` movable changes where `touches` says a sphere in the
  /// world, its own before or after the change, reaches what a draw holds; anything did past the log's reach.
  pub(crate) fn is_movable_changed_since(&self, since: usize, touches: impl Fn(Vec4) -> bool) -> bool {
    self.movable_contents.is_changed_since(since, touches)
  }

  /// Counts a change of what the scene holds, at the sphere of the item added or removed, and of what rays are traced
  /// against where they are against the item (`is_traced`).
  fn note_change(&mut self, sphere: Vec4, is_traced: bool) {
    self.contents.note(sphere);
    self.traced_contents += usize::from(is_traced);
  }

  /// Counts a change of a movable object, at a sphere it stood at.
  fn note_movable_change(&mut self, sphere: Vec4) {
    self.movable_contents.note(sphere);
  }

  /// Uploads what was added, changed and removed since the last frame, and readies the culls' buffers for the frame.
  pub(crate) fn prepare_draws(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, encoder: &mut FrameEncoder) {
    self.settle_previous_transforms();
    self.geometry.flush(device, queue);
    self.cull.prepare(encoder);
  }

  /// Every place that sways.
  pub(crate) fn list_swaying(&self) -> &[StaticSwayingPlace] {
    &self.swaying
  }

  /// How far along `direction`, normalized, the level's sectors stand: the nearest and the farthest any reaches, empty
  /// while it holds no sector.
  pub(crate) fn get_depth_range(&self, direction: Vec3) -> StaticDepthRange {
    self
      .sectors
      .as_slice()
      .iter()
      .map(|sector| StaticDepthRange::from_sphere(sector.sphere, direction))
      .fold(StaticDepthRange::EMPTY, StaticDepthRange::union)
  }

  /// How far up all the level's sectors draw stands, its lowest and its highest, empty while it holds no sector: tighter
  /// than `get_depth_range` upwards, whose spheres are as high as a sector is wide.
  pub(crate) fn get_heights(&self) -> StaticDepthRange {
    self
      .sectors
      .as_slice()
      .iter()
      .map(|sector| sector.heights)
      .fold(StaticDepthRange::EMPTY, StaticDepthRange::union)
  }

  /// What the wind's amplitude is multiplied by to give the farthest any tree leans, in metres.
  pub(crate) fn get_sway_reach(&self) -> f32 {
    self.sway_reach
  }

  /// What of the scene drawn by passes of its own may be seen through a view's `frustum`.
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

  /// Bounding spheres within `frustum` of the sector slots and objects whose sight `is_wanted` accepts.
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

  /// The sector slots and own-pass objects, each with its bounding sphere.
  fn list_sights(&self) -> impl Iterator<Item = StaticSightSphere> {
    let sectors = self
      .sectors
      .as_slice()
      .iter()
      .flat_map(|sector| sector.sights.iter().copied());
    // A first-person object's sphere stands in the eye's space, which no view's frustum is in.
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

  /// The spawned objects with translucent surfaces and the level's strictly sorted translucent runs, which a view draws
  /// back to front itself. A first-person object's translucent parts are not drawn: sorted by their sphere, which stands
  /// in the eye's space, they would be culled and ordered as if they stood near the world's origin.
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

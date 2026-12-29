use std::sync::atomic::{AtomicU64, Ordering};

use xrf_collections::{HashMap, VecDeque};
use xrf_renderer_contract::RenderModel;
use xrf_renderer_core::{BufferInit, ProxyHandle};

use crate::frame::frame_upload::FrameUpload;
use crate::scene::static_scene::static_scene::StaticScene;
use crate::scene::static_scene::trace::drawable_trace_instance::DrawableTraceInstance;
use crate::scene::static_scene::trace::static_trace::trace_blas::TraceBlas;
use crate::scene::static_scene::trace::static_trace::trace_inputs::TraceInputs;
use crate::scene::static_scene::trace::static_trace::trace_pending_build::TracePendingBuild;
use crate::scene::static_scene::trace::static_trace::trace_sector::TraceSector;
use crate::scene::static_scene::trace::static_trace::trace_structure::TraceStructure;
use crate::scene::static_scene::trace::static_trace::trace_structures::TraceStructures;
use crate::scene::static_scene::trace::static_trace::trace_tlas_instance::TraceTlasInstance;
use crate::scene::static_scene::trace::static_trace_group::StaticTraceGroup;
use crate::scene::static_scene::trace::static_trace_instance::StaticTraceInstance;
use crate::scene::static_scene::trace::static_trace_record::StaticTraceRecord;
use crate::scene::static_scene::trace::static_trace_swaying::StaticTraceSwaying;

mod static_trace_build;
mod trace_blas;
mod trace_inputs;
mod trace_listing;
mod trace_pending_build;
mod trace_sector;
mod trace_structure;
pub(crate) mod trace_structures;
mod trace_tlas_instance;

/// Static geometry of a level for hardware ray queries, as bottom-level acceleration structures and the instances of a
/// top level.
///
/// One structure holds a sector's deferred baked sections; each instanced mesh and rigid spawned model has its own.
/// Each view builds its own top level (`ViewTlasFeature`), with an instance a sector, mesh place and object. An
/// instance names an entry of the instance table, with its first record and its place, from which a hit finds its
/// geometry, surface and hemisphere (`TraceParameters`).
///
/// A structure is built once and kept until its geometry leaves or moves. It keeps its own copy of the triangles, so
/// growing an arena rebuilds nothing. Structures are built in the order their geometry arrived, within the caller's
/// triangle budget for the frame, and become instances only once built.
pub(crate) struct StaticTrace {
  instances: wgpu::Buffer,
  records: wgpu::Buffer,
  /// Zeroed buffer bound where a trace binding has no data.
  empty: wgpu::Buffer,
  /// One triangle no ray meets, the only instance of an otherwise empty top level, since some drivers fail to build one
  /// without instances (WARP divides by the count).
  placeholder: wgpu::Blas,
  /// Structures of each sector, by its index in the level.
  sectors: HashMap<u32, TraceSector>,
  /// Structure of each traced model in the scene.
  models: HashMap<ProxyHandle<RenderModel>, TraceBlas>,
  /// Structures created on a loader thread for sectors added since the last listing, by the sector's index.
  staged: HashMap<u32, TraceStructures>,
  /// Structures not built yet, in the order their geometry arrived. One made again may appear twice, and one whose
  /// geometry left is skipped when reached.
  unbuilt: VecDeque<TraceStructure>,
  /// Whether structures were built or changed since the last listing.
  is_listing_due: bool,
  /// Whether nothing traces the scene yet, so its instances are listed once, after all structures are built.
  is_listing_held: bool,
  /// Traced contents of the scene (`StaticScene::get_traced_contents`) at the last listing.
  listed_contents: Option<usize>,
  /// Top-level instances of the last listing, by index.
  listed_instances: Vec<TraceTlasInstance>,
  /// Instance table entry of each movable object's place, after all instances. The scene's instances leave them out; a
  /// view's top level places them each frame through these entries.
  movable_instances: HashMap<u32, u32>,
  /// Instances of tree geometry, which sways in the wind.
  swaying: Vec<StaticTraceSwaying>,
  /// Version of the instances, new for each listing and unique across traces.
  version: u64,
  /// Bottom-level structures built so far.
  structures_built: u64,
}

impl StaticTrace {
  /// Initial capacity of the record and instance table buffers, in entries.
  const RECORDS: u64 = 1024;

  /// Transform of an instance whose geometry is already in renderer space.
  pub(crate) const IDENTITY: [f32; 12] = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0];
  /// Instance masks of solid geometry (`SCENE_MASK_SOLID`) and of the swaying trees (`SCENE_MASK_FOLIAGE`), which a ray
  /// they do not shade leaves out.
  pub(crate) const SOLID_MASK: u8 = 0x01;
  pub(crate) const FOLIAGE_MASK: u8 = 0x08;

  /// Place of every sector's baked geometry: the origin, whose hemisphere comes from the vertices.
  const ORIGIN_PLACE: u32 = 0;

  pub(crate) fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
    xrf_profiler::scope!("new trace");

    let size: wgpu::BlasTriangleGeometrySizeDescriptor = Self::get_placeholder_size();
    let placeholder: wgpu::Blas = device.create_blas(
      &wgpu::CreateBlasDescriptor {
        label: Some("static trace placeholder"),
        flags: wgpu::AccelerationStructureFlags::PREFER_FAST_TRACE,
        update_mode: wgpu::AccelerationStructureUpdateMode::Build,
      },
      wgpu::BlasGeometrySizeDescriptors::Triangles {
        descriptors: vec![size.clone()],
      },
    );
    let corners: wgpu::Buffer = BufferInit::create(
      device,
      &wgpu::util::BufferInitDescriptor {
        label: Some("static trace placeholder"),
        contents: bytemuck::cast_slice(&[[0.0_f32, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]]),
        usage: wgpu::BufferUsages::BLAS_INPUT,
      },
    );
    let mut encoder: wgpu::CommandEncoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
      label: Some("static trace"),
    });

    encoder.build_acceleration_structures(
      std::iter::once(&wgpu::BlasBuildEntry {
        blas: &placeholder,
        update_mode: wgpu::AccelerationStructureUpdateMode::Build,
        geometry: wgpu::BlasGeometries::TriangleGeometries(vec![wgpu::BlasTriangleGeometry {
          size: &size,
          vertex_buffer: &corners,
          first_vertex: 0,
          vertex_stride: 12,
          index_buffer: None,
          first_index: None,
          transform_buffer: None,
          transform_buffer_offset: None,
        }]),
      }),
      std::iter::empty(),
    );
    queue.submit([encoder.finish()]);

    Self {
      instances: Self::create_table::<StaticTraceInstance>(device, "static trace instances", Self::RECORDS),
      records: Self::create_table::<StaticTraceRecord>(device, "static trace records", Self::RECORDS),
      empty: Self::create_table::<[u32; 16]>(device, "static trace empty", 1),
      placeholder,
      sectors: HashMap::new(),
      models: HashMap::new(),
      staged: HashMap::new(),
      unbuilt: VecDeque::new(),
      is_listing_due: false,
      is_listing_held: false,
      listed_contents: None,
      listed_instances: Vec::new(),
      movable_instances: HashMap::new(),
      swaying: Vec::new(),
      version: Self::next_version(),
      structures_built: 0,
    }
  }

  /// Returns the first record and place of each instance, by its custom index.
  pub(crate) fn get_instances(&self) -> &wgpu::Buffer {
    &self.instances
  }

  /// Returns the zeroed buffer bound where a trace binding has no data, such as a level without grass.
  pub(crate) fn get_empty(&self) -> &wgpu::Buffer {
    &self.empty
  }

  /// Returns the geometry records; an instance's are consecutive from the first its table entry names.
  pub(crate) fn get_records(&self) -> &wgpu::Buffer {
    &self.records
  }

  /// Returns the instances of tree geometry from the last listing, which sway in the wind.
  pub(crate) fn get_swaying(&self) -> &[StaticTraceSwaying] {
    &self.swaying
  }

  /// Returns the number of top-level instances in the last listing.
  pub(crate) fn get_instance_count(&self) -> usize {
    self.listed_instances.len()
  }

  /// Returns the version of the instances; a top level filled at another version is out of date.
  pub(crate) fn get_version(&self) -> u64 {
    self.version
  }

  /// Returns the number of bottom-level structures built so far.
  #[cfg(test)]
  pub(crate) fn get_structures_built(&self) -> u64 {
    self.structures_built
  }

  /// Returns the listed movable objects of `statics` as top-level instances at their current places. Objects added
  /// since wait for the next listing.
  pub(crate) fn list_movable_instances<'s>(
    &'s self,
    statics: &'s StaticScene,
  ) -> impl Iterator<Item = DrawableTraceInstance<'s>> + 's {
    statics.list_movable().filter_map(|(_, object)| {
      Some(DrawableTraceInstance {
        blas: &self.models.get(&object.model).filter(|model| model.is_built)?.blas,
        custom_index: *self.movable_instances.get(&object.place.get_offset())?,
        mask: Self::SOLID_MASK,
        transform: StaticTraceGroup::pack_transform(&object.transform),
      })
    })
  }

  /// Fills a view's top level with the listed instances, or with the placeholder when there are none.
  ///
  /// An instance in `swayed` uses the structure given there, which is swayed in the tree's own space, so its transform
  /// stays the same.
  pub(crate) fn fill_tlas(&self, tlas: &mut wgpu::Tlas, swayed: &HashMap<u32, wgpu::Blas>) {
    for index in 0..tlas.get().len() as u32 {
      self.fill_instance(tlas, index, swayed.get(&index));
    }

    if self.listed_instances.is_empty() {
      tlas[0] = Some(Self::create_placeholder_instance(&self.placeholder));
    }
  }

  /// Fills one instance of a top level that holds this listing, with its own structure or the one it is `swayed` by.
  pub(crate) fn fill_instance(&self, tlas: &mut wgpu::Tlas, index: u32, swayed: Option<&wgpu::Blas>) {
    tlas[index as usize] = self.listed_instances.get(index as usize).map(|instance| {
      let blas: &wgpu::Blas =
        swayed.unwrap_or_else(|| Self::find_blas(&self.sectors, &self.models, instance.structure));

      Self::create_instance(blas, instance, index)
    });
  }

  /// Takes the structures a loader thread created for a sector just added, so the next update does not create them.
  pub(crate) fn put_staged(&mut self, sector: u32, structures: TraceStructures) {
    self.staged.insert(sector, structures);
  }

  /// Holds the listing back until no structure waits, for a scene no view draws yet. A level's load then lists its
  /// instances once rather than after each frame's builds.
  pub(crate) fn hold_listing(&mut self, is_held: bool) {
    self.is_listing_held = is_held;
  }

  /// Estimates the structures of `statics` not built yet: the queued ones, some of whose geometry may have left, or at
  /// least one when the scene changed since the last listing.
  pub(crate) fn count_unbuilt(&self, statics: &StaticScene) -> u32 {
    let is_changed: bool = self.listed_contents != Some(statics.get_traced_contents());

    (self.unbuilt.len() as u32).max(u32::from(is_changed))
  }

  /// Updates the trace to the scene: creates structures for new or moved geometry, builds queued ones and lists the
  /// instances again if that changed them.
  ///
  /// `allow` takes the triangles waiting to be built and returns how many this frame may build; the first structure is
  /// built whatever its size. Returns the triangles built.
  pub(crate) fn update(
    &mut self,
    upload: FrameUpload<'_>,
    statics: &StaticScene,
    allow: impl FnOnce(u64) -> u64,
  ) -> u64 {
    let contents: usize = statics.get_traced_contents();
    let is_changed: bool = self.listed_contents != Some(contents);

    // Nothing changed and nothing waits, so the last listing still holds.
    if !is_changed && !self.is_listing_due && self.unbuilt.is_empty() {
      allow(0);

      return 0;
    }

    xrf_profiler::scope!("update trace");

    let inputs: TraceInputs<'_> = TraceInputs::of(statics);

    if is_changed {
      self.listed_contents = Some(contents);
      self.refresh(upload.device, &inputs);
    }

    let triangles: u64 = allow(self.count_unbuilt_triangles());
    let chosen: Vec<TracePendingBuild<'_>> = match triangles {
      0 => Vec::new(),
      _ => self.choose_structures(&inputs, triangles),
    };

    let built: u64 = chosen.iter().map(|build| build.triangles).sum();

    if !chosen.is_empty() {
      self.build(upload.encoder, &inputs, &chosen);
    }

    self.is_listing_due |= is_changed || !chosen.is_empty();

    if self.is_listing_due && (!self.is_listing_held || self.unbuilt.is_empty()) {
      self.is_listing_due = false;
      self.list_instances(upload.device, upload.encoder, &inputs);
    }

    built
  }

  /// Returns a version no trace has used before.
  fn next_version() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(0);

    NEXT.fetch_add(1, Ordering::Relaxed)
  }

  /// Returns the structure a listed instance uses, which must be present.
  fn find_blas<'b>(
    sectors: &'b HashMap<u32, TraceSector>,
    models: &'b HashMap<ProxyHandle<RenderModel>, TraceBlas>,
    structure: TraceStructure,
  ) -> &'b wgpu::Blas {
    &Self::find(sectors, models, structure)
      .expect("the instances name structures present")
      .blas
  }

  /// Returns a sector's or a model's structure, or `None` when its geometry left.
  fn find<'b>(
    sectors: &'b HashMap<u32, TraceSector>,
    models: &'b HashMap<ProxyHandle<RenderModel>, TraceBlas>,
    structure: TraceStructure,
  ) -> Option<&'b TraceBlas> {
    match structure {
      TraceStructure::Baked(sector) => sectors.get(&sector)?.structures.baked.as_ref(),
      TraceStructure::Group(sector, group) => sectors.get(&sector)?.structures.groups.get(group),
      TraceStructure::Model(model) => models.get(&model),
    }
  }

  /// Returns a sector's or a model's structure for changing, or `None` when its geometry left.
  fn find_mut<'b>(
    sectors: &'b mut HashMap<u32, TraceSector>,
    models: &'b mut HashMap<ProxyHandle<RenderModel>, TraceBlas>,
    structure: TraceStructure,
  ) -> Option<&'b mut TraceBlas> {
    match structure {
      TraceStructure::Baked(sector) => sectors.get_mut(&sector)?.structures.baked.as_mut(),
      TraceStructure::Group(sector, group) => sectors.get_mut(&sector)?.structures.groups.get_mut(group),
      TraceStructure::Model(model) => models.get_mut(&model),
    }
  }

  /// Returns the size of the placeholder's one unindexed triangle.
  fn get_placeholder_size() -> wgpu::BlasTriangleGeometrySizeDescriptor {
    wgpu::BlasTriangleGeometrySizeDescriptor {
      vertex_format: wgpu::VertexFormat::Float32x3,
      vertex_count: 3,
      index_format: None,
      index_count: None,
      flags: wgpu::AccelerationStructureGeometryFlags::OPAQUE,
    }
  }

  /// Creates the top-level instance of a built structure, with `index` as its custom index into the instance table.
  fn create_instance(blas: &wgpu::Blas, instance: &TraceTlasInstance, index: u32) -> wgpu::TlasInstance {
    wgpu::TlasInstance::new(
      blas,
      instance.transform,
      index,
      instance.mask,
      0,
      wgpu::AccelerationStructureInstanceFlags::empty(),
    )
  }

  /// Creates the placeholder's instance with a zero mask, so no ray meets it.
  fn create_placeholder_instance(placeholder: &wgpu::Blas) -> wgpu::TlasInstance {
    wgpu::TlasInstance::new(
      placeholder,
      Self::IDENTITY,
      0,
      0,
      0,
      wgpu::AccelerationStructureInstanceFlags::empty(),
    )
  }

  fn create_table<T>(device: &wgpu::Device, label: &'static str, count: u64) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
      label: Some(label),
      size: count.max(1) * size_of::<T>() as u64,
      usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
      mapped_at_creation: false,
    })
  }
}

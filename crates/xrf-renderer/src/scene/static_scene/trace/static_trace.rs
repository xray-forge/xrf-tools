use std::sync::atomic::{AtomicU64, Ordering};

use xrf_collections::{HashMap, VecDeque};
use xrf_renderer_contract::RenderModel;
use xrf_renderer_core::{BufferInit, ProxyHandle};

use crate::feature::scene::drawable::drawable_trace_instance::DrawableTraceInstance;
use crate::frame::frame_upload::FrameUpload;
use crate::scene::static_scene::static_scene::StaticScene;
use crate::scene::static_scene::trace::static_trace::trace_blas::TraceBlas;
use crate::scene::static_scene::trace::static_trace::trace_inputs::TraceInputs;
use crate::scene::static_scene::trace::static_trace::trace_pending_build::TracePendingBuild;
use crate::scene::static_scene::trace::static_trace::trace_sector::TraceSector;
use crate::scene::static_scene::trace::static_trace::trace_structure::TraceStructure;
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
mod trace_tlas_instance;

/// The level's static geometry as rays are traced against it by hardware ray query: bottom-level acceleration
/// structures read in place from the scene's vertex and index arenas, a sector's deferred baked sections in one, each
/// of its instanced meshes and each rigid spawned model in one of its own; and the instances of a top level over them,
/// which each view builds its own of (`ViewTlasFeature`): one for each sector's baked geometry, for each place an
/// instanced mesh stands at and for each object a model stands as. Each instance names an entry of the instance table,
/// its first record and its place, so a hit finds its geometry, its triangle's corners, its surface and its hemisphere
/// (`TraceParameters`).
///
/// A bottom-level structure is built once, when its geometry comes in, and kept until its geometry leaves or changes: a
/// built structure holds its own copy of the triangles and no longer reads the arena it was built from, so an arena
/// growing, which keeps every range where it was, builds nothing again. Structures are built in the order their geometry
/// came in, as many a frame as a budget of triangles the caller gives allows, so a level streaming in spreads its builds
/// over frames rather than holding one on the GPU. The instances are listed again over the built ones whenever what rays
/// meet of the scene changes or more were built, a structure not built yet standing in them only once it is.
pub(crate) struct StaticTrace {
  instances: wgpu::Buffer,
  records: wgpu::Buffer,
  /// What a trace binding with nothing to hold is given: a few records of nothing.
  empty: wgpu::Buffer,
  /// One triangle no ray meets, a top level's instance while the scene holds nothing else: a top level of no instances
  /// is a build some drivers fail (WARP divides by its instance count).
  placeholder: wgpu::Blas,
  /// Each sector's structures, by its index in the level.
  sectors: HashMap<u32, TraceSector>,
  /// Each traced model's structure, from when the model comes into the scene until it leaves.
  models: HashMap<ProxyHandle<RenderModel>, TraceBlas>,
  /// The structures made and not built yet, in the order their geometry came in. One made again, as a sector moved in
  /// its arena, may stand twice; one whose geometry left stays until it is reached, and is passed over then.
  unbuilt: VecDeque<TraceStructure>,
  /// The scene's traced contents (`StaticScene::get_traced_contents`) as last listed.
  listed_contents: Option<usize>,
  /// Every top-level instance as last listed, by its index.
  listed_instances: Vec<TraceTlasInstance>,
  /// Instance table entry of each movable object's place as last listed, after all instances. The instances skip them; a
  /// view's top level places them each frame by that entry.
  movable_instances: HashMap<u32, u32>,
  /// The instances of trees' geometry, which the wind sways.
  swaying: Vec<StaticTraceSwaying>,
  /// Its instances' version, a new one each time they are listed, no other trace's.
  version: u64,
  /// Bottom-level structures built since it was made.
  structures_built: u64,
}

impl StaticTrace {
  /// Records and instance table entries their buffers hold at first.
  const RECORDS: u64 = 1024;

  /// An instance's transform where the geometry stands in renderer space already.
  pub(crate) const IDENTITY: [f32; 12] = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0];
  /// The mask of the scene's instances but the trees' leaves (`SCENE_MASK_SOLID`), and the leaves' own
  /// (`SCENE_MASK_FOLIAGE`), which a ray they do not shade leaves out.
  pub(crate) const SOLID_MASK: u8 = 0x01;
  pub(crate) const FOLIAGE_MASK: u8 = 0x08;

  /// The place every sector's baked geometry stands at: the scene's origin, whose hemisphere is the vertices' own.
  const ORIGIN_PLACE: u32 = 0;

  pub(crate) fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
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
      unbuilt: VecDeque::new(),
      listed_contents: None,
      listed_instances: Vec::new(),
      movable_instances: HashMap::new(),
      swaying: Vec::new(),
      version: Self::next_version(),
      structures_built: 0,
    }
  }

  /// Each instance's first record and place, by its custom index.
  pub(crate) fn get_instances(&self) -> &wgpu::Buffer {
    &self.instances
  }

  /// What a trace binding with nothing to hold is given, such as the grass of a level without any.
  pub(crate) fn get_empty(&self) -> &wgpu::Buffer {
    &self.empty
  }

  /// Each geometry's record, an instance's in a run its table entry names the first of.
  pub(crate) fn get_records(&self) -> &wgpu::Buffer {
    &self.records
  }

  /// The instances of trees' geometry, which the wind sways, as last listed.
  pub(crate) fn get_swaying(&self) -> &[StaticTraceSwaying] {
    &self.swaying
  }

  /// Top-level instances as last listed.
  pub(crate) fn get_instance_count(&self) -> usize {
    self.listed_instances.len()
  }

  /// Its instances' version: a top level filled at another version, or over another trace, is out of date.
  pub(crate) fn get_version(&self) -> u64 {
    self.version
  }

  /// Bottom-level structures built since it was made.
  #[cfg(test)]
  pub(crate) fn get_structures_built(&self) -> u64 {
    self.structures_built
  }

  /// Lists the movable objects of `statics` last listed as view top-level instances at their current position, on their
  /// shared model structure. Objects added since wait for the next listing.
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

  /// Fills a view's top level with every instance as last listed, those `swayed` names standing as the structure given
  /// beside each, swayed in its tree's own space, so a hit on it is turned to the renderer's as a still one is; with the
  /// placeholder where there is none.
  pub(crate) fn fill_tlas(&self, tlas: &mut wgpu::Tlas, swayed: &HashMap<u32, &wgpu::Blas>) {
    for index in 0..tlas.get().len() {
      tlas[index] = self.listed_instances.get(index).map(|instance| {
        let blas: &wgpu::Blas = swayed
          .get(&(index as u32))
          .copied()
          .unwrap_or_else(|| Self::find_blas(&self.sectors, &self.models, instance.structure));

        Self::create_instance(blas, instance, index as u32)
      });
    }

    if self.listed_instances.is_empty() {
      tlas[0] = Some(Self::create_placeholder_instance(&self.placeholder));
    }
  }

  /// About how many structures of `statics` are not built yet: those queued, some of whose geometry may have left, or
  /// at least one where the scene changed since they were last made.
  pub(crate) fn count_unbuilt(&self, statics: &StaticScene) -> u32 {
    let is_changed: bool = self.listed_contents != Some(statics.get_traced_contents());

    (self.unbuilt.len() as u32).max(u32::from(is_changed))
  }

  /// Brings it up to the scene into `encoder`: makes the structures of each sector come in or moved and each model
  /// come in, asks `allow` how many of the triangles queued unbuilt this frame builds, none where nothing waits, builds
  /// queued ones up to that many, the first whatever it holds, and lists the instances of every built one where that
  /// changed them. Answers the triangles it built.
  pub(crate) fn update(
    &mut self,
    upload: FrameUpload<'_>,
    statics: &StaticScene,
    allow: impl FnOnce(u64) -> u64,
  ) -> u64 {
    let contents: usize = statics.get_traced_contents();
    let is_changed: bool = self.listed_contents != Some(contents);

    // Nothing changed and nothing waits: what was built stands, and nothing need be listed to tell.
    if !is_changed && self.unbuilt.is_empty() {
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

    if is_changed || !chosen.is_empty() {
      self.list_instances(upload.device, upload.queue, &inputs);
    }

    built
  }

  /// A version no trace's instances held before.
  fn next_version() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(0);

    NEXT.fetch_add(1, Ordering::Relaxed)
  }

  /// A built bottom-level structure, of the sectors' or the models', which an instance names.
  fn find_blas<'b>(
    sectors: &'b HashMap<u32, TraceSector>,
    models: &'b HashMap<ProxyHandle<RenderModel>, TraceBlas>,
    structure: TraceStructure,
  ) -> &'b wgpu::Blas {
    &Self::find(sectors, models, structure)
      .expect("the instances name structures present")
      .blas
  }

  /// A structure of the sectors' or the models', none where its geometry left.
  fn find<'b>(
    sectors: &'b HashMap<u32, TraceSector>,
    models: &'b HashMap<ProxyHandle<RenderModel>, TraceBlas>,
    structure: TraceStructure,
  ) -> Option<&'b TraceBlas> {
    match structure {
      TraceStructure::Baked(sector) => sectors.get(&sector)?.baked.as_ref(),
      TraceStructure::Group(sector, group) => sectors.get(&sector)?.groups.get(group),
      TraceStructure::Model(model) => models.get(&model),
    }
  }

  /// A structure of the sectors' or the models' to mark, none where its geometry left.
  fn find_mut<'b>(
    sectors: &'b mut HashMap<u32, TraceSector>,
    models: &'b mut HashMap<ProxyHandle<RenderModel>, TraceBlas>,
    structure: TraceStructure,
  ) -> Option<&'b mut TraceBlas> {
    match structure {
      TraceStructure::Baked(sector) => sectors.get_mut(&sector)?.baked.as_mut(),
      TraceStructure::Group(sector, group) => sectors.get_mut(&sector)?.groups.get_mut(group),
      TraceStructure::Model(model) => models.get_mut(&model),
    }
  }

  /// The placeholder's one triangle, unindexed.
  fn get_placeholder_size() -> wgpu::BlasTriangleGeometrySizeDescriptor {
    wgpu::BlasTriangleGeometrySizeDescriptor {
      vertex_format: wgpu::VertexFormat::Float32x3,
      vertex_count: 3,
      index_format: None,
      index_count: None,
      flags: wgpu::AccelerationStructureGeometryFlags::OPAQUE,
    }
  }

  /// A built structure as the instance at `index`, which names its entry of the instance table.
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

  /// The placeholder as an instance of mask zero, which no ray's mask shares a bit with, so nothing ever meets it.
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

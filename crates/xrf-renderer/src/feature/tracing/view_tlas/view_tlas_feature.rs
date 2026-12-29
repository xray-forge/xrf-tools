use xrf_collections::HashMap;
use xrf_math::glam::Vec3;
use xrf_renderer_contract::StaticLayout;
use xrf_renderer_core::{
  AccelerationStructureBinding, FrameEncoder, GraphBuffer, GraphBufferAccess, GraphDeclaration, StorageArray,
  StorageArrayMut,
};

use crate::feature::lighting::lights::lights_feature::LightsFeature;
use crate::feature::lighting::shadows::atlas::light_shadow_atlas::LightShadowAtlas;
use crate::feature::scene::drawable::drawable_kind_traced::DrawableKindTraced;
use crate::feature::scene::grass::trace::traced_grass::TracedGrass;
use crate::feature::scene::statics::static_scene_handles::StaticSceneHandles;
use crate::feature::tracing::view_tlas::sway::trace_sway_parameters::TraceSwayParameters;
use crate::feature::tracing::view_tlas::sway::trace_sway_slot::TraceSwaySlot;
use crate::feature::tracing::view_tlas::trace_parameters::TraceParameters;
use crate::feature::tracing::view_tlas::traced_scene::TracedScene;
use crate::feature::tracing::view_tlas::view_tlas_contents::ViewTlasContents;
use crate::feature::view::level_passes::LevelPasses;
use crate::feature::view::record::view_record::ViewRecord;
use crate::feature::view::view_feature::ViewFeature;
use crate::feature::view::view_prepare::ViewPrepare;
use crate::scene::level::level_scene::LevelScene;
use crate::scene::static_scene::trace::static_trace::StaticTrace;
use crate::scene::static_scene::trace::static_trace_geometry::StaticTraceGeometry;
use crate::scene::static_scene::trace::static_trace_group::StaticTraceGroup;
use crate::scene::static_scene::trace::static_trace_swaying::StaticTraceSwaying;

/// Top-level acceleration structure of a view, which all its rays are traced through.
///
/// It holds the scene's instances, the nearest tree instances within `REACH` metres swayed by the wind with structures
/// of their own (at most `MOST`, with `MOST_VERTICES` vertices), and the drawable kinds' instances
/// (`DrawableTraceInstance`). It is rebuilt each frame that has swaying trees or drawable kinds, and otherwise only
/// when the scene's trace changes.
#[derive(Default)]
pub(crate) struct ViewTlasFeature {
  trace: Option<ViewTlas>,
}

/// Top level of a view and the key it is bound by, its swaying instances, and the buffers of the sway pass: the
/// instances' slots and the vertices it writes. Both buffers stay as large as they were, so only a frame's own part is
/// bound.
struct ViewTlas {
  tlas: wgpu::Tlas,
  key: u64,
  /// Version of the scene's trace its instances were filled at.
  version: u64,
  /// Number of its instances, the scene's and the drawable kinds'.
  instances: usize,
  /// Whether it holds the scene's instances alone, without swaying trees or drawable kinds.
  is_still: bool,
  /// Whether a submitted frame built its contents. Until then each frame's graph builds them.
  is_built: bool,
  swayed: Vec<SwayedInstance>,
  slots: wgpu::Buffer,
  slot_count: u32,
  vertices: wgpu::Buffer,
  vertex_count: u32,
}

/// Swaying instance: its index in the top level, its geometry and its own structure.
struct SwayedInstance {
  index: u32,
  geometry: StaticTraceGeometry,
  blas: wgpu::Blas,
}

impl SwayedInstance {
  /// Returns the structure of each instance of `swayed` by its index in the top level.
  fn map_structures(swayed: &[Self]) -> HashMap<u32, wgpu::Blas> {
    swayed.iter().map(|it| (it.index, it.blas.clone())).collect()
  }
}

impl ViewTlasFeature {
  /// Distance from the camera within which a tree sways, in metres. Past it the sway moves a shadow by less than its
  /// penumbra.
  const REACH: f32 = 60.0;
  /// Most instances that sway, and most vertices they have together.
  const MOST: usize = 64;
  const MOST_VERTICES: u32 = 1 << 20;

  /// Prepares the view's top level over `contents`, `None` when the scene has no trace. Drops it when the view traces
  /// nothing.
  pub(crate) fn prepare(
    &mut self,
    &ViewPrepare {
      device,
      passes,
      options,
      ..
    }: &ViewPrepare<'_>,
    encoder: &mut FrameEncoder,
    contents: Option<&ViewTlasContents<'_>>,
  ) {
    let is_traced: bool = options.is_scene_traced() && passes.tracing.scene_trace.is_traced();

    match contents.filter(|_| is_traced) {
      Some(contents) => self.fill(device, encoder, contents),
      None => self.trace = None,
    }
  }

  /// Fills the top level for this frame's graph to build: the scene's instances, with the nearest swaying trees
  /// (`choose`) given their own structures, then the drawable kinds'. With neither, a top level already built over the
  /// same trace is kept.
  pub(crate) fn fill(
    &mut self,
    device: &wgpu::Device,
    encoder: &mut FrameEncoder,
    &ViewTlasContents {
      trace,
      camera,
      sway_amplitude,
      kinds,
    }: &ViewTlasContents<'_>,
  ) {
    let chosen: Vec<StaticTraceSwaying> = Self::choose(trace.get_swaying(), camera, sway_amplitude);
    let version: u64 = trace.get_version();
    let is_still: bool = chosen.is_empty() && kinds.is_empty();

    if is_still
      && self
        .trace
        .as_ref()
        .is_some_and(|held| held.is_built && held.is_still && held.version == version)
    {
      return;
    }

    let previous: Option<ViewTlas> = self.trace.take();
    let last_swayed: HashMap<u32, wgpu::Blas> = previous
      .as_ref()
      .map(|trace| SwayedInstance::map_structures(&trace.swayed))
      .unwrap_or_default();
    // A structure fits only the size it was created for, and a sector streamed into another's place may start its trees
    // at the same index. The whole geometry is therefore the key.
    let mut kept: HashMap<(u32, StaticTraceGeometry), wgpu::Blas> = previous
      .iter()
      .flat_map(|trace| &trace.swayed)
      .map(|swayed| ((swayed.index, swayed.geometry), swayed.blas.clone()))
      .collect();
    let swayed: Vec<SwayedInstance> = chosen
      .iter()
      .map(|swaying| SwayedInstance {
        index: swaying.index,
        geometry: swaying.geometry,
        blas: kept
          .remove(&(swaying.index, swaying.geometry))
          .unwrap_or_else(|| Self::create_blas(device, &swaying.geometry)),
      })
      .collect();
    let mut first_out: u32 = 0;
    let slots: Vec<TraceSwaySlot> = chosen
      .iter()
      .map(|swaying| {
        let slot: TraceSwaySlot = TraceSwaySlot {
          to_local: StaticTraceGroup::unpack_transform(&swaying.transform).inverse(),
          vertex_start: swaying.geometry.vertex_start,
          vertex_count: swaying.geometry.vertex_count,
          place: swaying.place,
          surface: swaying.geometry.surface,
          first_out,
          _pad: [0; 3],
        };

        first_out += swaying.geometry.vertex_count;

        slot
      })
      .collect();
    // Scene instances first, then the drawable kinds'.
    let scene_instances: usize = trace.get_instance_count();
    let instances: usize = scene_instances + kinds.len();
    // Number of instances the kept top level holds already, filled from this very listing. An empty listing is filled
    // anew for its placeholder.
    let listed: Option<usize> = previous
      .as_ref()
      .filter(|trace| trace.tlas.get().len() >= instances && trace.version == version && scene_instances > 0)
      .map(|trace| trace.instances);
    let (mut tlas, key, slot_buffer, vertices) = match previous {
      Some(trace) if trace.tlas.get().len() >= instances => (trace.tlas, trace.key, trace.slots, trace.vertices),
      Some(trace) => (
        Self::create_tlas(device, instances),
        AccelerationStructureBinding::next_key(),
        trace.slots,
        trace.vertices,
      ),
      None => (
        Self::create_tlas(device, instances),
        AccelerationStructureBinding::next_key(),
        Self::create_buffer(device, "trace sway slots", 0, wgpu::BufferUsages::COPY_DST),
        Self::create_buffer(device, "trace swayed vertices", 0, wgpu::BufferUsages::BLAS_INPUT),
      ),
    };
    let slots_size: u64 = size_of_val(slots.as_slice()) as u64;
    let vertices_size: u64 = u64::from(first_out) * 12;
    let slot_buffer: wgpu::Buffer = if slot_buffer.size() < slots_size {
      Self::create_buffer(device, "trace sway slots", slots_size, wgpu::BufferUsages::COPY_DST)
    } else {
      slot_buffer
    };
    let vertices: wgpu::Buffer = if vertices.size() < vertices_size {
      Self::create_buffer(
        device,
        "trace swayed vertices",
        vertices_size,
        wgpu::BufferUsages::BLAS_INPUT,
      )
    } else {
      vertices
    };

    encoder.write_buffer(&slot_buffer, 0, bytemuck::cast_slice(&slots));

    let replaced: HashMap<u32, wgpu::Blas> = SwayedInstance::map_structures(&swayed);

    match listed {
      // Thousands of instances stay as they are, and only the trees that began or stopped swaying change.
      Some(listed) => {
        for &index in last_swayed.keys().filter(|&index| !replaced.contains_key(index)) {
          trace.fill_instance(&mut tlas, index, None);
        }

        for (&index, blas) in &replaced {
          if last_swayed.get(&index) != Some(blas) {
            trace.fill_instance(&mut tlas, index, Some(blas));
          }
        }

        for index in instances..listed {
          tlas[index] = None;
        }
      }
      None => trace.fill_tlas(&mut tlas, &replaced),
    }

    for (index, kind) in kinds.iter().enumerate() {
      tlas[scene_instances + index] = Some(wgpu::TlasInstance::new(
        kind.blas,
        kind.transform,
        kind.custom_index,
        kind.mask,
        0,
        wgpu::AccelerationStructureInstanceFlags::empty(),
      ));
    }

    self.trace = Some(ViewTlas {
      tlas,
      key,
      version,
      instances,
      is_still,
      is_built: false,
      swayed,
      slots: slot_buffer,
      slot_count: slots.len() as u32,
      vertices,
      vertex_count: first_out,
    });
  }

  /// Returns whether this frame's graph builds the top level.
  #[cfg(test)]
  pub(crate) fn is_build_due(&self) -> bool {
    self.trace.as_ref().is_some_and(|trace| !trace.is_built)
  }

  /// Returns the top level as last filled.
  #[cfg(test)]
  pub(crate) fn get_tlas(&self) -> Option<&wgpu::Tlas> {
    self.trace.as_ref().map(|trace| &trace.tlas)
  }

  /// Returns the structure of each swaying instance by its index in the top level.
  #[cfg(test)]
  pub(crate) fn map_swayed(&self) -> HashMap<u32, wgpu::Blas> {
    self
      .trace
      .as_ref()
      .map(|trace| SwayedInstance::map_structures(&trace.swayed))
      .unwrap_or_default()
  }

  /// Declares the sway of the chosen trees and the builds of their structures and the view's top level, unless it is
  /// already built. Returns the structure the view's rays trace through, `None` when the view traces nothing.
  fn add_passes<'a>(
    &'a self,
    GraphDeclaration { graph, bindings, .. }: GraphDeclaration<'_, 'a>,
    passes: LevelPasses<'a>,
    statics: &StaticSceneHandles,
  ) -> Option<AccelerationStructureBinding<'a>> {
    let trace: &'a ViewTlas = self.trace.as_ref()?;
    let structure: AccelerationStructureBinding<'a> = AccelerationStructureBinding::new(&trace.tlas, trace.key);

    if trace.is_built {
      return Some(structure);
    }

    let vertices: GraphBuffer = bindings.import_buffer(graph, "trace swayed vertices", &trace.vertices);
    let slots: GraphBuffer = bindings.import_buffer(graph, "trace sway slots", &trace.slots);
    let indices: GraphBuffer = statics.indices;
    let parameters: TraceSwayParameters = TraceSwayParameters {
      words: StorageArray::new(statics.words[StaticLayout::Tree.get_index()]),
      places: StorageArray::new(statics.places),
      surfaces: StorageArray::new(statics.surfaces),
      wind: statics.wind,
      // Only the frame's own slots, since the sway pass searches all it binds for a vertex's slot.
      sway_slots: StorageArray::new_range(
        slots,
        0,
        u64::from(trace.slot_count) * size_of::<TraceSwaySlot>() as u64,
      ),
      swayed_vertices: StorageArrayMut::new_range(vertices, 0, u64::from(trace.vertex_count) * 12),
    };
    let count: u32 = trace.vertex_count;

    if count > 0 {
      graph
        .add_compute_pass("trace sway")
        .parameters(&parameters)
        .record(move |context| passes.tracing.trace_sway.record(context, &parameters, count));
    }
    graph
      .add_encoder_pass("trace sway build")
      .buffer(vertices, GraphBufferAccess::StorageRead)
      .buffer(indices, GraphBufferAccess::StorageRead)
      .keep()
      .record(move |context| {
        let (vertices, indices) = (context.get_buffer(vertices), context.get_buffer(indices));
        let mut first_vertex: u32 = 0;
        let sizes: Vec<wgpu::BlasTriangleGeometrySizeDescriptor> =
          trace.swayed.iter().map(|it| it.geometry.get_size()).collect();
        let entries: Vec<wgpu::BlasBuildEntry<'_>> = trace
          .swayed
          .iter()
          .zip(&sizes)
          .map(|(swayed, size)| {
            let geometry: wgpu::BlasTriangleGeometry<'_> = wgpu::BlasTriangleGeometry {
              size,
              vertex_buffer: vertices,
              first_vertex,
              vertex_stride: 12,
              index_buffer: Some(indices),
              first_index: Some(swayed.geometry.first_index),
              transform_buffer: None,
              transform_buffer_offset: None,
            };

            first_vertex += swayed.geometry.vertex_count;

            wgpu::BlasBuildEntry {
              blas: &swayed.blas,
              update_mode: wgpu::AccelerationStructureUpdateMode::PreferUpdate,
              geometry: wgpu::BlasGeometries::TriangleGeometries(vec![geometry]),
            }
          })
          .collect();

        context
          .get_encoder()
          .build_acceleration_structures(entries.iter(), std::iter::once(&trace.tlas));
      });

    Some(structure)
  }

  /// Returns the nearest swaying instances within reach and the limits, none when `sway_amplitude` is zero.
  pub(crate) fn choose(swaying: &[StaticTraceSwaying], camera: Vec3, sway_amplitude: f32) -> Vec<StaticTraceSwaying> {
    if sway_amplitude <= 0.0 {
      return Vec::new();
    }

    let mut near: Vec<(f32, StaticTraceSwaying)> = swaying
      .iter()
      .map(|it| (it.position.distance_squared(camera), *it))
      .filter(|(distance, _)| *distance <= Self::REACH * Self::REACH)
      .collect();

    near.sort_by(|a, b| a.0.total_cmp(&b.0));

    let mut vertices: u32 = 0;

    near
      .into_iter()
      .map(|(_, it)| it)
      .take_while(|it| {
        vertices += it.geometry.vertex_count;

        vertices <= Self::MOST_VERTICES
      })
      .take(Self::MOST)
      .collect()
  }

  fn create_blas(device: &wgpu::Device, geometry: &StaticTraceGeometry) -> wgpu::Blas {
    device.create_blas(
      &wgpu::CreateBlasDescriptor {
        label: Some("trace swayed tree"),
        flags: wgpu::AccelerationStructureFlags::PREFER_FAST_BUILD | wgpu::AccelerationStructureFlags::ALLOW_UPDATE,
        update_mode: wgpu::AccelerationStructureUpdateMode::PreferUpdate,
      },
      wgpu::BlasGeometrySizeDescriptors::Triangles {
        descriptors: vec![geometry.get_size()],
      },
    )
  }

  /// Creates a top level with room for `instances`, set for fast builds because trees and kinds come and go as the
  /// camera moves.
  fn create_tlas(device: &wgpu::Device, instances: usize) -> wgpu::Tlas {
    device.create_tlas(&wgpu::CreateTlasDescriptor {
      label: Some("view trace"),
      max_instances: (instances.max(1) as u32).next_power_of_two(),
      flags: wgpu::AccelerationStructureFlags::PREFER_FAST_BUILD,
      update_mode: wgpu::AccelerationStructureUpdateMode::Build,
    })
  }

  fn create_buffer(device: &wgpu::Device, label: &'static str, size: u64, usage: wgpu::BufferUsages) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
      label: Some(label),
      size: size.max(16).next_power_of_two(),
      usage: wgpu::BufferUsages::STORAGE | usage,
      mapped_at_creation: false,
    })
  }

  /// Returns the scene's trace when the scene has one and the device traces rays.
  pub(crate) fn get_scene_trace<'a>(scene: &'a LevelScene, passes: LevelPasses<'_>) -> Option<&'a StaticTrace> {
    scene.trace.as_ref().filter(|_| passes.tracing.scene_trace.is_traced())
  }

  /// Returns the parameters every consumer binds to trace the level's geometry this frame, with its lights' shadow
  /// atlas and the parts of the drawable `kinds`. Returns `None` when the view traces no rays, or without the grass's
  /// part, whose bindings the trace's shaders name.
  pub(crate) fn add_scene_trace<'a>(
    &'a self,
    scene: &'a LevelScene,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    record: ViewRecord<'a>,
    lights: &'a LightsFeature,
    atlas: LightShadowAtlas<'a>,
    kinds: &[DrawableKindTraced],
  ) -> Option<TracedScene<'a>> {
    let grass: Option<TracedGrass> = kinds.iter().find_map(DrawableKindTraced::get_grass);
    let ViewRecord {
      passes,
      textures: texture_group,
      statics,
      lit,
      ..
    } = record;

    let structure: AccelerationStructureBinding<'a> =
      self.add_passes(GraphDeclaration::new(graph, bindings, runtime), passes, &statics)?;

    Self::get_scene_trace(scene, passes)
      .zip(grass)
      .map(|(trace, grass)| TracedScene {
        trace: TraceParameters {
          trace_scene: structure,
          trace_instances: StorageArray::new(bindings.import_buffer(
            &mut *graph,
            "static trace instances",
            trace.get_instances(),
          )),
          trace_records: StorageArray::new(bindings.import_buffer(
            &mut *graph,
            "static trace records",
            trace.get_records(),
          )),
          trace_places: StorageArray::new(statics.places),
          trace_baked_words: StorageArray::new(statics.words[StaticLayout::Baked.get_index()]),
          trace_tree_words: StorageArray::new(statics.words[StaticLayout::Tree.get_index()]),
          trace_model_words: StorageArray::new(statics.words[StaticLayout::Model.get_index()]),
          trace_indices: StorageArray::new(statics.indices),
          trace_surfaces: StorageArray::new(statics.surfaces),
          trace_lights: StorageArray::new(bindings.import_buffer(&mut *graph, "light records", &lights.record_buffer)),
          trace_light_view: runtime.push_uniform(&lights.uniform),
          trace_shadow_atlas: bindings.import_view(&mut *graph, "light shadow atlas", atlas.view),
          trace_shadow_translucents: bindings.import_view(
            &mut *graph,
            "light shadow translucent atlas",
            atlas.translucents,
          ),
          trace_shadow_sampler: atlas.sampler,
          trace_sun_maps: lit.sun_maps,
          trace_sun_shadows: lit.shadows,
          trace_sun_compare: lit.shadow_compare,
          trace_grass_grid: StorageArray::new(grass.grid),
          trace_grass_slots: StorageArray::new(grass.slots),
          trace_grass_models: StorageArray::new(grass.models),
          trace_grass_colours: StorageArray::new(grass.colours),
          trace_grass: grass.uniform,
          trace_grass_cards: StorageArray::new(grass.cards),
          trace_densities: StorageArray::new(statics.trace_densities),
        },
        textures: texture_group,
      })
  }
}

impl ViewFeature for ViewTlasFeature {
  /// Marks the top level as built, once the frame that built it is submitted.
  fn end_frame(&mut self) {
    if let Some(trace) = &mut self.trace {
      trace.is_built = true;
    }
  }
}

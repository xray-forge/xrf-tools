use xrf_collections::HashMap;
use xrf_math::glam::Vec3;
use xrf_renderer_contract::StaticLayout;
use xrf_renderer_core::{
  AccelerationStructureBinding, GraphBuffer, GraphBufferAccess, GraphDeclaration, StorageArray, StorageArrayMut,
};

use crate::feature::lighting::lights::lights_feature::LightsFeature;
use crate::feature::scene::drawable::drawable_kind_traced::DrawableKindTraced;
use crate::feature::scene::grass::trace::traced_grass::TracedGrass;
use crate::feature::tracing::view_tlas::sway::trace_sway_parameters::TraceSwayParameters;
use crate::feature::tracing::view_tlas::sway::trace_sway_slot::TraceSwaySlot;
use crate::feature::tracing::view_tlas::trace_parameters::TraceParameters;
use crate::feature::tracing::view_tlas::traced_scene::TracedScene;
use crate::feature::tracing::view_tlas::view_tlas_contents::ViewTlasContents;
use crate::feature::view::record::view_record::ViewRecord;
use crate::feature::view::view_feature::ViewFeature;
use crate::feature::view::view_prepare::ViewPrepare;
use crate::frame::frame_encoder::FrameEncoder;
use crate::frame::static_scene_handles::StaticSceneHandles;
use crate::pass::level_passes::LevelPasses;
use crate::scene::level::level_scene::LevelScene;
use crate::scene::static_scene::trace::static_trace::StaticTrace;
use crate::scene::static_scene::trace::static_trace_geometry::StaticTraceGeometry;
use crate::scene::static_scene::trace::static_trace_group::StaticTraceGroup;
use crate::scene::static_scene::trace::static_trace_swaying::StaticTraceSwaying;

/// A view's top level over the scene's trace, which every ray of the view is traced through: the scene's instances, the
/// nearest tree instances within `REACH` metres (at most `MOST` instances and `MOST_VERTICES` vertices) swayed by the
/// view's wind with structures of their own, and the drawable kinds' instances, such as grass cards and movable objects
/// (`DrawableTraceInstance`). Built again each frame either of the last stands in it; one of the scene's instances alone
/// is kept until the scene's trace changes.
#[derive(Default)]
pub(crate) struct ViewTlasFeature {
  trace: Option<ViewTlas>,
}

/// What a view keeps for its own top level: the top level and the key it is bound by, each swaying instance with its
/// structure, their slots for the sway pass and how many, and the vertices it writes; both buffers are kept as they
/// shrink, so a frame's own part of them is bound alone.
struct ViewTlas {
  tlas: wgpu::Tlas,
  key: u64,
  /// The version of the scene's trace whose instances it holds and nothing else; none where a tree sways or a kind
  /// stands in it.
  still_version: Option<u64>,
  /// Whether a submitted frame built what it holds: until one did, the frame's graph builds it.
  is_built: bool,
  swayed: Vec<SwayedInstance>,
  slots: wgpu::Buffer,
  slot_count: u32,
  vertices: wgpu::Buffer,
  vertex_count: u32,
}

/// One instance the view sways: its index in the top level, its geometry and its own structure.
struct SwayedInstance {
  index: u32,
  geometry: StaticTraceGeometry,
  blas: wgpu::Blas,
}

impl ViewTlasFeature {
  /// Metres from the camera within which a tree's instance sways: past it a sway moves a shadow by less than its
  /// penumbra.
  const REACH: f32 = 60.0;
  /// Instances that sway at most, and their vertices.
  const MOST: usize = 64;
  const MOST_VERTICES: u32 = 1 << 20;

  /// Prepares the view's top level over `contents`, none where the scene has no trace, and lets it go where the view
  /// traces nothing.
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

  /// Fills the top level for this frame's graph to build: the scene's instances, the nearest swaying trees (`choose`)
  /// among them with their own structures, then the drawable kinds'. Without wind the trees share the scene's
  /// structures; without kinds as well, one built over the same scene's trace already is left as it stands.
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
    let still_version: Option<u64> = (chosen.is_empty() && kinds.is_empty()).then(|| trace.get_version());

    if still_version.is_some()
      && self
        .trace
        .as_ref()
        .is_some_and(|held| held.is_built && held.still_version == still_version)
    {
      return;
    }

    let previous: Option<ViewTlas> = self.trace.take();
    // A structure holds only the size it was made for, and a sector streamed into another's place may start its trees
    // where the other's started: one is kept for the whole geometry it was made over.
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
    // The scene's instances, then the kinds'.
    let scene_instances: usize = trace.get_instance_count();
    let instances: usize = scene_instances + kinds.len();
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

    let replaced: HashMap<u32, &wgpu::Blas> = swayed.iter().map(|it| (it.index, &it.blas)).collect();

    trace.fill_tlas(&mut tlas, &replaced);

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
      still_version,
      is_built: false,
      swayed,
      slots: slot_buffer,
      slot_count: slots.len() as u32,
      vertices,
      vertex_count: first_out,
    });
  }

  /// Whether this frame's graph builds the top level.
  #[cfg(test)]
  pub(crate) fn is_build_due(&self) -> bool {
    self.trace.as_ref().is_some_and(|trace| !trace.is_built)
  }

  /// Sways the chosen trees' vertices and builds their structures and the view's top level over them, the grass's cards
  /// built before it, unless it stands built already, answering what the view's rays are traced through; none where the
  /// view traces none.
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
      // The frame's slots alone: the sway finds a vertex's slot by searching all it binds.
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

  /// The nearest swaying instances within reach, as many as the limits let in; none while `sway_amplitude` is nought.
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

  /// A top level of room for `instances`, made for quick builds: trees and kinds come and go as the eye moves, and one
  /// made anew for the frames without them would hold those up.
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

  /// The scene's trace where the view traces rays against it this frame: the scene holds one and the device traces.
  pub(crate) fn get_scene_trace<'a>(scene: &'a LevelScene, passes: LevelPasses<'_>) -> Option<&'a StaticTrace> {
    scene.trace.as_ref().filter(|_| passes.tracing.scene_trace.is_traced())
  }

  /// The level's geometry a ray the screen does not answer is traced against, as one parameter set a frame which every
  /// consumer binds (the reflections, the water), where the view traces rays; with the drawable `kinds`' parts, which
  /// each kind recorded over the same trace. The trace's shaders bind the grass's by name, so it traces nothing without
  /// it.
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
          trace_shadow_atlas: bindings.import_view(
            &mut *graph,
            "light shadow atlas",
            scene.light_shadows.get_atlas().view,
          ),
          trace_shadow_translucents: bindings.import_view(
            &mut *graph,
            "light shadow translucent atlas",
            scene.light_shadows.get_atlas().translucents,
          ),
          trace_shadow_sampler: scene.light_shadows.get_atlas().sampler,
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
  /// The top level stands built once the frame that built it is submitted.
  fn end_frame(&mut self) {
    if let Some(trace) = &mut self.trace {
      trace.is_built = true;
    }
  }
}

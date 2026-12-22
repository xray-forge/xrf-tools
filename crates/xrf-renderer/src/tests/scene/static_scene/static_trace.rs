use std::sync::Arc;

use xrf_collections::HashMap;
use xrf_math::glam::{Mat4, Vec3, Vec4};
use xrf_renderer_contract::{
  RenderAssetSource, RenderModel, RenderObject, RenderSector, StaticLayout, StaticMeshCluster, StaticModel,
  StaticModelMobility, StaticModelPart, StaticModelPlace, StaticModelSkin, StaticObjectTransform, StaticSector,
};
use xrf_renderer_core::{PassParameters, ProxyAllocator, ProxyHandle};
use xrf_testing::TestSkip;
use xrf_visual::SectorSurface;

use crate::context::gpu_context::GpuContext;
use crate::context::gpu_requirements::can_trace;
use crate::feature::lighting::lights::lights_uniform::LightsUniform;
use crate::feature::lighting::lights::records::light_record::LightRecord;
use crate::feature::lighting::shadows::shadow_uniform::ShadowUniform;
use crate::feature::scene::drawable::drawable_trace_instance::DrawableTraceInstance;
use crate::feature::scene::grass::trace::trace_grass_uniform::TraceGrassUniform;
use crate::feature::tracing::view_tlas::trace_parameters::TraceParameters;
use crate::frame::frame_encoder::FrameEncoder;
use crate::frame::frame_upload::FrameUpload;
use crate::scene::static_scene::item::static_item_context::StaticItemContext;
use crate::scene::static_scene::item::static_staged_sector::StaticStagedSector;
use crate::scene::static_scene::static_scene::StaticScene;
use crate::scene::static_scene::trace::static_trace::StaticTrace;
use crate::scene::texture::texture_cache::TextureCache;
use crate::shader::shader_library::ShaderLibrary;
use crate::tests::scene::static_scene::sector_fixture::{create_large_sector, create_sector};
use crate::tests::support::test_context::create_test_context;
use crate::tests::support::test_source::EmptySource;
use crate::tests::support::test_workers::create_workers;

/// A ray a probe traces, and what it met: its distance, below none for nothing; its record and triangle; and how far
/// the hit triangle's corners, read back through its record from its arena, interpolated and stood where its instance
/// stands them, are off the ray's point.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
struct Answer {
  distance: f32,
  record: u32,
  primitive: u32,
  error: f32,
}

/// What a probe traces each ray by: the scene's structure, its records, the arenas the hit's corners are read from.
const PROBE: &str = r"
struct Probe {
  origin: vec4<f32>,
  direction: vec4<f32>,
}

struct Answer {
  distance: f32,
  record: u32,
  primitive: u32,
  error: f32,
}

@group(0) @binding(0) var<storage, read> probes: array<Probe>;
@group(0) @binding(1) var<storage, read_write> answers: array<Answer>;

fn probe_word(flags: u32, at: u32) -> u32 {
  if ((flags & 4u) != 0u) {
    return trace_model_words[at];
  }

  return trace_baked_words[at];
}

@compute @workgroup_size(1)
fn cs_probe(@builtin(global_invocation_id) id: vec3<u32>) {
  let probe: Probe = probes[id.x];
  var query: ray_query;

  rayQueryInitialize(&query, trace_scene,
    RayDesc(RAY_FLAG_FORCE_OPAQUE, 0xffu, 0.0, 100.0, probe.origin.xyz, probe.direction.xyz));
  rayQueryProceed(&query);

  let hit: RayIntersection = rayQueryGetCommittedIntersection(&query);

  if (hit.kind == RAY_QUERY_INTERSECTION_NONE) {
    answers[id.x] = Answer(-1.0, 0u, 0u, 0.0);
    return;
  }

  let index: u32 = trace_instances[hit.instance_custom_data].first_record + hit.geometry_index;
  let record: TraceRecord = trace_records[index];
  let weights: vec3<f32> = vec3<f32>(1.0 - hit.barycentrics.x - hit.barycentrics.y, hit.barycentrics);
  var point: vec3<f32> = vec3<f32>(0.0);

  for (var corner: u32 = 0u; corner < 3u; corner++) {
    let at: u32 = (trace_indices[record.first_index + hit.primitive_index * 3u + corner] + record.vertex_start) *
      VERTEX_WORDS;

    point += vertex_position(probe_word(record.flags, at + VERTEX_POSITION),
      probe_word(record.flags, at + VERTEX_POSITION + 1u), probe_word(record.flags, at + VERTEX_POSITION + 2u)) *
      weights[corner];
  }

  answers[id.x] = Answer(hit.t, index, hit.primitive_index,
    distance(hit.object_to_world * vec4<f32>(point, 1.0), probe.origin.xyz + probe.direction.xyz * hit.t));
}
";

/// A model of one triangle two metres across, flat at its origin, in the model layout: its position in its first three
/// words as floats.
fn create_model() -> StaticModel {
  let positions: [[f32; 3]; 3] = [[-1.0, 0.0, -1.0], [1.0, 0.0, -1.0], [0.0, 0.0, 1.0]];
  let mut words: Vec<u32> = vec![0; StaticLayout::STRIDE as usize * positions.len()];

  for (vertex, position) in positions.iter().enumerate() {
    let at: usize = vertex * StaticLayout::STRIDE as usize + StaticLayout::POSITION;

    words[at..at + 3].copy_from_slice(bytemuck::cast_slice(position));
  }

  StaticModel {
    words,
    indices: vec![0, 1, 2],
    parts: vec![StaticModelPart {
      indices: 0..3,
      clusters: vec![StaticMeshCluster {
        first_index: 0,
        triangles: 1,
        sphere: Vec4::new(0.0, 0.0, 0.0, 1.5),
      }],
      surface: SectorSurface {
        shader_id: 0,
        shader_name: Some(String::from("models/model")),
        texture_name: Some(String::from("test")),
        hemi: None,
      },
      descriptor: None,
    }],
    sphere: Vec4::new(0.0, 0.0, 0.0, 1.5),
    bounds: [Vec3::new(-1.0, 0.0, -1.0), Vec3::new(1.0, 0.0, 1.0)],
    skin: None,
  }
}

/// A headless device that traces rays; none, saying why, where no GPU or no ray query is there.
fn create_tracing_context() -> Option<GpuContext> {
  let context: GpuContext = create_test_context("to trace with")?;

  if !can_trace(&context.device) {
    TestSkip::report(format_args!("'{}' has no ray queries", context.adapter_name));

    return None;
  }

  Some(context)
}

/// A sector's sections become a structure each traced against: a ray meets the ground and the raised triangle at their
/// distances, each on its own record, the hit's corners read back through the record from the arenas landing where the
/// ray met it; a ray past both meets nothing. Skipped, and says so, on a device without ray queries.
#[test]
fn traces_a_sector_through_its_records() {
  let Some(context) = create_tracing_context() else {
    return;
  };
  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
  let source: Arc<dyn RenderAssetSource> = Arc::new(EmptySource);
  let mut textures: TextureCache = TextureCache::new(device, queue, &create_workers());
  let mut scene: StaticScene = StaticScene::new(device, queue);
  let mut sectors: ProxyAllocator<RenderSector> = ProxyAllocator::new();
  let handle: ProxyHandle<RenderSector> = sectors.allocate();
  let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));

  scene
    .add_sector(
      &mut StaticItemContext {
        device,
        queue,
        encoder: &mut encoder,
        textures: &mut textures,
        source: &source,
      },
      &[],
      handle,
      &StaticStagedSector::stage(device, StaticSector::from(create_sector(0)), &[]).unwrap(),
    )
    .unwrap();
  scene.prepare_draws(device, queue, &mut encoder);

  let mut trace: StaticTrace = StaticTrace::new(device, queue);

  trace.update(
    FrameUpload {
      device,
      queue,
      encoder: &mut encoder,
    },
    &scene,
    |_| u64::MAX,
  );

  let probes: [[f32; 8]; 3] = [
    [0.5, 10.0, 0.25, 1.0, 0.0, -1.0, 0.0, 0.0],
    [10.0, 10.0, 0.0, 1.0, 0.0, -1.0, 0.0, 0.0],
    [50.0, 10.0, 50.0, 1.0, 0.0, -1.0, 0.0, 0.0],
  ];
  let answers: Vec<Answer> = run_probes(device, queue, encoder, &scene, &trace, &probes);

  assert!((answers[0].distance - 10.0).abs() < 1e-3, "{:?}", answers[0]);
  assert!((answers[1].distance - 5.0).abs() < 1e-3, "{:?}", answers[1]);
  assert_eq!(
    (answers[0].record, answers[1].record),
    (0, 1),
    "a record a section, in order"
  );
  assert!(answers[0].error < 1e-3 && answers[1].error < 1e-3, "{answers:?}");
  assert!(answers[2].distance < 0.0, "{:?}", answers[2]);
}

/// A sector's structure is built once: a sector coming in after it that makes the vertex and index arenas grow builds
/// only its own, and rays still meet the first sector's triangles exactly where they were. Skipped, and says so, on a
/// device without ray queries.
#[test]
fn keeps_a_sector_s_structure_when_the_arenas_grow() {
  let Some(context) = create_tracing_context() else {
    return;
  };
  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
  let source: Arc<dyn RenderAssetSource> = Arc::new(EmptySource);
  let mut textures: TextureCache = TextureCache::new(device, queue, &create_workers());
  let mut scene: StaticScene = StaticScene::new(device, queue);
  let mut sectors: ProxyAllocator<RenderSector> = ProxyAllocator::new();
  let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));
  let mut trace: StaticTrace = StaticTrace::new(device, queue);

  for package in [create_sector(0), create_large_sector(1, 70_000)] {
    scene
      .add_sector(
        &mut StaticItemContext {
          device,
          queue,
          encoder: &mut encoder,
          textures: &mut textures,
          source: &source,
        },
        &[],
        sectors.allocate(),
        &StaticStagedSector::stage(device, StaticSector::from(package), &[]).unwrap(),
      )
      .unwrap();
    scene.prepare_draws(device, queue, &mut encoder);
    trace.update(
      FrameUpload {
        device,
        queue,
        encoder: &mut encoder,
      },
      &scene,
      |_| u64::MAX,
    );
  }

  assert!(
    scene.geometry.words[0].get_generation() > 0 && scene.geometry.indices.get_generation() > 0,
    "the large sector grew both arenas"
  );
  assert_eq!(
    trace.get_structures_built(),
    2,
    "one structure a sector, none built again"
  );

  let probes: [[f32; 8]; 2] = [
    [0.5, 10.0, 0.25, 1.0, 0.0, -1.0, 0.0, 0.0],
    [10.0, 10.0, 0.0, 1.0, 0.0, -1.0, 0.0, 0.0],
  ];
  let answers: Vec<Answer> = run_probes(device, queue, encoder, &scene, &trace, &probes);

  assert!((answers[0].distance - 10.0).abs() < 1e-3, "{:?}", answers[0]);
  assert!((answers[1].distance - 5.0).abs() < 1e-3, "{:?}", answers[1]);
  assert!(answers[0].error < 1e-3 && answers[1].error < 1e-3, "{answers:?}");
}

/// Structures are built as a frame's budget of triangles allows, the first whatever it holds, and the instances are of
/// those built alone: of two sectors, a budget of one triangle builds one a frame and stands it alone, then the other.
/// Skipped, and says so, on a device without ray queries.
#[test]
fn builds_structures_a_budget_of_triangles_a_frame() {
  let Some(context) = create_tracing_context() else {
    return;
  };
  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
  let source: Arc<dyn RenderAssetSource> = Arc::new(EmptySource);
  let mut textures: TextureCache = TextureCache::new(device, queue, &create_workers());
  let mut scene: StaticScene = StaticScene::new(device, queue);
  let mut sectors: ProxyAllocator<RenderSector> = ProxyAllocator::new();
  let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));
  let mut trace: StaticTrace = StaticTrace::new(device, queue);

  for package in [create_sector(0), create_large_sector(1, 8)] {
    scene
      .add_sector(
        &mut StaticItemContext {
          device,
          queue,
          encoder: &mut encoder,
          textures: &mut textures,
          source: &source,
        },
        &[],
        sectors.allocate(),
        &StaticStagedSector::stage(device, StaticSector::from(package), &[]).unwrap(),
      )
      .unwrap();
  }

  scene.prepare_draws(device, queue, &mut encoder);

  let mut frames: Vec<(u64, usize)> = Vec::new();

  for _ in 0..3 {
    trace.update(
      FrameUpload {
        device,
        queue,
        encoder: &mut encoder,
      },
      &scene,
      |_| 1,
    );
    frames.push((trace.get_structures_built(), trace.get_instance_count()));
  }

  assert_eq!(
    frames,
    [(1, 1), (2, 2), (2, 2)],
    "a structure a frame, each standing once built"
  );
}

/// A scene with nothing in it fills a top level all the same, which no ray meets anything in. Skipped, and says so, on
/// a device without ray queries.
#[test]
fn traces_nothing_in_an_empty_scene() {
  let Some(context) = create_tracing_context() else {
    return;
  };
  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
  let mut scene: StaticScene = StaticScene::new(device, queue);
  let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));

  scene.prepare_draws(device, queue, &mut encoder);

  let mut trace: StaticTrace = StaticTrace::new(device, queue);

  trace.update(
    FrameUpload {
      device,
      queue,
      encoder: &mut encoder,
    },
    &scene,
    |_| u64::MAX,
  );

  let probes: [[f32; 8]; 2] = [
    [0.0, 10.0, 0.0, 1.0, 0.0, -1.0, 0.0, 0.0],
    [0.25, 0.5, 0.25, 1.0, 0.0, -1.0, 0.0, 0.0],
  ];
  let answers: Vec<Answer> = run_probes(device, queue, encoder, &scene, &trace, &probes);

  assert_eq!(trace.get_instance_count(), 0);
  assert!(answers.iter().all(|answer| answer.distance < 0.0), "{answers:?}");
}

/// Traces each probe's ray against a top level of the trace's instances alone and reads back what it met.
fn run_probes(
  device: &wgpu::Device,
  queue: &wgpu::Queue,
  mut encoder: FrameEncoder,
  scene: &StaticScene,
  trace: &StaticTrace,
  probes: &[[f32; 8]],
) -> Vec<Answer> {
  // Its structures are built in an encoder of their own first, as a frame builds them before its views' top levels.
  queue.submit([encoder.finish().0]);
  encoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));

  let tlas: wgpu::Tlas = build_tlas(device, &mut encoder, trace, &[]);

  run_probes_through(
    device,
    queue,
    encoder,
    ProbedScene {
      scene,
      trace,
      tlas: &tlas,
    },
    probes,
  )
}

/// Probe targets: the static scene, its trace, and a top level over it.
struct ProbedScene<'a> {
  scene: &'a StaticScene,
  trace: &'a StaticTrace,
  tlas: &'a wgpu::Tlas,
}

/// Traces each probe ray against a top level over the scene trace and reads back the hits.
fn run_probes_through(
  device: &wgpu::Device,
  queue: &wgpu::Queue,
  mut encoder: FrameEncoder,
  ProbedScene { scene, trace, tlas }: ProbedScene<'_>,
  probes: &[[f32; 8]],
) -> Vec<Answer> {
  let scope: wgpu::ErrorScopeGuard = device.push_error_scope(wgpu::ErrorFilter::Validation);
  let library: ShaderLibrary = ShaderLibrary::default();
  let source: String =
    library.compose("generated/common/scene_trace").unwrap() + &library.compose("static/vertex").unwrap() + PROBE;
  let module: wgpu::ShaderModule = device.create_shader_module(wgpu::ShaderModuleDescriptor {
    label: Some("trace probe"),
    source: wgpu::ShaderSource::Wgsl(source.into()),
  });
  let storage = |binding: u32, read_only: bool| wgpu::BindGroupLayoutEntry {
    binding,
    visibility: wgpu::ShaderStages::COMPUTE,
    ty: wgpu::BindingType::Buffer {
      ty: wgpu::BufferBindingType::Storage { read_only },
      has_dynamic_offset: false,
      min_binding_size: None,
    },
    count: None,
  };
  let probe_layout: wgpu::BindGroupLayout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
    label: Some("trace probe"),
    entries: &[storage(0, true), storage(1, false)],
  });
  let trace_layout: wgpu::BindGroupLayout = TraceParameters::create_layout(device);
  let pipeline: wgpu::ComputePipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
    label: Some("trace probe"),
    layout: Some(&device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
      label: Some("trace probe"),
      bind_group_layouts: &[Some(&probe_layout), None, None, Some(&trace_layout)],
      ..Default::default()
    })),
    module: &module,
    entry_point: Some("cs_probe"),
    compilation_options: Default::default(),
    cache: None,
  });
  let rays: wgpu::Buffer = device.create_buffer(&wgpu::BufferDescriptor {
    label: Some("trace probe rays"),
    size: size_of_val(probes) as u64,
    usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
    mapped_at_creation: false,
  });
  let answer_bytes: u64 = (probes.len() * size_of::<Answer>()) as u64;
  let answers: wgpu::Buffer = device.create_buffer(&wgpu::BufferDescriptor {
    label: Some("trace probe answers"),
    size: answer_bytes,
    usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
    mapped_at_creation: false,
  });
  let readback: wgpu::Buffer = device.create_buffer(&wgpu::BufferDescriptor {
    label: Some("trace probe readback"),
    size: answer_bytes,
    usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
    mapped_at_creation: false,
  });

  queue.write_buffer(&rays, 0, bytemuck::cast_slice(probes));

  let probe_group: wgpu::BindGroup = device.create_bind_group(&wgpu::BindGroupDescriptor {
    label: Some("trace probe"),
    layout: &probe_layout,
    entries: &[
      wgpu::BindGroupEntry {
        binding: 0,
        resource: rays.as_entire_binding(),
      },
      wgpu::BindGroupEntry {
        binding: 1,
        resource: answers.as_entire_binding(),
      },
    ],
  });
  // `TraceParameters`' buffers in their order, after the structure.
  let buffers: [&wgpu::Buffer; 8] = [
    trace.get_instances(),
    trace.get_records(),
    scene.geometry.places.get_buffer(),
    scene.geometry.words[StaticLayout::Baked.get_index()].get_buffer(),
    scene.geometry.words[StaticLayout::Tree.get_index()].get_buffer(),
    scene.geometry.words[StaticLayout::Model.get_index()].get_buffer(),
    scene.geometry.indices.get_buffer(),
    scene.surfaces.buffer.get_buffer(),
  ];
  // No light, an atlas of one texel for both its kinds of casters and no sun's cascade: the probe lights nothing.
  let lights: wgpu::Buffer = device.create_buffer(&wgpu::BufferDescriptor {
    label: Some("trace probe lights"),
    size: size_of::<LightRecord>() as u64,
    usage: wgpu::BufferUsages::STORAGE,
    mapped_at_creation: false,
  });
  let light_view: wgpu::Buffer = device.create_buffer(&wgpu::BufferDescriptor {
    label: Some("trace probe light view"),
    size: size_of::<LightsUniform>() as u64,
    usage: wgpu::BufferUsages::UNIFORM,
    mapped_at_creation: false,
  });
  let atlas: wgpu::TextureView = device
    .create_texture(&wgpu::TextureDescriptor {
      label: Some("trace probe atlas"),
      size: wgpu::Extent3d {
        width: 1,
        height: 1,
        depth_or_array_layers: 1,
      },
      mip_level_count: 1,
      sample_count: 1,
      dimension: wgpu::TextureDimension::D2,
      format: wgpu::TextureFormat::Depth32Float,
      usage: wgpu::TextureUsages::TEXTURE_BINDING,
      view_formats: &[],
      texture_binding_view_dimension: None,
    })
    .create_view(&Default::default());
  let sun_maps: wgpu::TextureView = device
    .create_texture(&wgpu::TextureDescriptor {
      label: Some("trace probe sun maps"),
      size: wgpu::Extent3d {
        width: 1,
        height: 1,
        depth_or_array_layers: 1,
      },
      mip_level_count: 1,
      sample_count: 1,
      dimension: wgpu::TextureDimension::D2,
      format: wgpu::TextureFormat::Depth32Float,
      usage: wgpu::TextureUsages::TEXTURE_BINDING,
      view_formats: &[],
      texture_binding_view_dimension: None,
    })
    .create_view(&wgpu::TextureViewDescriptor {
      dimension: Some(wgpu::TextureViewDimension::D2Array),
      ..Default::default()
    });
  let sun_shadows: wgpu::Buffer = device.create_buffer(&wgpu::BufferDescriptor {
    label: Some("trace probe sun shadows"),
    size: size_of::<ShadowUniform>() as u64,
    usage: wgpu::BufferUsages::UNIFORM,
    mapped_at_creation: false,
  });
  let compare: wgpu::Sampler = device.create_sampler(&wgpu::SamplerDescriptor {
    label: Some("trace probe atlas compare"),
    compare: Some(wgpu::CompareFunction::GreaterEqual),
    ..Default::default()
  });
  // No grass either: its grid, slots, models, colours and cards nothing, its uniform naming no model.
  let grass: wgpu::Buffer = device.create_buffer(&wgpu::BufferDescriptor {
    label: Some("trace probe grass"),
    size: size_of::<TraceGrassUniform>() as u64,
    usage: wgpu::BufferUsages::UNIFORM,
    mapped_at_creation: false,
  });

  let empty: wgpu::BindingResource<'_> = trace.get_empty().as_entire_binding();
  // `TraceParameters`' resources in their order, each bound at its place in it.
  let resources: Vec<wgpu::BindingResource<'_>> = [tlas.as_binding()]
    .into_iter()
    .chain(buffers.iter().map(|buffer| buffer.as_entire_binding()))
    .chain([
      lights.as_entire_binding(),
      light_view.as_entire_binding(),
      wgpu::BindingResource::TextureView(&atlas),
      wgpu::BindingResource::TextureView(&atlas),
      wgpu::BindingResource::Sampler(&compare),
      wgpu::BindingResource::TextureView(&sun_maps),
      sun_shadows.as_entire_binding(),
      empty.clone(),
      empty.clone(),
      empty.clone(),
      empty.clone(),
      grass.as_entire_binding(),
      empty,
      scene.geometry.trace_densities.get_buffer().as_entire_binding(),
      wgpu::BindingResource::Sampler(&compare),
    ])
    .collect();
  let entries: Vec<wgpu::BindGroupEntry<'_>> = resources
    .into_iter()
    .enumerate()
    .map(|(binding, resource)| wgpu::BindGroupEntry {
      binding: binding as u32,
      resource,
    })
    .collect();

  let trace_group: wgpu::BindGroup = device.create_bind_group(&wgpu::BindGroupDescriptor {
    label: Some("trace probe scene"),
    layout: &trace_layout,
    entries: &entries,
  });

  {
    let mut pass: wgpu::ComputePass<'_> = encoder.begin_compute_pass(&Default::default());

    pass.set_pipeline(&pipeline);
    pass.set_bind_group(0, &probe_group, &[]);
    pass.set_bind_group(3, &trace_group, &[0, 0, 0]);
    pass.dispatch_workgroups(probes.len() as u32, 1, 1);
  }

  encoder.copy_buffer_to_buffer(&answers, 0, &readback, 0, answer_bytes);
  queue.submit([encoder.finish().0]);
  readback.slice(..).map_async(wgpu::MapMode::Read, |_| ());
  device.poll(wgpu::PollType::wait_indefinitely()).unwrap();

  let bytes: Vec<u8> = readback.slice(..).get_mapped_range().unwrap().to_vec();

  if let Some(error) = pollster::block_on(scope.pop()) {
    panic!("The probe does not validate: {error}");
  }

  bytemuck::cast_slice(&bytes).to_vec()
}

/// A spawned model is traced where each of its objects stands, both on the model's one record, its corners landing
/// where the ray met it; an object taken out of the scene is traced no more.
#[test]
fn traces_spawned_objects_where_they_stand() {
  let Some(context) = create_tracing_context() else {
    return;
  };
  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
  let source: Arc<dyn RenderAssetSource> = Arc::new(EmptySource);
  let mut textures: TextureCache = TextureCache::new(device, queue, &create_workers());
  let mut scene: StaticScene = StaticScene::new(device, queue);
  let mut sectors: ProxyAllocator<RenderSector> = ProxyAllocator::new();
  let mut models: ProxyAllocator<RenderModel> = ProxyAllocator::new();
  let mut objects: ProxyAllocator<RenderObject> = ProxyAllocator::new();
  let model: ProxyHandle<RenderModel> = models.allocate();
  let standing: [ProxyHandle<RenderObject>; 2] = [objects.allocate(), objects.allocate()];
  let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));

  scene
    .add_sector(
      &mut StaticItemContext {
        device,
        queue,
        encoder: &mut encoder,
        textures: &mut textures,
        source: &source,
      },
      &[],
      sectors.allocate(),
      &StaticStagedSector::stage(device, StaticSector::from(create_sector(0)), &[]).unwrap(),
    )
    .unwrap();
  scene
    .add_model(
      &mut StaticItemContext {
        device,
        queue,
        encoder: &mut encoder,
        textures: &mut textures,
        source: &source,
      },
      model,
      &create_model(),
    )
    .unwrap();

  for (index, handle) in standing.iter().enumerate() {
    let place: StaticModelPlace = StaticModelPlace {
      object: index as u32,
      transform: Mat4::from_translation(Vec3::new(30.0 + index as f32 * 10.0, 2.0 + index as f32, 0.0)),
      lighting: None,
      group: 0,
      mobility: StaticModelMobility::Static,
    };

    scene.add_object(device, queue, *handle, model, &place).unwrap();
  }

  scene.prepare_draws(device, queue, &mut encoder);

  let mut trace: StaticTrace = StaticTrace::new(device, queue);

  trace.update(
    FrameUpload {
      device,
      queue,
      encoder: &mut encoder,
    },
    &scene,
    |_| u64::MAX,
  );

  let probes: [[f32; 8]; 2] = [
    [30.0, 10.0, 0.0, 1.0, 0.0, -1.0, 0.0, 0.0],
    [40.0, 10.0, 0.0, 1.0, 0.0, -1.0, 0.0, 0.0],
  ];
  let answers: Vec<Answer> = run_probes(device, queue, encoder, &scene, &trace, &probes);

  assert!((answers[0].distance - 8.0).abs() < 1e-3, "{:?}", answers[0]);
  assert!((answers[1].distance - 7.0).abs() < 1e-3, "{:?}", answers[1]);
  assert_eq!(
    (answers[0].record, answers[1].record),
    (2, 2),
    "the model's record, after the sector's two"
  );
  assert!(answers[0].error < 1e-3 && answers[1].error < 1e-3, "{answers:?}");

  let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));

  scene.remove_object(standing[0]);
  scene.prepare_draws(device, queue, &mut encoder);
  trace.update(
    FrameUpload {
      device,
      queue,
      encoder: &mut encoder,
    },
    &scene,
    |_| u64::MAX,
  );

  let answers: Vec<Answer> = run_probes(device, queue, encoder, &scene, &trace, &probes);

  assert!(answers[0].distance < 0.0, "{:?}", answers[0]);
  assert!((answers[1].distance - 7.0).abs() < 1e-3, "{:?}", answers[1]);
}

/// Builds a top level over `trace` as `ViewTlasFeature` does: every listed instance, then the `movable` ones.
fn build_tlas(
  device: &wgpu::Device,
  encoder: &mut FrameEncoder,
  trace: &StaticTrace,
  movable: &[DrawableTraceInstance<'_>],
) -> wgpu::Tlas {
  let first: usize = trace.get_instance_count();
  let mut tlas: wgpu::Tlas = device.create_tlas(&wgpu::CreateTlasDescriptor {
    label: Some("trace test view"),
    max_instances: (first + movable.len()).max(1) as u32,
    flags: wgpu::AccelerationStructureFlags::PREFER_FAST_TRACE,
    update_mode: wgpu::AccelerationStructureUpdateMode::Build,
  });

  trace.fill_tlas(&mut tlas, &HashMap::new());

  for (index, instance) in movable.iter().enumerate() {
    tlas[first + index] = Some(wgpu::TlasInstance::new(
      instance.blas,
      instance.transform,
      instance.custom_index,
      instance.mask,
      0,
      wgpu::AccelerationStructureInstanceFlags::empty(),
    ));
  }

  encoder.build_acceleration_structures(std::iter::empty::<&wgpu::BlasBuildEntry<'_>>(), std::iter::once(&tlas));

  tlas
}

/// Builds a view's top level over `trace`, each movable object of `scene` standing in it at its position.
fn build_view_tlas(
  device: &wgpu::Device,
  encoder: &mut FrameEncoder,
  scene: &StaticScene,
  trace: &StaticTrace,
) -> wgpu::Tlas {
  let movable: Vec<DrawableTraceInstance<'_>> = trace.list_movable_instances(scene).collect();

  build_tlas(device, encoder, trace, &movable)
}

/// Movable objects are in none of the trace's instances, and transform updates list none anew; a view's top level places
/// them each frame by their own instance entry.
#[test]
fn traces_a_movable_object_through_a_view_s_own_top_level_where_it_stands_now() {
  let Some(context) = create_tracing_context() else {
    return;
  };
  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
  let source: Arc<dyn RenderAssetSource> = Arc::new(EmptySource);
  let mut textures: TextureCache = TextureCache::new(device, queue, &create_workers());
  let mut scene: StaticScene = StaticScene::new(device, queue);
  let mut models: ProxyAllocator<RenderModel> = ProxyAllocator::new();
  let mut objects: ProxyAllocator<RenderObject> = ProxyAllocator::new();
  let model: ProxyHandle<RenderModel> = models.allocate();
  let (static_object, movable): (ProxyHandle<RenderObject>, ProxyHandle<RenderObject>) =
    (objects.allocate(), objects.allocate());
  let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));

  scene
    .add_model(
      &mut StaticItemContext {
        device,
        queue,
        encoder: &mut encoder,
        textures: &mut textures,
        source: &source,
      },
      model,
      &create_model(),
    )
    .unwrap();

  for (object, handle, x, mobility) in [
    (0, static_object, 30.0, StaticModelMobility::Static),
    (1, movable, 40.0, StaticModelMobility::Movable),
  ] {
    let place: StaticModelPlace = StaticModelPlace {
      object,
      transform: Mat4::from_translation(Vec3::new(x, 3.0, 0.0)),
      lighting: None,
      group: 0,
      mobility,
    };

    scene.add_object(device, queue, handle, model, &place).unwrap();
  }

  scene.prepare_draws(device, queue, &mut encoder);

  let mut trace: StaticTrace = StaticTrace::new(device, queue);

  trace.update(
    FrameUpload {
      device,
      queue,
      encoder: &mut encoder,
    },
    &scene,
    |_| u64::MAX,
  );

  let probes: [[f32; 8]; 3] = [
    [30.0, 10.0, 0.0, 1.0, 0.0, -1.0, 0.0, 0.0],
    [40.0, 10.0, 0.0, 1.0, 0.0, -1.0, 0.0, 0.0],
    [50.0, 10.0, 0.0, 1.0, 0.0, -1.0, 0.0, 0.0],
  ];
  let answers: Vec<Answer> = run_probes(device, queue, encoder, &scene, &trace, &probes);

  assert_eq!(trace.get_instance_count(), 1, "the static object alone");
  assert!((answers[0].distance - 7.0).abs() < 1e-3, "{:?}", answers[0]);
  assert!(
    answers[1].distance < 0.0,
    "the trace's instances leave the movable object out: {:?}",
    answers[1]
  );

  let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));
  let view: wgpu::Tlas = build_view_tlas(device, &mut encoder, &scene, &trace);
  let answers: Vec<Answer> = run_probes_through(
    device,
    queue,
    encoder,
    ProbedScene {
      scene: &scene,
      trace: &trace,
      tlas: &view,
    },
    &probes,
  );

  assert!((answers[1].distance - 7.0).abs() < 1e-3, "{:?}", answers[1]);
  assert_eq!(answers[1].record, answers[0].record, "the model's one record");
  assert!(answers[1].error < 1e-3, "{:?}", answers[1]);
  assert!(answers[2].distance < 0.0, "{:?}", answers[2]);

  // Its transform updated, the scene's trace lists nothing anew; the view's next top level stands it where it moved
  // to.
  let version: u64 = trace.get_version();
  let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));

  scene.update_transforms(&[StaticObjectTransform {
    handle: movable,
    transform: Mat4::from_translation(Vec3::new(50.0, 3.0, 0.0)),
    is_teleport: false,
  }]);
  scene.prepare_draws(device, queue, &mut encoder);
  trace.update(
    FrameUpload {
      device,
      queue,
      encoder: &mut encoder,
    },
    &scene,
    |_| u64::MAX,
  );

  assert_eq!(
    trace.get_version(),
    version,
    "a transform update lists no instances anew"
  );

  let view: wgpu::Tlas = build_view_tlas(device, &mut encoder, &scene, &trace);
  let answers: Vec<Answer> = run_probes_through(
    device,
    queue,
    encoder,
    ProbedScene {
      scene: &scene,
      trace: &trace,
      tlas: &view,
    },
    &probes,
  );

  assert!(answers[1].distance < 0.0, "{:?}", answers[1]);
  assert!((answers[2].distance - 7.0).abs() < 1e-3, "{:?}", answers[2]);
  assert!(answers[2].error < 1e-3, "{:?}", answers[2]);
}

// A model's structure is built as it comes into the scene, before any object stands as it, so its objects stand built.
#[test]
fn builds_a_models_structure_ahead_of_its_objects() {
  let Some(context) = create_tracing_context() else {
    return;
  };
  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
  let source: Arc<dyn RenderAssetSource> = Arc::new(EmptySource);
  let mut textures: TextureCache = TextureCache::new(device, queue, &create_workers());
  let mut scene: StaticScene = StaticScene::new(device, queue);
  let mut models: ProxyAllocator<RenderModel> = ProxyAllocator::new();
  let mut objects: ProxyAllocator<RenderObject> = ProxyAllocator::new();
  let model: ProxyHandle<RenderModel> = models.allocate();
  let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));
  let mut trace: StaticTrace = StaticTrace::new(device, queue);

  scene
    .add_model(
      &mut StaticItemContext {
        device,
        queue,
        encoder: &mut encoder,
        textures: &mut textures,
        source: &source,
      },
      model,
      &create_model(),
    )
    .unwrap();
  scene.prepare_draws(device, queue, &mut encoder);
  trace.update(
    FrameUpload {
      device,
      queue,
      encoder: &mut encoder,
    },
    &scene,
    |_| u64::MAX,
  );

  assert_eq!(trace.get_structures_built(), 1, "built with no object standing as it");

  let place: StaticModelPlace = StaticModelPlace {
    object: 0,
    transform: Mat4::IDENTITY,
    lighting: None,
    group: 0,
    mobility: StaticModelMobility::Static,
  };

  scene
    .add_object(device, queue, objects.allocate(), model, &place)
    .unwrap();
  scene.prepare_draws(device, queue, &mut encoder);
  trace.update(
    FrameUpload {
      device,
      queue,
      encoder: &mut encoder,
    },
    &scene,
    |_| u64::MAX,
  );

  assert_eq!(trace.get_structures_built(), 1, "its object builds none");
  assert_eq!(trace.get_instance_count(), 1);
}

// A creature coming online changes nothing rays meet, so the level's instances stand as they were listed.
#[test]
fn lists_no_instances_anew_for_what_no_ray_meets() {
  let Some(context) = create_tracing_context() else {
    return;
  };
  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
  let source: Arc<dyn RenderAssetSource> = Arc::new(EmptySource);
  let mut textures: TextureCache = TextureCache::new(device, queue, &create_workers());
  let mut scene: StaticScene = StaticScene::new(device, queue);
  let mut models: ProxyAllocator<RenderModel> = ProxyAllocator::new();
  let mut objects: ProxyAllocator<RenderObject> = ProxyAllocator::new();
  let (rigid, skinned): (ProxyHandle<RenderModel>, ProxyHandle<RenderModel>) = (models.allocate(), models.allocate());
  let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));
  let mut trace: StaticTrace = StaticTrace::new(device, queue);
  let place = |mobility: StaticModelMobility| StaticModelPlace {
    object: 0,
    transform: Mat4::IDENTITY,
    lighting: None,
    group: 0,
    mobility,
  };
  let creature: StaticModel = StaticModel {
    skin: Some(StaticModelSkin {
      bones: 1,
      links: vec![0; 3 * 2],
    }),
    ..create_model()
  };
  let mut list = |scene: &mut StaticScene, encoder: &mut FrameEncoder| -> u64 {
    scene.prepare_draws(device, queue, encoder);
    trace.update(FrameUpload { device, queue, encoder }, scene, |_| u64::MAX);

    trace.get_version()
  };

  scene
    .add_model(
      &mut StaticItemContext {
        device,
        queue,
        encoder: &mut encoder,
        textures: &mut textures,
        source: &source,
      },
      rigid,
      &create_model(),
    )
    .unwrap();

  let listed: u64 = list(&mut scene, &mut encoder);
  let creature_object: ProxyHandle<RenderObject> = objects.allocate();

  scene
    .add_model(
      &mut StaticItemContext {
        device,
        queue,
        encoder: &mut encoder,
        textures: &mut textures,
        source: &source,
      },
      skinned,
      &creature,
    )
    .unwrap();
  scene
    .add_object(
      device,
      queue,
      creature_object,
      skinned,
      &place(StaticModelMobility::Movable),
    )
    .unwrap();
  scene
    .add_object(
      device,
      queue,
      objects.allocate(),
      rigid,
      &place(StaticModelMobility::FirstPerson),
    )
    .unwrap();
  assert_eq!(
    list(&mut scene, &mut encoder),
    listed,
    "a creature and what the player holds"
  );

  scene.remove_object(creature_object);
  scene.remove_model(skinned);
  assert_eq!(list(&mut scene, &mut encoder), listed, "the creature gone");

  scene
    .add_object(
      device,
      queue,
      objects.allocate(),
      rigid,
      &place(StaticModelMobility::Static),
    )
    .unwrap();
  assert_ne!(list(&mut scene, &mut encoder), listed, "an object rays meet");
}

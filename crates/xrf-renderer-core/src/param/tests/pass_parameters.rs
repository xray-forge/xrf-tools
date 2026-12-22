use xrf_math::glam::Vec4;

use crate::alloc::UploadSlice;
use crate::graph::{
  FrameGraph, GraphBindings, GraphBufferAccess, GraphBufferDescriptor, GraphCompileOptions, GraphRuntime, GraphTexture,
  GraphTextureAccess, GraphTextureDescriptor,
};
use crate::param::tests::fixtures::{
  Blur, Cascades, Clashing, ClashingLate, Count, ENVIRONMENT_CUBES, Environment, Head, Light, Lit, Reflection, Scale,
  Settings, Shade, Surface, Traced, Twice, Undeclared,
};
use crate::param::{
  IncludedParameters, PassParameters, ShaderBindings, StorageArray, StorageArrayMut, StorageField, StorageValue,
  StorageValueMut, UniformBinding,
};
use crate::shader::ShaderDeclarations;

#[test]
fn derives_the_layout_with_writable_bindings_kept_from_the_vertex_stage() {
  let entries: Vec<wgpu::BindGroupLayoutEntry> = Blur::get_layout_entries();
  let every: wgpu::ShaderStages = wgpu::ShaderStages::VERTEX_FRAGMENT | wgpu::ShaderStages::COMPUTE;

  assert_eq!(entries.len(), 4);
  assert_eq!(
    entries.iter().map(|entry| entry.binding).collect::<Vec<_>>(),
    [0, 1, 2, 3]
  );
  assert_eq!(entries[0].visibility, every);
  assert!(matches!(
    entries[0].ty,
    wgpu::BindingType::Texture {
      sample_type: wgpu::TextureSampleType::Float { filterable: true },
      view_dimension: wgpu::TextureViewDimension::D2,
      ..
    }
  ));
  assert!(matches!(
    entries[1].ty,
    wgpu::BindingType::Texture {
      sample_type: wgpu::TextureSampleType::Depth,
      ..
    }
  ));
  assert_eq!(
    entries[2].visibility,
    wgpu::ShaderStages::FRAGMENT | wgpu::ShaderStages::COMPUTE
  );
  assert!(matches!(
    entries[2].ty,
    wgpu::BindingType::StorageTexture {
      access: wgpu::StorageTextureAccess::WriteOnly,
      format: wgpu::TextureFormat::Rgba16Float,
      ..
    }
  ));
  assert!(matches!(
    entries[3].ty,
    wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)
  ));
}

#[test]
fn declares_atomic_counters_naga_accepts_and_binds_a_range() {
  let source: String = format!(
    "{}@compute @workgroup_size(1) fn main() {{ atomicAdd(&counters[0], list[0]); }}
",
    Count::get_wgsl_bindings()
  );

  assert!(source.contains("var<storage, read_write> counters: array<atomic<u32>>;"));

  let module: naga::Module = naga::front::wgsl::parse_str(&source).unwrap();

  naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all())
    .validate(&module)
    .unwrap();

  let mut graph: FrameGraph<'_> = FrameGraph::new();
  let list = graph.import_buffer(GraphBufferDescriptor::new("list", 1024));

  assert_eq!(
    StorageArray::<u32>::new_range(list, 256, 64).get_range(),
    Some((256, 64))
  );
  assert_eq!(StorageArray::<u32>::new(list).get_range(), None);
}

#[test]
fn derives_the_wgsl_bindings_named_as_the_fields() {
  assert_eq!(
    Blur::get_wgsl_bindings(),
    "@group(1) @binding(0) var source: texture_2d<f32>;\n\
     @group(1) @binding(1) var depth: texture_depth_2d;\n\
     @group(1) @binding(2) var destination: texture_storage_2d<rgba16float, write>;\n\
     @group(1) @binding(3) var linear: sampler;\n"
  );
  assert_eq!(
    Scale::get_wgsl_bindings(),
    "@group(0) @binding(0) var<uniform> settings: Settings;\n\
     @group(0) @binding(1) var<storage, read> input: array<u32>;\n\
     @group(0) @binding(2) var<storage, read_write> output: array<u32>;\n"
  );
}

#[test]
fn declares_the_accesses_its_bindings_make() {
  let mut graph: FrameGraph<'_> = FrameGraph::new();
  let source = graph.create_texture(GraphTextureDescriptor::new_2d(
    "source",
    8,
    8,
    wgpu::TextureFormat::Rgba8Unorm,
  ));
  let depth = graph.create_texture(GraphTextureDescriptor::new_2d(
    "depth",
    8,
    8,
    wgpu::TextureFormat::Depth32Float,
  ));
  let destination = graph.create_texture(GraphTextureDescriptor::new_2d(
    "destination",
    8,
    8,
    wgpu::TextureFormat::Rgba16Float,
  ));
  let input = graph.create_buffer(GraphBufferDescriptor::new("input", 64));
  let output = graph.create_buffer(GraphBufferDescriptor::new("output", 64));
  let shade: Shade = Shade {
    source,
    depth,
    destination,
  };

  assert_eq!(
    shade.list_texture_accesses(),
    [
      (source, GraphTextureAccess::Sampled),
      (depth, GraphTextureAccess::Sampled),
      (destination, GraphTextureAccess::StorageWrite)
    ]
  );

  let storage = (StorageArray::<u32>::new(input), StorageArrayMut::<u32>::new(output));

  assert_eq!(StorageField::get_access(&storage.0), GraphBufferAccess::StorageRead);
  assert_eq!(
    StorageField::get_access(&storage.1),
    GraphBufferAccess::StorageReadWrite
  );
}

#[test]
fn derives_bindings_naga_accepts_in_a_shader() {
  let mut declarations: ShaderDeclarations = ShaderDeclarations::new();

  Scale::declare(&mut declarations);

  let source: String = format!(
    "{}\n{}\n{}\n{}",
    declarations.to_wgsl(),
    Scale::get_wgsl_bindings(),
    Blur::get_wgsl_bindings(),
    "@compute @workgroup_size(64) fn main(@builtin(global_invocation_id) id: vec3<u32>) {
       output[id.x] = input[id.x] * u32(settings.factor.x);
       let color: vec4<f32> = textureSampleLevel(source, linear, vec2<f32>(0.5), 0.0);
       let near: f32 = textureLoad(depth, vec2<i32>(0), 0);
       textureStore(destination, vec2<i32>(0), color * near);
     }"
  );
  let module: naga::Module =
    naga::front::wgsl::parse_str(&source).unwrap_or_else(|error| panic!("{}", error.emit_to_string(&source)));

  naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all())
    .validate(&module)
    .unwrap();
}

/// `Scale`'s body: each input times the settings' factor.
const SCALE: &str = "output[id.x] = input[id.x] * u32(settings.factor.x);";

/// A compute pipeline binding `P` whose 64 invocations run `body` over their index, `id`.
fn create_pipeline<P: PassParameters>(
  device: &wgpu::Device,
  runtime: &mut GraphRuntime,
  body: &str,
) -> wgpu::ComputePipeline {
  let mut declarations: ShaderDeclarations = ShaderDeclarations::new();

  P::declare(&mut declarations);

  let module: wgpu::ShaderModule = device.create_shader_module(wgpu::ShaderModuleDescriptor {
    label: Some(P::LAYOUT_KEY),
    source: wgpu::ShaderSource::Wgsl(
      format!(
        "{}\n{}\n@compute @workgroup_size(64) fn main(@builtin(global_invocation_id) id: vec3<u32>) {{ {body} }}",
        declarations.to_wgsl(),
        P::get_wgsl_bindings()
      )
      .into(),
    ),
  });
  let layout: wgpu::PipelineLayout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
    label: Some(P::LAYOUT_KEY),
    bind_group_layouts: &[Some(&runtime.bind_groups.get_layout::<P>(device))],
    ..Default::default()
  });

  device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
    label: Some(P::LAYOUT_KEY),
    layout: Some(&layout),
    module: &module,
    entry_point: Some("main"),
    compilation_options: Default::default(),
    cache: None,
  })
}

/// The words `buffer` holds once every submission is done.
fn read_words((device, queue): (&wgpu::Device, &wgpu::Queue), buffer: &wgpu::Buffer) -> Vec<u32> {
  let readback: wgpu::Buffer = device.create_buffer(&wgpu::BufferDescriptor {
    label: Some("readback"),
    size: buffer.size(),
    usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
    mapped_at_creation: false,
  });
  let mut encoder: wgpu::CommandEncoder = device.create_command_encoder(&Default::default());

  encoder.copy_buffer_to_buffer(buffer, 0, &readback, 0, buffer.size());
  queue.submit([encoder.finish()]);
  readback.slice(..).map_async(wgpu::MapMode::Read, |_| {});
  device.poll(wgpu::PollType::wait_indefinitely()).unwrap();

  bytemuck::cast_slice(&readback.slice(..).get_mapped_range().unwrap()).to_vec()
}

#[test]
fn binds_parameters_in_a_compute_pass_and_reuses_the_bind_group() {
  let Some((device, queue)) = crate::tests::test_device::create_device() else {
    return;
  };
  let size: u64 = 64 * 4;
  let buffer = |label: &'static str, usage: wgpu::BufferUsages| {
    device.create_buffer(&wgpu::BufferDescriptor {
      label: Some(label),
      size,
      usage,
      mapped_at_creation: false,
    })
  };
  let input_buffer: wgpu::Buffer = buffer("input", wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST);
  let output_buffer: wgpu::Buffer = buffer("output", wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC);

  queue.write_buffer(
    &input_buffer,
    0,
    bytemuck::cast_slice(&(0..64u32).collect::<Vec<u32>>()),
  );

  let mut runtime: GraphRuntime = GraphRuntime::new(&device, &queue);
  let pipeline: wgpu::ComputePipeline = create_pipeline::<Scale>(&device, &mut runtime, SCALE);

  for factor in [2.0f32, 3.0] {
    let settings = runtime.push_uniform(&Settings {
      factor: Vec4::splat(factor),
    });
    let mut graph: FrameGraph<'_> = FrameGraph::new();
    let input = graph.import_buffer(GraphBufferDescriptor::new("input", size));
    let output = graph.import_buffer(GraphBufferDescriptor::new("output", size));
    let scale: Scale = Scale {
      settings,
      input: StorageArray::new(input),
      output: StorageArrayMut::new(output),
    };
    let pipeline: &wgpu::ComputePipeline = &pipeline;

    graph
      .add_compute_pass("scale")
      .parameters(&scale)
      .record(move |context| {
        context.bind(&scale);
        context.get_pass().set_pipeline(pipeline);
        context.get_pass().dispatch_workgroups(1, 1, 1);
      });

    let compiled = graph.compile(&GraphCompileOptions::default()).unwrap();
    let mut bindings: GraphBindings<'_> = GraphBindings::new();

    bindings
      .bind_buffer(input, &input_buffer)
      .bind_buffer(output, &output_buffer);
    queue.submit(
      compiled
        .execute((&device, &queue), &mut runtime, &bindings)
        .unwrap()
        .commands,
    );
  }

  assert_eq!(
    runtime.bind_groups.get_bind_group_count(),
    1,
    "the second frame binds the same resources"
  );

  let words: Vec<u32> = read_words((&device, &queue), &output_buffer);

  assert_eq!(
    words[..4],
    [0, 3, 6, 9],
    "the second frame's factor, read at its own offset"
  );
  assert_eq!(words[63], 189);
}

/// A uniform bound from a graph buffer is declared to the graph, which runs the pass writing it first, and reads what
/// that pass wrote this frame.
#[test]
fn reads_a_uniform_an_earlier_pass_of_the_frame_wrote() {
  let Some((device, queue)) = crate::tests::test_device::create_device() else {
    return;
  };
  let size: u64 = 64 * 4;
  let buffer = |label: &'static str, size: u64, usage: wgpu::BufferUsages| {
    device.create_buffer(&wgpu::BufferDescriptor {
      label: Some(label),
      size,
      usage: usage | wgpu::BufferUsages::STORAGE,
      mapped_at_creation: false,
    })
  };
  let state_size: u64 = size_of::<Settings>() as u64;
  let given_buffer: wgpu::Buffer = buffer("given", size, wgpu::BufferUsages::COPY_DST);
  let state_buffer: wgpu::Buffer = buffer("state", state_size, wgpu::BufferUsages::UNIFORM);
  let output_buffer: wgpu::Buffer = buffer("output", size, wgpu::BufferUsages::COPY_SRC);
  let mut words: Vec<u32> = (0..64u32).collect();

  // The settings the first pass reads at the buffer's head are the input's first words too.
  words[..4].copy_from_slice(&[2.0f32.to_bits(); 4]);
  queue.write_buffer(&given_buffer, 0, bytemuck::cast_slice(&words));

  let mut runtime: GraphRuntime = GraphRuntime::new(&device, &queue);
  let head_pipeline: wgpu::ComputePipeline = create_pipeline::<Head>(
    &device,
    &mut runtime,
    "if (id.x == 0u) { state.factor = settings.factor + 3.0; }",
  );
  let scale_pipeline: wgpu::ComputePipeline = create_pipeline::<Scale>(&device, &mut runtime, SCALE);
  let mut graph: FrameGraph<'_> = FrameGraph::new();
  let given = graph.import_buffer(GraphBufferDescriptor::new("given", size));
  let output = graph.import_buffer(GraphBufferDescriptor::new("output", size));
  let state = graph.import_buffer(GraphBufferDescriptor::new("state", state_size));
  let head: Head = Head {
    settings: StorageValue::new(given),
    state: StorageValueMut::new(state),
  };
  let scale: Scale = Scale {
    settings: UniformBinding::from_buffer(state),
    input: StorageArray::new(given),
    output: StorageArrayMut::new(output),
  };

  assert!(
    scale
      .list_buffer_accesses()
      .contains(&(state, GraphBufferAccess::Uniform))
  );
  assert_eq!(scale.list_dynamic_offsets(), [0]);

  graph.add_compute_pass("head").parameters(&head).record(|context| {
    context.bind(&head);
    context.get_pass().set_pipeline(&head_pipeline);
    context.get_pass().dispatch_workgroups(1, 1, 1);
  });
  graph.add_compute_pass("scale").parameters(&scale).record(|context| {
    context.bind(&scale);
    context.get_pass().set_pipeline(&scale_pipeline);
    context.get_pass().dispatch_workgroups(1, 1, 1);
  });

  let compiled = graph.compile(&GraphCompileOptions::default()).unwrap();
  let mut bindings: GraphBindings<'_> = GraphBindings::new();

  bindings
    .bind_buffer(given, &given_buffer)
    .bind_buffer(state, &state_buffer)
    .bind_buffer(output, &output_buffer);
  queue.submit(
    compiled
      .execute((&device, &queue), &mut runtime, &bindings)
      .unwrap()
      .commands,
  );

  assert_eq!(read_words((&device, &queue), &output_buffer)[4..7], [20, 25, 30]);
}

#[test]
fn numbers_a_binding_as_given_and_the_next_one_past_it() {
  assert_eq!(Surface::list_binding_indices(), [0, 3, 4]);
  assert_eq!(
    Surface::get_layout_entries()
      .iter()
      .map(|entry| entry.binding)
      .collect::<Vec<_>>(),
    [0, 3, 4]
  );
  assert_eq!(
    Surface::get_wgsl_bindings(),
    "@group(2) @binding(0) var scene: texture_2d<f32>;\n\
     @group(2) @binding(3) var foam: texture_2d<f32>;\n\
     @group(2) @binding(4) var waves: texture_2d<f32>;\n"
  );
}

#[test]
fn gathers_a_shared_module_s_bindings_once_each() {
  let mut bindings: ShaderBindings = ShaderBindings::new();

  bindings.add::<Surface>().unwrap().add::<Reflection>().unwrap();

  assert_eq!(
    bindings.to_wgsl(),
    "@group(2) @binding(0) var scene: texture_2d<f32>;\n\
     @group(2) @binding(1) var depth: texture_depth_2d;\n\
     @group(2) @binding(3) var foam: texture_2d<f32>;\n\
     @group(2) @binding(4) var waves: texture_2d<f32>;\n"
  );

  let error: String = bindings.add::<Clashing>().err().expect("a clash").to_string();

  assert!(error.contains("var history"), "{error}");
}

/// A clash refuses the whole struct: its bindings declared before the clash are not added either.
#[test]
fn adds_nothing_of_parameters_that_clash() {
  let mut bindings: ShaderBindings = ShaderBindings::new();

  bindings.add::<Reflection>().unwrap();

  let before: String = bindings.to_wgsl();

  assert!(bindings.add::<ClashingLate>().is_err());
  assert_eq!(bindings.to_wgsl(), before);
}

/// Parameters whose declarations do not number one a binding are refused whole, rather than paired off by position.
#[test]
fn refuses_parameters_declaring_other_than_one_line_a_binding() {
  let mut bindings: ShaderBindings = ShaderBindings::new();
  let error: String = bindings.add::<Undeclared>().err().expect("a miscount").to_string();

  assert!(error.contains("declares 1 WGSL bindings for 2 bindings"), "{error}");
  assert_eq!(bindings.to_wgsl(), "");
}

/// The derive declares one WGSL line a binding, in binding order.
#[test]
fn lists_one_declaration_a_binding() {
  let lines: Vec<String> = ClashingLate::list_wgsl_bindings();

  assert_eq!(ClashingLate::list_binding_indices(), [5, 1]);
  assert_eq!(
    lines,
    [
      "@group(2) @binding(5) var ripples: texture_2d<f32>;",
      "@group(2) @binding(1) var history: texture_2d<f32>;"
    ]
  );
}

#[test]
fn binds_an_acceleration_structure_beyond_the_vertex_stage_with_ray_queries_enabled() {
  let entries: Vec<wgpu::BindGroupLayoutEntry> = Traced::get_layout_entries();

  assert!(matches!(
    entries[0].ty,
    wgpu::BindingType::AccelerationStructure { vertex_return: false }
  ));
  assert_eq!(
    entries[0].visibility,
    wgpu::ShaderStages::FRAGMENT | wgpu::ShaderStages::COMPUTE
  );
  assert_eq!(Traced::list_enables(), ["wgpu_ray_query"]);
  assert_eq!(
    Traced::get_wgsl_bindings(),
    "@group(3) @binding(0) var scene: acceleration_structure;\n\
     @group(3) @binding(1) var<storage, read> records: array<u32>;\n"
  );
}

#[test]
fn binds_an_array_typed_texture_as_a_binding_array() {
  let entries: Vec<wgpu::BindGroupLayoutEntry> = Environment::get_layout_entries();

  assert_eq!(entries[0].count, None);
  assert_eq!(entries[1].count, std::num::NonZeroU32::new(ENVIRONMENT_CUBES as u32));
  assert_eq!(Environment::list_enables(), ["wgpu_binding_array"]);
  assert!(Blur::list_enables().is_empty());
  assert!(
    ShaderBindings::new()
      .add::<Environment>()
      .unwrap()
      .to_wgsl()
      .starts_with("enable wgpu_binding_array;\n@group(3) @binding(0)")
  );
  assert_eq!(
    Environment::get_wgsl_bindings(),
    "@group(3) @binding(0) var sky: texture_cube<f32>;\n\
     @group(3) @binding(1) var cubes: binding_array<texture_cube<f32>, 4>;\n"
  );

  let mut graph: FrameGraph<'_> = FrameGraph::new();
  let mut create = || {
    graph.create_texture(GraphTextureDescriptor::new_2d(
      "cube",
      8,
      8,
      wgpu::TextureFormat::Rgba8Unorm,
    ))
  };
  let sky: GraphTexture = create();
  let cubes: [GraphTexture; ENVIRONMENT_CUBES] = std::array::from_fn(|_| create());
  let environment: Environment = Environment { sky, cubes };
  let accesses: Vec<(GraphTexture, GraphTextureAccess)> = environment.list_texture_accesses();

  assert_eq!(accesses.len(), 1 + ENVIRONMENT_CUBES);
  assert!(
    accesses
      .iter()
      .all(|(_, access)| *access == GraphTextureAccess::Sampled)
  );
  assert_eq!(
    accesses[1..].iter().map(|(texture, _)| *texture).collect::<Vec<_>>(),
    cubes
  );
}

#[test]
fn binds_a_storage_value_as_one_struct() {
  assert_eq!(
    Head::get_wgsl_bindings(),
    "@group(0) @binding(0) var<storage, read> settings: Settings;\n\
     @group(0) @binding(1) var<storage, read_write> state: Settings;\n"
  );

  let mut graph: FrameGraph<'_> = FrameGraph::new();
  let settings = graph.create_buffer(GraphBufferDescriptor::new("settings", 64));
  let state = graph.create_buffer(GraphBufferDescriptor::new("state", 64));
  let head: Head = Head {
    settings: StorageValue::new(settings),
    state: StorageValueMut::new(state),
  };

  assert_eq!(
    head.list_buffer_accesses(),
    [
      (settings, GraphBufferAccess::StorageRead),
      (state, GraphBufferAccess::StorageReadWrite)
    ]
  );
}

/// An included struct's bindings follow the binding before it, each named as the field and its own name joined, and a
/// struct it includes in turn under both; the bindings after it follow on.
#[test]
fn numbers_and_names_an_included_struct_s_bindings_under_its_field() {
  assert_eq!(Cascades::COUNT, 3);
  assert_eq!(Light::COUNT, 4);
  assert_eq!(Lit::list_binding_indices(), [0, 1, 2, 3, 4, 5]);
  assert_eq!(
    Lit::get_wgsl_bindings(),
    "@group(1) @binding(0) var albedo: texture_2d<f32>;\n\
     @group(1) @binding(1) var sun_cascades_near: texture_depth_2d_array;\n\
     @group(1) @binding(2) var sun_cascades_far: texture_depth_2d_array;\n\
     @group(1) @binding(3) var<uniform> sun_cascades_settings: Settings;\n\
     @group(1) @binding(4) var sun_compare: sampler_comparison;\n\
     @group(1) @binding(5) var<storage, read_write> output: array<u32>;\n"
  );
  assert!(matches!(
    Lit::get_layout_entries()[3].ty,
    wgpu::BindingType::Buffer {
      ty: wgpu::BufferBindingType::Uniform,
      has_dynamic_offset: true,
      ..
    }
  ));
}

/// An included struct starts past every binding numbered before it, by hand or not, so one struct taken in twice under
/// two names binds twice without a clash.
#[test]
fn includes_a_struct_past_every_binding_before_it_and_twice_under_two_names() {
  assert_eq!(Twice::list_binding_indices(), [4, 1, 5, 6, 7, 8, 9, 10]);

  let lines: Vec<String> = Twice::list_wgsl_bindings();

  assert_eq!(lines[2], "@group(2) @binding(5) var sun_near: texture_depth_2d_array;");
  assert_eq!(lines[7], "@group(2) @binding(10) var<uniform> moon_settings: Settings;");
  assert!(ShaderBindings::new().add::<Twice>().is_ok());
}

#[test]
fn derives_included_bindings_naga_accepts_in_a_shader() {
  let mut declarations: ShaderDeclarations = ShaderDeclarations::new();

  Lit::declare(&mut declarations);

  let source: String = format!(
    "{}\n{}\n{}",
    declarations.to_wgsl(),
    Lit::get_wgsl_bindings(),
    "@compute @workgroup_size(1) fn main() {
       let near: f32 = textureSampleCompareLevel(sun_cascades_near, sun_compare, vec2<f32>(0.5), 0, 0.5);
       let far: f32 = textureSampleCompareLevel(sun_cascades_far, sun_compare, vec2<f32>(0.5), 1, 0.5);
       let color: vec4<f32> = textureLoad(albedo, vec2<i32>(0), 0);
       output[0] = u32((near + far) * color.x * sun_cascades_settings.factor.x);
     }"
  );
  let module: naga::Module =
    naga::front::wgsl::parse_str(&source).unwrap_or_else(|error| panic!("{}", error.emit_to_string(&source)));

  naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all())
    .validate(&module)
    .unwrap();
}

/// What an included struct accesses and binds comes in its place among the struct's own.
#[test]
fn lists_an_included_struct_s_accesses_and_offsets_in_its_place() {
  let mut graph: FrameGraph<'_> = FrameGraph::new();
  let mut create = |label: &'static str| {
    graph.create_texture(GraphTextureDescriptor::new_2d(
      label,
      8,
      8,
      wgpu::TextureFormat::Depth32Float,
    ))
  };
  let scene: GraphTexture = create("scene");
  let history: GraphTexture = create("history");
  let near: GraphTexture = create("near");
  let far: GraphTexture = create("far");
  let settings = |offset: u32| UniformBinding::<Settings>::new(UploadSlice { offset, size: 16 });
  let twice: Twice = Twice {
    scene,
    history,
    sun: Cascades {
      near,
      far,
      settings: settings(256),
    },
    moon: Cascades {
      near: far,
      far: near,
      settings: settings(512),
    },
  };

  assert_eq!(
    twice
      .list_texture_accesses()
      .into_iter()
      .map(|(texture, _)| texture)
      .collect::<Vec<_>>(),
    [scene, history, near, far, far, near]
  );
  assert_eq!(twice.list_dynamic_offsets(), [256, 512]);
}

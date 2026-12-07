use xrf_renderer_core::{
  FrameGraph, GraphBindings, GraphBufferAccess, GraphCompileOptions, GraphDepthAttachment, GraphRuntime, GraphTexture,
  GraphTextureAccess, GraphTextureDescriptor, PassParameters, PipelineCache, StorageArrayMut,
};

use crate::context::gpu_context::GpuContext;
use crate::feature::weather::water::draw::water_depth_drawn_parameters::WaterDepthDrawnParameters;
use crate::feature::weather::water::indirect::water_indirect_args::WaterIndirectArgs;
use crate::feature::weather::water::indirect::water_indirect_pass::WaterIndirectPass;
use crate::feature::weather::water::water_uniform::WaterUniform;
use crate::frame::targets::view_target_handles::ViewTargetHandles;
use crate::frame::targets::view_target_uses::ViewTargetUses;
use crate::frame::targets::view_targets::ViewTargets;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::shader::shader_library::ShaderLibrary;
use crate::tests::shader::fixtures::get_constant;
use crate::tests::support::test_context::create_test_context;

/// The frame the GPU tests draw: a row of texels a whole number of a copy's row alignment, in the scene's half floats.
const FRAME: (u32, u32) = (32, 8);
const TEXEL_BYTES: u32 = 8;

/// The scene's depth the tests draw their water against, reversed: the nearer, the greater.
const SCENE_DEPTH: f32 = 0.5;

/// What a frame left of the water's indirect arguments and its own copy of the frame before the water.
struct WaterFrameRead {
  args: [u32; 4],
  /// The copy's texels' half floats, four a texel.
  copy: Vec<u16>,
}

/// Distinct half floats in `[1, 2)` for every texel's channels, which a copy cannot mistake for another texel's or the
/// clear.
fn create_scene_texels() -> Vec<u16> {
  (0..FRAME.0 * FRAME.1 * 4)
    .map(|index| 0x3c00 + (index % 0x400) as u16)
    .collect()
}

/// The refractive water's depth pipeline as `fs_water_depth_drawn` marks with it, its surface a full-screen triangle
/// standing at the depth the vertex shader's `water_at` override gives: a test entry in place of the water's own, whose
/// geometry the tests have no level for.
fn create_depth_pipeline(device: &wgpu::Device, layout: &wgpu::BindGroupLayout, water_at: f32) -> wgpu::RenderPipeline {
  let source: String = ShaderLibrary::default().compose("static/water").unwrap()
    + r"
override water_at: f32 = 0.0;

@vertex
fn vs_test_water(@builtin(vertex_index) index: u32) -> WaterVarying {
  let uv: vec2<f32> = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));
  var out: WaterVarying;

  out.clip = vec4<f32>(uv * 2.0 - 1.0, water_at, 1.0);

  return out;
}
";
  let module: wgpu::ShaderModule = device.create_shader_module(wgpu::ShaderModuleDescriptor {
    label: Some("water depth drawn test"),
    source: wgpu::ShaderSource::Wgsl(source.into()),
  });
  let pipeline_layout: wgpu::PipelineLayout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
    label: Some("water depth drawn test"),
    bind_group_layouts: &[None, None, None, Some(layout)],
    immediate_size: 0,
  });

  device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
    label: Some("water depth drawn test"),
    layout: Some(&pipeline_layout),
    vertex: wgpu::VertexState {
      module: &module,
      entry_point: Some("vs_test_water"),
      compilation_options: wgpu::PipelineCompilationOptions {
        constants: &[("water_at", f64::from(water_at))],
        ..Default::default()
      },
      buffers: &[],
    },
    primitive: Default::default(),
    depth_stencil: Some(wgpu::DepthStencilState {
      format: ViewTargets::DEPTH,
      depth_write_enabled: Some(true),
      depth_compare: Some(wgpu::CompareFunction::Greater),
      stencil: Default::default(),
      bias: Default::default(),
    }),
    multisample: Default::default(),
    fragment: Some(wgpu::FragmentState {
      module: &module,
      entry_point: Some("fs_water_depth_drawn"),
      compilation_options: Default::default(),
      targets: &[],
    }),
    multiview_mask: None,
    cache: None,
  })
}

/// A frame of `create_scene_texels` over a scene depth of `SCENE_DEPTH`: its water's arguments reset, the water's depth
/// drawn over that depth as `water_at` (none where not given), marking them as the refractive water's depth pass does,
/// and the frame copied by them. What the arguments and the copy hold after.
fn draw_frame(context: &GpuContext, water_at: Option<f32>) -> WaterFrameRead {
  let (device, queue) = (&context.device, &context.queue);
  let shaders: ShaderLibrary = ShaderLibrary::default();
  let cache: PipelineCache = PipelineCache::new();
  let source: PipelineSource<'_> = PipelineSource {
    cache: &cache,
    device,
    shaders: &shaders,
  };
  let pass: WaterIndirectPass = WaterIndirectPass::new(source).unwrap();
  let layout: wgpu::BindGroupLayout = WaterDepthDrawnParameters::create_layout(device);
  let pipeline: Option<wgpu::RenderPipeline> = water_at.map(|at| create_depth_pipeline(device, &layout, at));
  let targets: ViewTargets = ViewTargets::new(device, FRAME.0, FRAME.1);
  let mut runtime: GraphRuntime = GraphRuntime::new(device, queue);
  let read_buffer = |label: &str, size: u64| -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
      label: Some(label),
      size,
      usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
      mapped_at_creation: false,
    })
  };
  let args_read: wgpu::Buffer = read_buffer("water indirect read", WaterIndirectArgs::BYTES);
  let copy_read: wgpu::Buffer = read_buffer("scene before water read", u64::from(FRAME.0 * FRAME.1 * TEXEL_BYTES));
  let extent: wgpu::Extent3d = wgpu::Extent3d {
    width: FRAME.0,
    height: FRAME.1,
    depth_or_array_layers: 1,
  };
  let row: wgpu::TexelCopyBufferLayout = wgpu::TexelCopyBufferLayout {
    offset: 0,
    bytes_per_row: Some(FRAME.0 * TEXEL_BYTES),
    rows_per_image: Some(FRAME.1),
  };

  queue.write_texture(
    targets.scene.texture().as_image_copy(),
    bytemuck::cast_slice(&create_scene_texels()),
    row,
    extent,
  );

  {
    let mut encoder: wgpu::CommandEncoder = device.create_command_encoder(&Default::default());

    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
      depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
        view: &targets.depth,
        depth_ops: Some(wgpu::Operations {
          load: wgpu::LoadOp::Clear(SCENE_DEPTH),
          store: wgpu::StoreOp::Store,
        }),
        stencil_ops: None,
      }),
      ..Default::default()
    });
    queue.submit([encoder.finish()]);
  }

  {
    let mut graph: FrameGraph<'_> = FrameGraph::new();
    let mut bindings: GraphBindings<'_> = GraphBindings::new();
    let handles: ViewTargetHandles = ViewTargetHandles::import(
      &mut graph,
      &mut bindings,
      &targets,
      ViewTargetUses::default(),
      &targets.light,
    );
    let args: WaterIndirectArgs = pass.add_args(&mut graph);
    let nearest: GraphTexture = graph.create_texture(GraphTextureDescriptor::new_2d(
      "depth with water",
      FRAME.0,
      FRAME.1,
      ViewTargets::DEPTH,
    ));

    if let Some(pipeline) = &pipeline {
      let parameters: WaterDepthDrawnParameters = WaterDepthDrawnParameters {
        water: runtime.push_uniform(&WaterUniform::default()),
        depth_target: handles.depth,
        water_drawn: StorageArrayMut::new(args.buffer),
      };

      graph
        .add_raster_pass("water depth")
        .depth(GraphDepthAttachment::new(nearest, wgpu::LoadOp::Clear(SCENE_DEPTH)))
        .parameters(&parameters)
        .keep()
        .record(move |context| {
          context.bind(&parameters);

          let pass: &mut wgpu::RenderPass<'static> = context.get_pass();

          pass.set_pipeline(pipeline);
          pass.draw(0..3, 0..1);
        });
    }

    let copy: GraphTexture = pass.add_scene_copy(&mut graph, handles, args);
    let (args_read, copy_read) = (&args_read, &copy_read);

    graph
      .add_encoder_pass("water indirect read")
      .buffer(args.buffer, GraphBufferAccess::CopySource)
      .texture(copy, GraphTextureAccess::CopySource)
      .keep()
      .record(move |context| {
        let args: &wgpu::Buffer = context.get_buffer(args.buffer);
        let copy: &wgpu::Texture = context.get_texture(copy).texture;
        let encoder: &mut wgpu::CommandEncoder = context.get_encoder();

        encoder.copy_buffer_to_buffer(args, 0, args_read, 0, WaterIndirectArgs::BYTES);
        encoder.copy_texture_to_buffer(
          copy.as_image_copy(),
          wgpu::TexelCopyBufferInfo {
            buffer: copy_read,
            layout: row,
          },
          extent,
        );
      });

    let commands: Vec<wgpu::CommandBuffer> = graph
      .compile(&GraphCompileOptions::default())
      .unwrap()
      .execute((device, queue), &mut runtime, &bindings)
      .unwrap()
      .commands;

    queue.submit(commands);
  }

  args_read.slice(..).map_async(wgpu::MapMode::Read, |_| ());
  copy_read.slice(..).map_async(wgpu::MapMode::Read, |_| ());
  device.poll(wgpu::PollType::wait_indefinitely()).unwrap();

  let args: Vec<u32> = bytemuck::cast_slice(&args_read.slice(..).get_mapped_range().unwrap()).to_vec();

  WaterFrameRead {
    args: [args[0], args[1], args[2], args[3]],
    copy: bytemuck::cast_slice(&copy_read.slice(..).get_mapped_range().unwrap()).to_vec(),
  }
}

// What WGSL marks of the arguments is where Rust lays a draw's instance count, and a frame starts from the
// full-screen triangle with no instance.
#[test]
fn marks_the_instance_count_rust_lays_out() {
  let library: ShaderLibrary = ShaderLibrary::default();
  let instances: usize = std::mem::offset_of!(wgpu::util::DrawIndirectArgs, instance_count) / size_of::<u32>();

  assert_eq!(
    get_constant(&library, "static/water", "DRAW_INSTANCES") as usize,
    instances
  );
  assert_eq!(
    WaterIndirectArgs::RESET.as_bytes(),
    bytemuck::cast_slice::<u32, u8>(&[WaterIndirectArgs::FULLSCREEN_VERTICES, 0, 0, 0])
  );
  assert_eq!(
    WaterIndirectArgs::BYTES as usize,
    size_of::<wgpu::util::DrawIndirectArgs>()
  );
}

// Water drawn wholly behind the scene, as hidden water whose clusters the cull keeps draws, marks nothing: the copy
// draws no instance and keeps its clear. Water in front of it, or with none drawn at all, marks or leaves the
// arguments so, and where it marks, the copy is the frame's texel for texel.
#[test]
fn draws_the_water_passes_only_where_a_water_fragment_passes_the_scenes_depth() {
  let Some(context) = create_test_context("to mark the water's arguments") else {
    return;
  };
  let scope: wgpu::ErrorScopeGuard = context.device.push_error_scope(wgpu::ErrorFilter::Validation);
  let scene: Vec<u16> = create_scene_texels();
  let unmarked: [u32; 4] = [WaterIndirectArgs::FULLSCREEN_VERTICES, 0, 0, 0];

  for (case, water_at) in [
    ("no water drawn", None),
    ("water behind the scene", Some(SCENE_DEPTH * 0.5)),
    ("water at the scene's depth", Some(SCENE_DEPTH)),
  ] {
    let read: WaterFrameRead = draw_frame(&context, water_at);

    assert_eq!(read.args, unmarked, "{case}");
    assert!(
      read.copy.iter().all(|half| *half == 0),
      "{case}: the copy kept its clear"
    );
  }

  let read: WaterFrameRead = draw_frame(&context, Some(f32::midpoint(SCENE_DEPTH, 1.0)));

  assert_eq!(read.args, [WaterIndirectArgs::FULLSCREEN_VERTICES, 1, 0, 0]);
  assert!(read.copy == scene, "the copy is the frame's");
  assert!(pollster::block_on(scope.pop()).is_none());
}

//! GPU runs of a shader module's functions over cases of two vectors each, for tests that compare WGSL with Rust
//! references.

use wgpu::util::DeviceExt;
use xrf_math::glam::{Vec3, Vec4};
use xrf_renderer_core::BufferInit;

use crate::feature::lighting::shadows::cascades::sun_shadow_maps::SunShadowMaps;
use crate::frame::targets::depth_pyramid::DepthPyramid;
use crate::pass::view::camera_uniform::CameraUniform;
use crate::shader::shader_library::ShaderLibrary;
use crate::tests::support::test_context::create_test_context;
use crate::tests::support::test_cover::create_test_cover;
use crate::tests::support::test_depth_pyramid::TestDepthLevel;

/// Creates the bind group a probe reads beside its cases, for its shader's layout.
type CreateProbeGroup<'a> =
  &'a dyn Fn(&wgpu::Device, &wgpu::Queue, &mut wgpu::CommandEncoder, &wgpu::BindGroupLayout) -> wgpu::BindGroup;

/// Returns a compute entry over the cases: each case's two vectors as `first` and `second`, with the `answer` set by
/// `body` written back over the first. They leave the group's first binding to the camera (`common/camera`).
fn probe(body: &str) -> String {
  format!(
    r#"
struct ProbeCase {{
  first: vec4<f32>,
  second: vec4<f32>,
}}

@group(0) @binding(1) var<storage, read_write> cases: array<ProbeCase>;

@compute @workgroup_size(1)
fn cs_probe(@builtin(global_invocation_id) id: vec3<u32>) {{
  let first: vec4<f32> = cases[id.x].first;
  let second: vec4<f32> = cases[id.x].second;
  var answer: vec3<f32>;

  {body}

  cases[id.x].first = vec4<f32>(answer, 0.0);
}}
"#
  )
}

/// Runs `body` over each case after `module`'s functions (`probe`) and returns the answers, or `None` without a GPU
/// (`create_test_context`). Panics where the probe does not validate.
pub(crate) fn run_gpu_probe(module: &str, body: &str, cases: &[(Vec4, Vec4)]) -> Option<Vec<Vec3>> {
  run(module, "", body, cases, None, None)
}

/// Runs `run_gpu_probe` with `camera` bound, for functions that read it.
pub(crate) fn run_camera_gpu_probe(
  module: &str,
  camera: &CameraUniform,
  body: &str,
  cases: &[(Vec4, Vec4)],
) -> Option<Vec<Vec3>> {
  run(module, "", body, cases, Some(camera), None)
}

/// Runs `run_gpu_probe` with a uniform depth map layer for each of `depths`, bound as `probe_maps` and compared
/// reversed by `probe_compare`: lit where the reference is no nearer.
pub(crate) fn run_mapped_gpu_probe(
  module: &str,
  depths: &[f32],
  body: &str,
  cases: &[(Vec4, Vec4)],
) -> Option<Vec<Vec3>> {
  run(
    module,
    "
@group(1) @binding(0) var probe_maps: texture_depth_2d_array;
@group(1) @binding(1) var probe_compare: sampler_comparison;
",
    body,
    cases,
    None,
    Some(&|device, _, encoder, layout| create_maps(device, encoder, layout, depths)),
  )
}

/// Runs `run_gpu_probe` with a depth pyramid of `levels`, bound as `probe_pyramid`.
pub(crate) fn run_pyramid_gpu_probe(
  module: &str,
  levels: &[TestDepthLevel],
  body: &str,
  cases: &[(Vec4, Vec4)],
) -> Option<Vec<Vec3>> {
  run(
    module,
    "
@group(1) @binding(0) var probe_pyramid: texture_2d<f32>;
",
    body,
    cases,
    None,
    Some(&|device, queue, _, layout| create_pyramid(device, queue, layout, levels)),
  )
}

/// Runs `run_gpu_probe` with a square top-down map of reversed `depth`, bound as `probe_cover`, and its pyramid, bound
/// as `probe_pyramid`.
pub(crate) fn run_cover_gpu_probe(
  module: &str,
  depth: &TestDepthLevel,
  body: &str,
  cases: &[(Vec4, Vec4)],
) -> Option<Vec<Vec3>> {
  run(
    module,
    "
@group(1) @binding(0) var probe_cover: texture_depth_2d;
@group(1) @binding(1) var probe_pyramid: texture_2d<f32>;
",
    body,
    cases,
    None,
    Some(&|device, queue, encoder, layout| create_test_cover(device, queue, encoder, layout, depth)),
  )
}

fn run(
  module: &str,
  declarations: &str,
  body: &str,
  cases: &[(Vec4, Vec4)],
  camera: Option<&CameraUniform>,
  create_group: Option<CreateProbeGroup<'_>>,
) -> Option<Vec<Vec3>> {
  let context = create_test_context(&format!("to run {module}'s functions"))?;
  let (device, queue) = (&context.device, &context.queue);
  let scope: wgpu::ErrorScopeGuard = device.push_error_scope(wgpu::ErrorFilter::Validation);
  let source: String = ShaderLibrary::default().compose(module).unwrap() + declarations + &probe(body);
  let shader: wgpu::ShaderModule = device.create_shader_module(wgpu::ShaderModuleDescriptor {
    label: Some("gpu probe"),
    source: wgpu::ShaderSource::Wgsl(source.into()),
  });
  let pipeline: wgpu::ComputePipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
    label: Some("gpu probe"),
    layout: None,
    module: &shader,
    entry_point: Some("cs_probe"),
    compilation_options: Default::default(),
    cache: None,
  });
  let data: Vec<Vec4> = cases.iter().flat_map(|(first, second)| [*first, *second]).collect();
  let bytes: u64 = size_of_val(data.as_slice()) as u64;
  let buffer: wgpu::Buffer = device.create_buffer(&wgpu::BufferDescriptor {
    label: Some("gpu probe cases"),
    size: bytes,
    usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC,
    mapped_at_creation: false,
  });
  let readback: wgpu::Buffer = device.create_buffer(&wgpu::BufferDescriptor {
    label: Some("gpu probe readback"),
    size: bytes,
    usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
    mapped_at_creation: false,
  });

  queue.write_buffer(&buffer, 0, bytemuck::cast_slice(&data));

  let camera: Option<wgpu::Buffer> = camera.map(|camera| {
    BufferInit::create(
      device,
      &wgpu::util::BufferInitDescriptor {
        label: Some("gpu probe camera"),
        contents: bytemuck::bytes_of(camera),
        usage: wgpu::BufferUsages::UNIFORM,
      },
    )
  });
  let entries: Vec<wgpu::BindGroupEntry<'_>> = camera
    .iter()
    .map(|camera| (0, camera))
    .chain([(1, &buffer)])
    .map(|(binding, buffer)| wgpu::BindGroupEntry {
      binding,
      resource: buffer.as_entire_binding(),
    })
    .collect();
  let group: wgpu::BindGroup = device.create_bind_group(&wgpu::BindGroupDescriptor {
    label: Some("gpu probe"),
    layout: &pipeline.get_bind_group_layout(0),
    entries: &entries,
  });
  let mut encoder: wgpu::CommandEncoder = device.create_command_encoder(&Default::default());
  let read: Option<wgpu::BindGroup> =
    create_group.map(|create| create(device, queue, &mut encoder, &pipeline.get_bind_group_layout(1)));

  {
    let mut pass: wgpu::ComputePass<'_> = encoder.begin_compute_pass(&Default::default());

    pass.set_pipeline(&pipeline);
    pass.set_bind_group(0, &group, &[]);

    if let Some(read) = &read {
      pass.set_bind_group(1, read, &[]);
    }

    pass.dispatch_workgroups(cases.len() as u32, 1, 1);
  }

  encoder.copy_buffer_to_buffer(&buffer, 0, &readback, 0, bytes);
  queue.submit([encoder.finish()]);
  readback.slice(..).map_async(wgpu::MapMode::Read, |_| ());
  device.poll(wgpu::PollType::wait_indefinitely()).unwrap();

  let answers: Vec<Vec4> = bytemuck::cast_slice(&readback.slice(..).get_mapped_range().unwrap()).to_vec();

  if let Some(error) = pollster::block_on(scope.pop()) {
    panic!("The {module} probe does not validate: {error}");
  }

  Some(answers.chunks(2).map(|case| case[0].truncate()).collect())
}

/// Creates a depth map with a layer cleared to each of `depths`, and its comparison sampler, bound as in `layout`.
fn create_maps(
  device: &wgpu::Device,
  encoder: &mut wgpu::CommandEncoder,
  layout: &wgpu::BindGroupLayout,
  depths: &[f32],
) -> wgpu::BindGroup {
  let maps: SunShadowMaps = SunShadowMaps::new_static(device, 8, depths.len() as u32);

  for (layer, depth) in maps.layers.iter().zip(depths) {
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
      label: Some("gpu probe map"),
      depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
        view: layer,
        depth_ops: Some(wgpu::Operations {
          load: wgpu::LoadOp::Clear(*depth),
          store: wgpu::StoreOp::Store,
        }),
        stencil_ops: None,
      }),
      ..Default::default()
    });
  }

  let sampler: wgpu::Sampler = device.create_sampler(&wgpu::SamplerDescriptor {
    compare: Some(wgpu::CompareFunction::GreaterEqual),
    ..Default::default()
  });

  device.create_bind_group(&wgpu::BindGroupDescriptor {
    label: Some("gpu probe maps"),
    layout,
    entries: &[
      wgpu::BindGroupEntry {
        binding: 0,
        resource: wgpu::BindingResource::TextureView(&maps.view),
      },
      wgpu::BindGroupEntry {
        binding: 1,
        resource: wgpu::BindingResource::Sampler(&sampler),
      },
    ],
  })
}

/// Creates a depth pyramid of `levels`, bound as in `layout`.
fn create_pyramid(
  device: &wgpu::Device,
  queue: &wgpu::Queue,
  layout: &wgpu::BindGroupLayout,
  levels: &[TestDepthLevel],
) -> wgpu::BindGroup {
  let (width, height): (u32, u32) = levels[0].size;
  let texels: Vec<f32> = levels.iter().flat_map(|level| level.texels.iter().copied()).collect();
  let texture: wgpu::Texture = device.create_texture_with_data(
    queue,
    &wgpu::TextureDescriptor {
      label: Some("gpu probe pyramid"),
      size: wgpu::Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
      },
      mip_level_count: levels.len() as u32,
      sample_count: 1,
      dimension: wgpu::TextureDimension::D2,
      format: DepthPyramid::FORMAT,
      usage: wgpu::TextureUsages::TEXTURE_BINDING,
      view_formats: &[],
      texture_binding_view_dimension: None,
    },
    wgpu::util::TextureDataOrder::MipMajor,
    bytemuck::cast_slice(&texels),
  );

  device.create_bind_group(&wgpu::BindGroupDescriptor {
    label: Some("gpu probe pyramid"),
    layout,
    entries: &[wgpu::BindGroupEntry {
      binding: 0,
      resource: wgpu::BindingResource::TextureView(&texture.create_view(&Default::default())),
    }],
  })
}

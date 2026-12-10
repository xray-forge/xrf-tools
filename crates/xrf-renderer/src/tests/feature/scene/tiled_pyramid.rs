//! The tiled depth pyramids against a reference reduced on the CPU a level at a time, texel for texel.

use crate::feature::scene::pyramid::depth_pyramid_pass::DepthPyramidPass;
use crate::feature::scene::pyramid::pyramid_reduction::PyramidReduction;
use crate::frame::targets::depth_pyramid::DepthPyramid;
use crate::shader::shader_library::ShaderLibrary;
use crate::tests::support::test_context::create_test_context;

/// A depth of every texel its own value, never none, and where `HAS_SKY` a share of them the sky's none, drawn as a
/// fullscreen triangle. A farthest-depth pyramid's is sky-free: a level of the sky's zeros would read as one nothing
/// wrote.
const DEPTH_FILL: &str = r#"
override HAS_SKY: bool = true;

@vertex
fn vs_fill(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {
  let corner: vec2<f32> = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));

  return vec4<f32>(corner * 2.0 - 1.0, 0.0, 1.0);
}

struct FillOut {
  @builtin(frag_depth) depth: f32,
}

@fragment
fn fs_fill(@builtin(position) position: vec4<f32>) -> FillOut {
  let at: vec2<u32> = vec2<u32>(position.xy);
  var hash: u32 = at.x * 73856093u ^ at.y * 19349663u;

  hash = (hash ^ (hash >> 13u)) * 1274126177u;

  let depth: f32 = select(f32((hash & 0xffffu) + 1u) / 65537.0, 0.0, HAS_SKY && (hash >> 24u) < 40u);

  return FillOut(depth);
}
"#;

/// Counts the texels of every level the two pyramids differ at.
const COMPARE: &str = r#"
@group(0) @binding(0) var first: texture_2d<f32>;
@group(0) @binding(1) var second: texture_2d<f32>;
@group(0) @binding(2) var<storage, read_write> differing: atomic<u32>;

@compute @workgroup_size(8, 8)
fn cs_compare(@builtin(global_invocation_id) id: vec3<u32>) {
  for (var level: u32 = 0u; level < textureNumLevels(first); level++) {
    let size: vec2<u32> = textureDimensions(first, level);

    if (all(id.xy < size) && textureLoad(first, id.xy, level).x != textureLoad(second, id.xy, level).x) {
      atomicAdd(&differing, 1u);
    }
  }
}
"#;

/// A level of the reference, row by row.
struct ReferenceLevel {
  size: (u32, u32),
  texels: Vec<f32>,
}

impl ReferenceLevel {
  fn get(&self, (x, y): (u32, u32)) -> f32 {
    self.texels[(y * self.size.0 + x) as usize]
  }
}

/// `reduction`'s pyramid of `depth`, reduced as a level-at-a-time reduction reads it: the first level over the depth
/// texels each texel covers, then each texel of a level over the two by two under it clamped to the level below, and for
/// the nearest over the third row or column the last takes where the level below is odd.
fn reduce_reference(
  depth: &ReferenceLevel,
  pyramid: &DepthPyramid,
  reduction: PyramidReduction,
) -> Vec<ReferenceLevel> {
  let is_nearest: bool = reduction == PyramidReduction::Nearest;
  let combine = |first: f32, second: f32| {
    if is_nearest {
      first.max(second)
    } else {
      first.min(second)
    }
  };
  let start: f32 = if is_nearest { 0.0 } else { 1.0 };
  let (depth_width, depth_height): (u32, u32) = depth.size;
  let mut levels: Vec<ReferenceLevel> = Vec::new();

  for level in 0..pyramid.levels {
    let size: (u32, u32) = pyramid.get_level_size(level);
    let texels: Vec<f32> = (0..size.1)
      .flat_map(|y| (0..size.0).map(move |x| (x, y)))
      .map(|(x, y)| match levels.last() {
        None => {
          let columns = (x * depth_width / size.0)..((x + 1) * depth_width).div_ceil(size.0).min(depth_width);
          let rows = (y * depth_height / size.1)..((y + 1) * depth_height).div_ceil(size.1).min(depth_height);

          rows
            .flat_map(|row| columns.clone().map(move |column| (column, row)))
            .fold(start, |reduced, at| combine(reduced, depth.get(at)))
        }
        Some(below) => {
          let (below_width, below_height): (u32, u32) = below.size;
          let extra = |at: u32, extent: u32, below_extent: u32| {
            u32::from(is_nearest && below_extent % 2 == 1 && at == extent - 1)
          };
          let (extra_x, extra_y): (u32, u32) = (extra(x, size.0, below_width), extra(y, size.1, below_height));

          (0..=1 + extra_y)
            .flat_map(|dy| (0..=1 + extra_x).map(move |dx| (dx, dy)))
            .map(|(dx, dy)| ((x * 2 + dx).min(below_width - 1), (y * 2 + dy).min(below_height - 1)))
            .fold(start, |reduced, at| combine(reduced, below.get(at)))
        }
      })
      .collect();

    levels.push(ReferenceLevel { size, texels });
  }

  levels
}

fn create_compute(
  device: &wgpu::Device,
  source: &str,
  entry: &str,
  constants: &[(&str, f64)],
) -> wgpu::ComputePipeline {
  let module: wgpu::ShaderModule = device.create_shader_module(wgpu::ShaderModuleDescriptor {
    label: Some(entry),
    source: wgpu::ShaderSource::Wgsl(source.into()),
  });

  device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
    label: Some(entry),
    layout: None,
    module: &module,
    entry_point: Some(entry),
    compilation_options: wgpu::PipelineCompilationOptions {
      constants,
      ..Default::default()
    },
    cache: None,
  })
}

fn bind(
  device: &wgpu::Device,
  pipeline: &wgpu::ComputePipeline,
  entries: &[(u32, wgpu::BindingResource<'_>)],
) -> wgpu::BindGroup {
  device.create_bind_group(&wgpu::BindGroupDescriptor {
    label: None,
    layout: &pipeline.get_bind_group_layout(0),
    entries: &entries
      .iter()
      .map(|(binding, resource)| wgpu::BindGroupEntry {
        binding: *binding,
        resource: resource.clone(),
      })
      .collect::<Vec<_>>(),
  })
}

fn dispatch(
  encoder: &mut wgpu::CommandEncoder,
  pipeline: &wgpu::ComputePipeline,
  group: &wgpu::BindGroup,
  size: (u32, u32),
) {
  let mut pass: wgpu::ComputePass<'_> = encoder.begin_compute_pass(&Default::default());

  pass.set_pipeline(pipeline);
  pass.set_bind_group(0, group, &[]);
  pass.dispatch_workgroups(size.0, size.1, 1);
}

fn create_texture(
  device: &wgpu::Device,
  label: &str,
  (width, height): (u32, u32),
  levels: u32,
  format: wgpu::TextureFormat,
  usage: wgpu::TextureUsages,
) -> wgpu::Texture {
  device.create_texture(&wgpu::TextureDescriptor {
    label: Some(label),
    size: wgpu::Extent3d {
      width,
      height,
      depth_or_array_layers: 1,
    },
    mip_level_count: levels,
    sample_count: 1,
    dimension: wgpu::TextureDimension::D2,
    format,
    usage,
    view_formats: &[],
    texture_binding_view_dimension: None,
  })
}

/// Draws a depth of `size` for `reduction` and reads it back.
fn draw_depth(
  (device, queue): (&wgpu::Device, &wgpu::Queue),
  depth: &wgpu::Texture,
  size: (u32, u32),
  reduction: PyramidReduction,
) -> ReferenceLevel {
  let fill_module: wgpu::ShaderModule = device.create_shader_module(wgpu::ShaderModuleDescriptor {
    label: Some("tiled pyramid depth fill"),
    source: wgpu::ShaderSource::Wgsl(DEPTH_FILL.into()),
  });
  let fill: wgpu::RenderPipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
    label: Some("tiled pyramid depth fill"),
    layout: None,
    vertex: wgpu::VertexState {
      module: &fill_module,
      entry_point: Some("vs_fill"),
      compilation_options: Default::default(),
      buffers: &[],
    },
    primitive: Default::default(),
    depth_stencil: Some(wgpu::DepthStencilState {
      format: wgpu::TextureFormat::Depth32Float,
      depth_write_enabled: Some(true),
      depth_compare: Some(wgpu::CompareFunction::Always),
      stencil: Default::default(),
      bias: Default::default(),
    }),
    multisample: Default::default(),
    fragment: Some(wgpu::FragmentState {
      module: &fill_module,
      entry_point: Some("fs_fill"),
      compilation_options: wgpu::PipelineCompilationOptions {
        constants: &[("HAS_SKY", f64::from(u8::from(reduction == PyramidReduction::Nearest)))],
        ..Default::default()
      },
      targets: &[],
    }),
    multiview_mask: None,
    cache: None,
  });
  let row_bytes: u32 = (size.0 * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
  let readback: wgpu::Buffer = device.create_buffer(&wgpu::BufferDescriptor {
    label: Some("tiled pyramid depth readback"),
    size: u64::from(row_bytes * size.1),
    usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
    mapped_at_creation: false,
  });
  let mut encoder: wgpu::CommandEncoder = device.create_command_encoder(&Default::default());

  {
    let mut pass: wgpu::RenderPass<'_> = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
      label: Some("tiled pyramid depth fill"),
      color_attachments: &[],
      depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
        view: &depth.create_view(&Default::default()),
        depth_ops: Some(wgpu::Operations {
          load: wgpu::LoadOp::Clear(0.0),
          store: wgpu::StoreOp::Store,
        }),
        stencil_ops: None,
      }),
      ..Default::default()
    });

    pass.set_pipeline(&fill);
    pass.draw(0..3, 0..1);
  }

  encoder.copy_texture_to_buffer(
    wgpu::TexelCopyTextureInfo {
      texture: depth,
      mip_level: 0,
      origin: wgpu::Origin3d::ZERO,
      aspect: wgpu::TextureAspect::DepthOnly,
    },
    wgpu::TexelCopyBufferInfo {
      buffer: &readback,
      layout: wgpu::TexelCopyBufferLayout {
        offset: 0,
        bytes_per_row: Some(row_bytes),
        rows_per_image: Some(size.1),
      },
    },
    depth.size(),
  );
  queue.submit([encoder.finish()]);
  readback.slice(..).map_async(wgpu::MapMode::Read, |_| ());
  device.poll(wgpu::PollType::wait_indefinitely()).unwrap();

  let rows: Vec<f32> = bytemuck::cast_slice(&readback.slice(..).get_mapped_range().unwrap()).to_vec();
  let texels: Vec<f32> = rows
    .chunks((row_bytes / 4) as usize)
    .flat_map(|row| row[..size.0 as usize].iter().copied())
    .collect();

  ReferenceLevel { size, texels }
}

/// Reduces a depth of `size` to `reduction`'s pyramid tiled as the pass dispatches it; answers the texels it differs
/// from the reference at, none without a GPU to run on.
fn count_differing(size: (u32, u32), reduction: PyramidReduction) -> Option<u32> {
  let context = create_test_context("to reduce a depth pyramid")?;
  let (device, queue) = (&context.device, &context.queue);
  let scope: wgpu::ErrorScopeGuard = device.push_error_scope(wgpu::ErrorFilter::Validation);
  let depth: wgpu::Texture = create_texture(
    device,
    "tiled pyramid depth",
    size,
    1,
    wgpu::TextureFormat::Depth32Float,
    wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_SRC,
  );
  let drawn: ReferenceLevel = draw_depth((device, queue), &depth, size, reduction);
  let tiled: DepthPyramid = match reduction {
    PyramidReduction::Farthest => DepthPyramid::new(device, size.0, size.1),
    PyramidReduction::Nearest => DepthPyramid::new_nearest(device, size.0, size.1, DepthPyramid::RAY_LEVELS),
  };
  let reference: wgpu::Texture = create_texture(
    device,
    "tiled pyramid reference",
    (tiled.width, tiled.height),
    tiled.levels,
    DepthPyramid::FORMAT,
    wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
  );

  for (level, texels) in reduce_reference(&drawn, &tiled, reduction).iter().enumerate() {
    queue.write_texture(
      wgpu::TexelCopyTextureInfo {
        texture: &reference,
        mip_level: level as u32,
        origin: wgpu::Origin3d::ZERO,
        aspect: wgpu::TextureAspect::All,
      },
      bytemuck::cast_slice(&texels.texels),
      wgpu::TexelCopyBufferLayout {
        offset: 0,
        bytes_per_row: Some(texels.size.0 * 4),
        rows_per_image: Some(texels.size.1),
      },
      wgpu::Extent3d {
        width: texels.size.0,
        height: texels.size.1,
        depth_or_array_layers: 1,
      },
    );
  }

  let source: String = ShaderLibrary::default().compose("frame/pyramid").unwrap();
  let constants: [(&str, f64); 1] = [(
    "IS_NEAREST_REDUCTION",
    f64::from(u8::from(reduction == PyramidReduction::Nearest)),
  )];
  let from_depth: wgpu::ComputePipeline = create_compute(device, &source, "cs_reduce_depth_tiles", &constants);
  let from_level: wgpu::ComputePipeline = create_compute(device, &source, "cs_reduce_level_tiles", &constants);
  let compare: wgpu::ComputePipeline = create_compute(device, COMPARE, "cs_compare", &[]);
  let unused: wgpu::TextureView = create_texture(
    device,
    "tiled pyramid unused level",
    (1, 1),
    1,
    DepthPyramid::FORMAT,
    wgpu::TextureUsages::STORAGE_BINDING,
  )
  .create_view(&Default::default());
  let level = |index: u32| tiled.level_views.get(index as usize).unwrap_or(&unused);
  let tile_last: u32 = DepthPyramidPass::TILE_LEVELS - 1;
  let differing: wgpu::Buffer = device.create_buffer(&wgpu::BufferDescriptor {
    label: Some("tiled pyramid differing"),
    size: 4,
    usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
    mapped_at_creation: false,
  });
  let readback: wgpu::Buffer = device.create_buffer(&wgpu::BufferDescriptor {
    label: Some("tiled pyramid readback"),
    size: 4,
    usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
    mapped_at_creation: false,
  });
  let mut encoder: wgpu::CommandEncoder = device.create_command_encoder(&Default::default());
  let depth_view: wgpu::TextureView = depth.create_view(&Default::default());
  let mut entries: Vec<(u32, wgpu::BindingResource<'_>)> = vec![(0, wgpu::BindingResource::TextureView(&depth_view))];

  entries.extend((0..=tile_last).map(|slot| (5 + slot, wgpu::BindingResource::TextureView(level(slot)))));
  dispatch(
    &mut encoder,
    &from_depth,
    &bind(device, &from_depth, &entries),
    tiled.get_level_size(tile_last),
  );

  for base in DepthPyramidPass::get_level_dispatches(tiled.levels) {
    let mut entries: Vec<(u32, wgpu::BindingResource<'_>)> = vec![(1, wgpu::BindingResource::TextureView(level(base)))];

    entries.extend((1..=tile_last).map(|slot| (5 + slot, wgpu::BindingResource::TextureView(level(base + slot)))));
    dispatch(
      &mut encoder,
      &from_level,
      &bind(device, &from_level, &entries),
      tiled.get_level_size(base + tile_last),
    );
  }

  let reference_view: wgpu::TextureView = reference.create_view(&Default::default());
  let checked: wgpu::BindGroup = bind(
    device,
    &compare,
    &[
      (0, wgpu::BindingResource::TextureView(&reference_view)),
      (1, wgpu::BindingResource::TextureView(&tiled.view)),
      (2, differing.as_entire_binding()),
    ],
  );

  dispatch(
    &mut encoder,
    &compare,
    &checked,
    (size.0.div_ceil(8), size.1.div_ceil(8)),
  );
  encoder.copy_buffer_to_buffer(&differing, 0, &readback, 0, 4);
  queue.submit([encoder.finish()]);
  readback.slice(..).map_async(wgpu::MapMode::Read, |_| ());
  device.poll(wgpu::PollType::wait_indefinitely()).unwrap();

  let count: u32 = bytemuck::cast_slice::<u8, u32>(&readback.slice(..).get_mapped_range().unwrap())[0];

  if let Some(error) = pollster::block_on(scope.pop()) {
    panic!("The {reduction:?} pyramid's reduction does not validate: {error}");
  }

  Some(count)
}

/// Every level of the nearest-depth pyramid is the reference's, texel for texel: over a drawn size, a tile's own, odd
/// sizes whose last texels take a third row or column at several levels, strips too thin for the top levels to halve,
/// and a viewport too small for a whole tile.
#[test]
fn the_tiled_nearest_pyramid_matches_the_reference() {
  for size in [
    (3840, 2160),
    (64, 64),
    (197, 131),
    (1283, 723),
    (640, 40),
    (70, 1000),
    (20, 12),
  ] {
    let Some(differing) = count_differing(size, PyramidReduction::Nearest) else {
      return;
    };

    assert_eq!(differing, 0, "texels differing at {size:?}");
  }
}

/// Every level of the farthest-depth pyramid is the reference's: over 4K's 2048 square in two dispatches, 1080p's 1024,
/// an ultrawide's 2048 by 1024, a tile's own size in one, strips that reach a texel one way levels before the other, an
/// 8192-wide strip in three, and viewports too small for a whole tile.
#[test]
fn the_tiled_farthest_pyramid_matches_the_reference() {
  for size in [
    (3840, 2160),
    (1920, 1080),
    (3440, 1440),
    (100, 70),
    (7000, 300),
    (130, 4000),
    (8192, 40),
    (20, 12),
    (1, 1),
  ] {
    let Some(differing) = count_differing(size, PyramidReduction::Farthest) else {
      return;
    };

    assert_eq!(differing, 0, "texels differing at {size:?}");
  }
}

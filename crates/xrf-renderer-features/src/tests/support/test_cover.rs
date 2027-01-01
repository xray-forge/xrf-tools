use wgpu::util::DeviceExt;

use crate::feature::scene::pyramid::cover_pyramid::CoverPyramid;
use crate::tests::support::test_depth_pyramid::TestDepthLevel;

/// Copies the picture bound to it into a depth target.
const DEPTH_COPY: &str = r#"
@group(0) @binding(0) var picture: texture_2d<f32>;

@vertex
fn vs_copy(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {
  return vec4<f32>(vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u)) * 2.0 - 1.0, 0.0, 1.0);
}

@fragment
fn fs_copy(@builtin(position) position: vec4<f32>) -> @builtin(frag_depth) f32 {
  return textureLoad(picture, vec2<u32>(position.xy), 0).x;
}
"#;

/// Creates a top-down map of `depth` and its pyramid of the lowest and highest depths, bound as in `layout`. A depth
/// texture takes no upload, so the depth is drawn into it.
pub(crate) fn create_test_cover(
  device: &wgpu::Device,
  queue: &wgpu::Queue,
  encoder: &mut wgpu::CommandEncoder,
  layout: &wgpu::BindGroupLayout,
  depth: &TestDepthLevel,
) -> wgpu::BindGroup {
  let side: u32 = depth.size.0;
  let upload = |format: wgpu::TextureFormat, side: u32, levels: u32, texels: &[f32]| {
    device
      .create_texture_with_data(
        queue,
        &wgpu::TextureDescriptor {
          label: Some("gpu probe cover upload"),
          size: wgpu::Extent3d {
            width: side,
            height: side,
            depth_or_array_layers: 1,
          },
          mip_level_count: levels,
          sample_count: 1,
          dimension: wgpu::TextureDimension::D2,
          format,
          usage: wgpu::TextureUsages::TEXTURE_BINDING,
          view_formats: &[],
          texture_binding_view_dimension: None,
        },
        wgpu::util::TextureDataOrder::MipMajor,
        bytemuck::cast_slice(texels),
      )
      .create_view(&Default::default())
  };

  let mut ranges: Vec<Vec<[f32; 2]>> = vec![depth.texels.iter().map(|depth| [*depth; 2]).collect()];
  let mut width: usize = side as usize;

  while width > 1 {
    let below: &Vec<[f32; 2]> = ranges.last().unwrap();
    let half: usize = width / 2;
    let level: Vec<[f32; 2]> = (0..half * half)
      .map(|index| {
        let first: usize = index / half * 2 * width + index % half * 2;

        [first, first + 1, first + width, first + width + 1]
          .iter()
          .fold([1.0, 0.0], |[lowest, highest]: [f32; 2], at| {
            [lowest.min(below[*at][0]), highest.max(below[*at][1])]
          })
      })
      .collect();

    ranges.push(level);
    width = half;
  }

  let levels: u32 = ranges.len() as u32 - 1;
  let pyramid: Vec<f32> = ranges[1..].iter().flatten().flatten().copied().collect();
  let pyramid: wgpu::TextureView = upload(CoverPyramid::FORMAT, side / 2, levels, &pyramid);
  let picture: wgpu::TextureView = upload(wgpu::TextureFormat::R32Float, side, 1, &depth.texels);
  let cover: wgpu::TextureView = device
    .create_texture(&wgpu::TextureDescriptor {
      label: Some("gpu probe cover"),
      size: wgpu::Extent3d {
        width: side,
        height: side,
        depth_or_array_layers: 1,
      },
      mip_level_count: 1,
      sample_count: 1,
      dimension: wgpu::TextureDimension::D2,
      format: wgpu::TextureFormat::Depth32Float,
      usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::RENDER_ATTACHMENT,
      view_formats: &[],
      texture_binding_view_dimension: None,
    })
    .create_view(&Default::default());
  let module: wgpu::ShaderModule = device.create_shader_module(wgpu::ShaderModuleDescriptor {
    label: Some("gpu probe cover copy"),
    source: wgpu::ShaderSource::Wgsl(DEPTH_COPY.into()),
  });
  let pipeline: wgpu::RenderPipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
    label: Some("gpu probe cover copy"),
    layout: None,
    vertex: wgpu::VertexState {
      module: &module,
      entry_point: Some("vs_copy"),
      compilation_options: Default::default(),
      buffers: &[],
    },
    fragment: Some(wgpu::FragmentState {
      module: &module,
      entry_point: Some("fs_copy"),
      compilation_options: Default::default(),
      targets: &[],
    }),
    primitive: Default::default(),
    depth_stencil: Some(wgpu::DepthStencilState {
      format: wgpu::TextureFormat::Depth32Float,
      depth_write_enabled: Some(true),
      depth_compare: Some(wgpu::CompareFunction::Always),
      stencil: Default::default(),
      bias: Default::default(),
    }),
    multisample: Default::default(),
    multiview_mask: None,
    cache: None,
  });
  let copied: wgpu::BindGroup = device.create_bind_group(&wgpu::BindGroupDescriptor {
    label: Some("gpu probe cover copy"),
    layout: &pipeline.get_bind_group_layout(0),
    entries: &[wgpu::BindGroupEntry {
      binding: 0,
      resource: wgpu::BindingResource::TextureView(&picture),
    }],
  });

  {
    let mut pass: wgpu::RenderPass<'_> = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
      label: Some("gpu probe cover copy"),
      depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
        view: &cover,
        depth_ops: Some(wgpu::Operations {
          load: wgpu::LoadOp::Clear(0.0),
          store: wgpu::StoreOp::Store,
        }),
        stencil_ops: None,
      }),
      ..Default::default()
    });

    pass.set_pipeline(&pipeline);
    pass.set_bind_group(0, &copied, &[]);
    pass.draw(0..3, 0..1);
  }

  device.create_bind_group(&wgpu::BindGroupDescriptor {
    label: Some("gpu probe cover"),
    layout,
    entries: &[
      wgpu::BindGroupEntry {
        binding: 0,
        resource: wgpu::BindingResource::TextureView(&cover),
      },
      wgpu::BindGroupEntry {
        binding: 1,
        resource: wgpu::BindingResource::TextureView(&pyramid),
      },
    ],
  })
}

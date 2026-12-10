use std::collections::BTreeMap;

use wgpu::util::{BufferInitDescriptor, DeviceExt};

use crate::gpu::gpu_pass_timer::GpuPassTimer;
use crate::gpu::shipped_binding::ShippedBinding;
use crate::gpu::shipped_shader::ShippedShader;

/// The bind groups of a shipped shader and their layouts, over what a bench fills by the names the shader binds it
/// under; a name the bench gives nothing is bound to zeroes, a texel of nothing or a linear sampler.
pub(crate) struct ShippedBindings {
  pub layouts: Vec<wgpu::BindGroupLayout>,
  pub groups: Vec<wgpu::BindGroup>,
}

impl ShippedBindings {
  /// Bytes of zeroes standing for a buffer the bench does not fill.
  const UNFILLED: usize = 4096;

  /// Every group `code` declares, seen by `visibility`, its buffers and its pictures the bench's by name.
  pub(crate) fn new(
    timer: &GpuPassTimer,
    code: &str,
    visibility: wgpu::ShaderStages,
    buffers: &BTreeMap<&'static str, wgpu::Buffer>,
    pictures: &BTreeMap<&'static str, wgpu::TextureView>,
  ) -> Self {
    let device: &wgpu::Device = &timer.device;
    let nothing: wgpu::TextureView = Self::create_texel(device, wgpu::TextureFormat::Rgba8Unorm);
    let far: wgpu::TextureView = Self::create_texel(device, wgpu::TextureFormat::Depth32Float);
    let sampler: wgpu::Sampler = device.create_sampler(&wgpu::SamplerDescriptor {
      label: Some("linear"),
      address_mode_u: wgpu::AddressMode::Repeat,
      address_mode_v: wgpu::AddressMode::Repeat,
      mag_filter: wgpu::FilterMode::Linear,
      min_filter: wgpu::FilterMode::Linear,
      ..Default::default()
    });
    let (layouts, groups) = ShippedShader::declare_groups(code)
      .iter()
      .map(|group: &BTreeMap<u32, ShippedBinding>| {
        let layout: wgpu::BindGroupLayout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
          label: Some("shipped"),
          entries: &group
            .iter()
            .map(|(binding, declared)| wgpu::BindGroupLayoutEntry {
              binding: *binding,
              visibility,
              ty: declared.ty,
              count: declared.count,
            })
            .collect::<Vec<wgpu::BindGroupLayoutEntry>>(),
        });
        // One a name: what a shader writes may be bound under no other.
        let unfilled: Vec<wgpu::Buffer> = group
          .iter()
          .map(|_| Self::create_buffer(timer, "unfilled", &[0; Self::UNFILLED]))
          .collect();
        let views: Vec<[&wgpu::TextureView; 1]> = group
          .values()
          .map(|declared| {
            let is_depth: bool = matches!(
              declared.ty,
              wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Depth,
                ..
              }
            );

            [pictures
              .get(declared.name.as_str())
              .unwrap_or(if is_depth { &far } else { &nothing })]
          })
          .collect();
        let bound: wgpu::BindGroup = device.create_bind_group(&wgpu::BindGroupDescriptor {
          label: Some("shipped"),
          layout: &layout,
          entries: &group
            .iter()
            .zip(views.iter().zip(&unfilled))
            .map(|((binding, declared), (views, unfilled))| wgpu::BindGroupEntry {
              binding: *binding,
              resource: match declared.ty {
                wgpu::BindingType::Texture { .. } if declared.count.is_some() => {
                  wgpu::BindingResource::TextureViewArray(views)
                }
                wgpu::BindingType::Texture { .. } => wgpu::BindingResource::TextureView(views[0]),
                wgpu::BindingType::Sampler(_) => wgpu::BindingResource::Sampler(&sampler),
                _ => buffers
                  .get(declared.name.as_str())
                  .unwrap_or(unfilled)
                  .as_entire_binding(),
              },
            })
            .collect::<Vec<wgpu::BindGroupEntry<'_>>>(),
        });

        (layout, bound)
      })
      .unzip();

    Self { layouts, groups }
  }

  /// The layouts as a pipeline's description takes them.
  pub(crate) fn list_layouts(&self) -> Vec<Option<&wgpu::BindGroupLayout>> {
    self.layouts.iter().map(Some).collect()
  }

  /// A buffer a shader binds either way, holding `contents`.
  pub(crate) fn create_buffer(timer: &GpuPassTimer, label: &str, contents: &[u8]) -> wgpu::Buffer {
    timer.device.create_buffer_init(&BufferInitDescriptor {
      label: Some(label),
      contents,
      usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_SRC,
    })
  }

  /// A picture `side` texels a side of one grey channel and an alpha, `shade` answering a texel's two by its place.
  pub(crate) fn create_picture(
    timer: &GpuPassTimer,
    side: u32,
    shade: impl Fn(u32, u32) -> [u8; 2],
  ) -> wgpu::TextureView {
    let texels: Vec<[u8; 4]> = (0..side * side)
      .map(|texel| {
        let [grey, alpha] = shade(texel % side, texel / side);

        [grey, grey, grey, alpha]
      })
      .collect();

    timer
      .device
      .create_texture_with_data(
        &timer.queue,
        &wgpu::TextureDescriptor {
          label: Some("bench picture"),
          size: wgpu::Extent3d {
            width: side,
            height: side,
            depth_or_array_layers: 1,
          },
          mip_level_count: 1,
          sample_count: 1,
          dimension: wgpu::TextureDimension::D2,
          format: wgpu::TextureFormat::Rgba8Unorm,
          usage: wgpu::TextureUsages::TEXTURE_BINDING,
          texture_binding_view_dimension: None,
          view_formats: &[],
        },
        wgpu::util::TextureDataOrder::LayerMajor,
        bytemuck::cast_slice(&texels),
      )
      .create_view(&wgpu::TextureViewDescriptor::default())
  }

  /// One texel of `format` holding zeroes.
  fn create_texel(device: &wgpu::Device, format: wgpu::TextureFormat) -> wgpu::TextureView {
    device
      .create_texture(&wgpu::TextureDescriptor {
        label: Some("nothing"),
        size: wgpu::Extent3d::default(),
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING,
        texture_binding_view_dimension: None,
        view_formats: &[],
      })
      .create_view(&wgpu::TextureViewDescriptor::default())
  }
}

use wgpu::util::{BufferInitDescriptor, DeviceExt};
use xrf_collections::BTreeMap;
use xrf_renderer_core::BufferInit;

use crate::gpu::gpu_pass_timer::GpuPassTimer;
use crate::gpu::shipped_binding::ShippedBinding;
use crate::gpu::shipped_shader::ShippedShader;

/// Bind groups of a shipped shader and their layouts, over the resources a bench gives by their shader names.
///
/// A name without a resource is bound to zeroes, an empty texel, a linear sampler or the shadow maps' comparison
/// sampler. A texture the shader writes must be given.
pub(crate) struct ShippedBindings {
  pub layouts: Vec<wgpu::BindGroupLayout>,
  pub groups: Vec<wgpu::BindGroup>,
}

impl ShippedBindings {
  /// Bytes of zeroes bound for a buffer the bench does not fill.
  const UNFILLED: usize = 4096;

  /// Creates every group `code` declares, visible to `visibility`, with the bench's buffers and textures by name.
  pub(crate) fn new(
    timer: &GpuPassTimer,
    code: &str,
    visibility: wgpu::ShaderStages,
    buffers: &BTreeMap<&'static str, wgpu::Buffer>,
    pictures: &BTreeMap<&'static str, wgpu::TextureView>,
  ) -> Self {
    let device: &wgpu::Device = &timer.device;
    let sampler: wgpu::Sampler = device.create_sampler(&wgpu::SamplerDescriptor {
      label: Some("linear"),
      address_mode_u: wgpu::AddressMode::Repeat,
      address_mode_v: wgpu::AddressMode::Repeat,
      mag_filter: wgpu::FilterMode::Linear,
      min_filter: wgpu::FilterMode::Linear,
      ..Default::default()
    });
    let compare: wgpu::Sampler = device.create_sampler(&wgpu::SamplerDescriptor {
      label: Some("compare"),
      compare: Some(wgpu::CompareFunction::GreaterEqual),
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
        // One buffer per name, since a buffer the shader writes may not be bound twice.
        let unfilled: Vec<wgpu::Buffer> = group
          .iter()
          .map(|_| Self::create_buffer(timer, "unfilled", &[0; Self::UNFILLED]))
          .collect();
        let nothing: Vec<wgpu::TextureView> = group
          .values()
          .map(|declared| Self::create_texel(device, declared.ty))
          .collect();
        let views: Vec<[&wgpu::TextureView; 1]> = group
          .values()
          .zip(&nothing)
          .map(|(declared, nothing)| [pictures.get(declared.name.as_str()).unwrap_or(nothing)])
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
                wgpu::BindingType::Texture { .. } | wgpu::BindingType::StorageTexture { .. } => {
                  wgpu::BindingResource::TextureView(views[0])
                }
                wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison) => {
                  wgpu::BindingResource::Sampler(&compare)
                }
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

  /// Returns the layouts in the form a pipeline descriptor takes.
  pub(crate) fn list_layouts(&self) -> Vec<Option<&wgpu::BindGroupLayout>> {
    self.layouts.iter().map(Some).collect()
  }

  /// Binds every group for the pass's following draws.
  pub(crate) fn bind(&self, pass: &mut wgpu::RenderPass<'_>) {
    for (index, group) in self.groups.iter().enumerate() {
      pass.set_bind_group(index as u32, group, &[]);
    }
  }

  /// Creates a buffer that holds `contents` and can be bound as uniform or storage.
  pub(crate) fn create_buffer(timer: &GpuPassTimer, label: &str, contents: &[u8]) -> wgpu::Buffer {
    BufferInit::create(
      &timer.device,
      &BufferInitDescriptor {
        label: Some(label),
        contents,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_SRC,
      },
    )
  }

  /// Creates a texture of `width` by `height` texels with a grey channel and an alpha, both returned by `shade` for a
  /// texel's position.
  pub(crate) fn create_picture(
    timer: &GpuPassTimer,
    [width, height]: [u32; 2],
    shade: impl Fn(u32, u32) -> [u8; 2],
  ) -> wgpu::TextureView {
    let texels: Vec<[u8; 4]> = (0..width * height)
      .map(|texel| {
        let [grey, alpha] = shade(texel % width, texel / width);

        [grey, grey, grey, alpha]
      })
      .collect();

    Self::create_texels(timer, [width, height], wgpu::TextureFormat::Rgba8Unorm, &texels)
  }

  /// Creates a texture of `width` by `height` texels that holds `texels`, encoded in its `format`.
  pub(crate) fn create_texels<T: bytemuck::Pod>(
    timer: &GpuPassTimer,
    [width, height]: [u32; 2],
    format: wgpu::TextureFormat,
    texels: &[T],
  ) -> wgpu::TextureView {
    timer
      .device
      .create_texture_with_data(
        &timer.queue,
        &wgpu::TextureDescriptor {
          label: Some("bench picture"),
          size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
          },
          mip_level_count: 1,
          sample_count: 1,
          dimension: wgpu::TextureDimension::D2,
          format,
          usage: wgpu::TextureUsages::TEXTURE_BINDING,
          texture_binding_view_dimension: None,
          view_formats: &[],
        },
        wgpu::util::TextureDataOrder::LayerMajor,
        bytemuck::cast_slice(texels),
      )
      .create_view(&wgpu::TextureViewDescriptor::default())
  }

  /// Creates a zeroed texel for the binding type `ty`, a colour one when that is no texture.
  fn create_texel(device: &wgpu::Device, ty: wgpu::BindingType) -> wgpu::TextureView {
    let (sample_type, view_dimension): (wgpu::TextureSampleType, wgpu::TextureViewDimension) = match ty {
      wgpu::BindingType::Texture {
        sample_type,
        view_dimension,
        ..
      } => (sample_type, view_dimension),
      _ => (
        wgpu::TextureSampleType::Float { filterable: true },
        wgpu::TextureViewDimension::D2,
      ),
    };

    device
      .create_texture(&wgpu::TextureDescriptor {
        label: Some("nothing"),
        size: wgpu::Extent3d {
          depth_or_array_layers: if view_dimension == wgpu::TextureViewDimension::Cube {
            6
          } else {
            1
          },
          ..Default::default()
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: view_dimension.compatible_texture_dimension(),
        format: if sample_type == wgpu::TextureSampleType::Depth {
          wgpu::TextureFormat::Depth32Float
        } else {
          wgpu::TextureFormat::Rgba8Unorm
        },
        usage: wgpu::TextureUsages::TEXTURE_BINDING,
        texture_binding_view_dimension: None,
        view_formats: &[],
      })
      .create_view(&wgpu::TextureViewDescriptor {
        dimension: Some(view_dimension),
        ..Default::default()
      })
  }
}

use xrf_renderer_contract::RenderTextureFiltering;

use crate::scene::texture::texture_cache::texture_binding_source::TextureBindingSource;

/// Bindless array bound with the sampler of one filtering.
pub(super) struct TextureBinding {
  filtering: RenderTextureFiltering,
  sampler: wgpu::Sampler,
  bind_group: wgpu::BindGroup,
}

impl TextureBinding {
  pub(super) fn new(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    source: &TextureBindingSource<'_>,
    filtering: RenderTextureFiltering,
  ) -> Self {
    let sampler: wgpu::Sampler = Self::create_sampler(device, filtering);

    Self {
      filtering,
      bind_group: Self::create_bind_group(device, layout, &sampler, source),
      sampler,
    }
  }

  pub(super) fn get_filtering(&self) -> RenderTextureFiltering {
    self.filtering
  }

  pub(super) fn get_bind_group(&self) -> &wgpu::BindGroup {
    &self.bind_group
  }

  /// Binds the array again after some of its slots changed.
  pub(super) fn rebind(
    &mut self,
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    source: &TextureBindingSource<'_>,
  ) {
    self.bind_group = Self::create_bind_group(device, layout, &self.sampler, source);
  }

  /// Creates the engine's sampler for level surfaces: trilinear, repeating, and anisotropic up to `filtering`.
  fn create_sampler(device: &wgpu::Device, filtering: RenderTextureFiltering) -> wgpu::Sampler {
    device.create_sampler(&wgpu::SamplerDescriptor {
      label: Some("textures"),
      address_mode_u: wgpu::AddressMode::Repeat,
      address_mode_v: wgpu::AddressMode::Repeat,
      address_mode_w: wgpu::AddressMode::Repeat,
      mag_filter: wgpu::FilterMode::Linear,
      min_filter: wgpu::FilterMode::Linear,
      mipmap_filter: wgpu::MipmapFilterMode::Linear,
      anisotropy_clamp: filtering.get_anisotropy(),
      ..Default::default()
    })
  }

  /// Creates the bind group of every slot allocated so far.
  fn create_bind_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    sampler: &wgpu::Sampler,
    source: &TextureBindingSource<'_>,
  ) -> wgpu::BindGroup {
    // Only the allocated slots, since the array is partially bound and every bound view is tracked by each pass.
    let bound: Vec<&wgpu::TextureView> = source.slots.iter().map(|slot| &slot.view).collect();

    device.create_bind_group(&wgpu::BindGroupDescriptor {
      label: Some("textures"),
      layout,
      entries: &[
        wgpu::BindGroupEntry {
          binding: 0,
          resource: wgpu::BindingResource::TextureViewArray(&bound),
        },
        wgpu::BindGroupEntry {
          binding: 1,
          resource: wgpu::BindingResource::Sampler(sampler),
        },
        wgpu::BindGroupEntry {
          binding: 2,
          resource: source.sizes.as_entire_binding(),
        },
      ],
    })
  }
}

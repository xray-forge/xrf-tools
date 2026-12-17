use xrf_renderer_contract::RenderTextureFiltering;

use crate::scene::texture::texture_cache::texture_slot::TextureSlot;

/// The bindless array bound with the sampler of one filtering.
pub(super) struct TextureBinding {
  filtering: RenderTextureFiltering,
  sampler: wgpu::Sampler,
  bind_group: wgpu::BindGroup,
}

impl TextureBinding {
  pub(super) fn new(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    slots: &[TextureSlot],
    filtering: RenderTextureFiltering,
  ) -> Self {
    let sampler: wgpu::Sampler = Self::create_sampler(device, filtering);

    Self {
      filtering,
      bind_group: Self::create_bind_group(device, layout, &sampler, slots),
      sampler,
    }
  }

  pub(super) fn get_filtering(&self) -> RenderTextureFiltering {
    self.filtering
  }

  pub(super) fn get_bind_group(&self) -> &wgpu::BindGroup {
    &self.bind_group
  }

  /// Binds the array again, as some of its `slots` show something else.
  pub(super) fn rebind(&mut self, device: &wgpu::Device, layout: &wgpu::BindGroupLayout, slots: &[TextureSlot]) {
    self.bind_group = Self::create_bind_group(device, layout, &self.sampler, slots);
  }

  /// Trilinear, anisotropic as far as `filtering` goes, repeating, as the engine samples a level's surfaces.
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

  /// Binds every slot, the ones never filled to the missing texture, since an array is bound whole.
  fn create_bind_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    sampler: &wgpu::Sampler,
    slots: &[TextureSlot],
  ) -> wgpu::BindGroup {
    // Only the slots asked for: the array is partially bound, and every view bound is tracked by each pass binding it.
    let bound: Vec<&wgpu::TextureView> = slots.iter().map(|slot| &slot.view).collect();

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
      ],
    })
  }
}

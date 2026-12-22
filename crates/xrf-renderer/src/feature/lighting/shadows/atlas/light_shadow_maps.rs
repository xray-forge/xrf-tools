/// The depth atlases the local lights' faces are drawn into, each face the same square of every one. The atlas the lights
/// read stands from the start; the others once a light first needs them, and then as long as it, since lights needing
/// them come into reach and leave it as the eye moves and an atlas made anew costs over a millisecond.
pub(crate) struct LightShadowMaps {
  pub atlas: wgpu::TextureView,
  /// What stands still of the faces something sways in, which each of their draws starts from.
  pub statics: Option<wgpu::TextureView>,
  /// The drawable kinds' casters, which take a share of a light that the lookup weighs, as an atlas holds depth alone.
  pub translucents: Option<wgpu::TextureView>,
}

impl LightShadowMaps {
  /// The atlas the lights read, `size` texels a side, and no other yet.
  pub(crate) fn new(device: &wgpu::Device, size: u32) -> Self {
    Self {
      atlas: Self::create_atlas(device, "light shadow atlas", size),
      statics: None,
      translucents: None,
    }
  }

  /// A texel of nothing, bound in the place of an atlas not held.
  pub(crate) fn create_none(device: &wgpu::Device) -> wgpu::TextureView {
    Self::create_atlas(device, "light shadow atlas none", 1)
  }

  /// Makes the static atlas where a light sways (`is_swaying`) and the translucent where one casts any drawable kind
  /// (`is_casting`), each once.
  pub(crate) fn reserve(&mut self, device: &wgpu::Device, is_swaying: bool, is_casting: bool) {
    let size: u32 = self.atlas.texture().width();

    if is_swaying && self.statics.is_none() {
      self.statics = Some(Self::create_atlas(device, "light shadow static atlas", size));
    }

    if is_casting && self.translucents.is_none() {
      self.translucents = Some(Self::create_atlas(device, "light shadow translucent atlas", size));
    }
  }

  fn create_atlas(device: &wgpu::Device, label: &'static str, size: u32) -> wgpu::TextureView {
    device
      .create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
          width: size,
          height: size,
          depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth32Float,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
        texture_binding_view_dimension: None,
      })
      .create_view(&Default::default())
  }
}

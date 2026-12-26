/// Depth atlases of the local lights' faces; a face has the same square in every one.
///
/// The static and translucent atlases are created once the scene holds casters for them, even with no light in reach.
/// Creating one when a light comes into reach would cost that frame over a millisecond.
pub(crate) struct LightShadowMaps {
  pub atlas: wgpu::TextureView,
  /// Still casters of the faces something sways in, which their draws start from.
  pub statics: Option<wgpu::TextureView>,
  /// Drawable kinds' casters, kept apart because they take only a share of the light and an atlas holds depth alone.
  pub translucents: Option<wgpu::TextureView>,
}

impl LightShadowMaps {
  /// Creates the atlas the lights read, `size` texels a side, and no other.
  pub(crate) fn new(device: &wgpu::Device, size: u32) -> Self {
    Self {
      atlas: Self::create_atlas(device, "light shadow atlas", size),
      statics: None,
      translucents: None,
    }
  }

  /// Creates the empty texel bound in place of a missing atlas.
  pub(crate) fn create_none(device: &wgpu::Device) -> wgpu::TextureView {
    Self::create_atlas(device, "light shadow atlas none", 1)
  }

  /// Creates the static atlas when anything in the scene sways and the translucent one when it has a drawable kind to
  /// cast, each once.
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

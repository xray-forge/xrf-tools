use crate::contract::feature::lighting::render_shadow_settings::{
  RENDER_MAX_SHADOW_CASCADES, RENDER_NEAR_SHADOW_CASCADES, RenderShadowSettings,
};
use crate::feature::lighting::shadows::cascades::shadow_map_array::ShadowMapArray;

/// The sun's cascades' maps of one kind: the maps the sun samples, the static layers, which hold what stands still and
/// are copied into them, or the kept layers. The near cascades' layers are one array and the far cascades' another,
/// each at its own size; a layer is numbered across both, every near cascade's below every far one's.
pub(crate) struct SunShadowMaps {
  pub near: ShadowMapArray,
  /// The far cascades' layers, where any are made.
  pub far: Option<ShadowMapArray>,
}

impl SunShadowMaps {
  pub(crate) const FORMAT: wgpu::TextureFormat = ShadowMapArray::FORMAT;

  /// The maps the sun samples, which a static layer is copied into, a layer a cascade there can be, at the sizes
  /// `settings` ask for.
  pub(crate) fn new(device: &wgpu::Device, settings: &RenderShadowSettings) -> Self {
    Self::create(
      device,
      settings,
      RENDER_MAX_SHADOW_CASCADES as u32,
      ["sun shadow maps", "sun far shadow maps"],
      wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
    )
  }

  /// `layers` static layers, copied into the maps, or a band of them restored by a draw.
  pub(crate) fn new_static(device: &wgpu::Device, settings: &RenderShadowSettings, layers: u32) -> Self {
    Self::create(
      device,
      settings,
      layers,
      ["sun static shadow maps", "sun far static shadow maps"],
      wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC | wgpu::TextureUsages::TEXTURE_BINDING,
    )
  }

  /// `layers` layers the trees are drawn into over a static layer's copy, kept between their draws and copied into the
  /// maps.
  pub(crate) fn new_kept(device: &wgpu::Device, settings: &RenderShadowSettings, layers: u32) -> Self {
    Self::create(
      device,
      settings,
      layers,
      ["sun kept shadow maps", "sun far kept shadow maps"],
      wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC | wgpu::TextureUsages::COPY_DST,
    )
  }

  /// Whether these maps are the sizes `settings` ask for, as far as `device` makes them.
  pub(crate) fn is_sized_for(&self, device: &wgpu::Device, settings: &RenderShadowSettings) -> bool {
    self.near.is_sized(device, settings.resolution)
      && self
        .far
        .as_ref()
        .is_none_or(|far| far.is_sized(device, settings.far_resolution))
  }

  /// Layers made in both arrays.
  pub(crate) fn get_layer_count(&self) -> usize {
    self.near.layers.len() + self.far.as_ref().map_or(0, |far| far.layers.len())
  }

  /// The array holding `layer`, numbered across both, and the layer it is there; none for a far layer none is made for.
  pub(crate) fn locate(&self, layer: u32) -> Option<(&ShadowMapArray, u32)> {
    match layer.checked_sub(RENDER_NEAR_SHADOW_CASCADES as u32) {
      None => Some((&self.near, layer)),
      Some(far) => self.far.as_ref().map(|maps| (maps, far)),
    }
  }

  fn create(
    device: &wgpu::Device,
    settings: &RenderShadowSettings,
    layers: u32,
    [near_label, far_label]: [&'static str; 2],
    usage: wgpu::TextureUsages,
  ) -> Self {
    let near: u32 = layers.clamp(1, RENDER_NEAR_SHADOW_CASCADES as u32);
    let far: u32 = layers.saturating_sub(RENDER_NEAR_SHADOW_CASCADES as u32);

    Self {
      near: ShadowMapArray::new(device, settings.resolution, near, near_label, usage),
      far: (far > 0).then(|| ShadowMapArray::new(device, settings.far_resolution, far, far_label, usage)),
    }
  }
}

use xrf_renderer_contract::RENDER_MAX_SHADOW_CASCADES;

/// The sun's cascades' maps: one layer a cascade there can be, each a square of reversed depth seen from the sun. The
/// maps the sun samples, with the cascades' foliage layers and the nearest ones' translucent layers past them, or the
/// static layers, which hold what stands still and are copied into them.
pub(crate) struct SunShadowMaps {
  pub resolution: u32,
  /// Every layer, as the sun samples them.
  pub view: wgpu::TextureView,
  /// Each layer alone, as its cascade draws into it.
  pub layers: Vec<wgpu::TextureView>,
}

impl SunShadowMaps {
  pub(crate) const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

  /// The foliage layer of the nearest cascade, the next cascades' after it: the trees' leaves drawn alone, whenever and
  /// at the fit its cascade's map draws its trees, so the map itself holds only what hides the sun whole.
  pub(crate) const FOLIAGE_FROM: u32 = RENDER_MAX_SHADOW_CASCADES as u32;

  /// The translucent layer of the nearest cascade, the next cascades' after it: what takes a share of the sun drawn
  /// alone every frame, at the fit its cascade's map holds.
  pub(crate) const TRANSLUCENT_FROM: u32 = Self::FOLIAGE_FROM + RENDER_MAX_SHADOW_CASCADES as u32;

  /// The maps the sun samples, which a static layer is copied into, with a foliage layer for each cascade and a
  /// translucent one for each of the nearest `translucents`.
  pub(crate) fn new(device: &wgpu::Device, resolution: u32, translucents: u32) -> Self {
    Self::create(
      device,
      resolution,
      Self::TRANSLUCENT_FROM + translucents,
      "sun shadow maps",
      wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
    )
  }

  /// How many of the nearest cascades have a translucent layer, of the maps the sun samples.
  pub(crate) fn get_translucent_count(&self) -> u32 {
    self.layers.len() as u32 - Self::TRANSLUCENT_FROM
  }

  /// `layers` static layers, copied into the maps, or a band of them restored by a draw.
  pub(crate) fn new_static(device: &wgpu::Device, resolution: u32, layers: u32) -> Self {
    Self::create(
      device,
      resolution,
      layers,
      "sun static shadow maps",
      wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC | wgpu::TextureUsages::TEXTURE_BINDING,
    )
  }

  /// `layers` layers the trees are drawn into over a static layer's copy, kept between their draws and copied into the
  /// maps.
  pub(crate) fn new_kept(device: &wgpu::Device, resolution: u32, layers: u32) -> Self {
    Self::create(
      device,
      resolution,
      layers,
      "sun kept shadow maps",
      wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC | wgpu::TextureUsages::COPY_DST,
    )
  }

  fn create(
    device: &wgpu::Device,
    resolution: u32,
    layers: u32,
    label: &'static str,
    usage: wgpu::TextureUsages,
  ) -> Self {
    let resolution: u32 = resolution.clamp(1, device.limits().max_texture_dimension_2d);
    let texture: wgpu::Texture = device.create_texture(&wgpu::TextureDescriptor {
      label: Some(label),
      size: wgpu::Extent3d {
        width: resolution,
        height: resolution,
        depth_or_array_layers: layers,
      },
      mip_level_count: 1,
      sample_count: 1,
      dimension: wgpu::TextureDimension::D2,
      format: Self::FORMAT,
      usage,
      view_formats: &[],
      texture_binding_view_dimension: None,
    });
    let views: Vec<wgpu::TextureView> = (0..layers)
      .map(|layer| {
        texture.create_view(&wgpu::TextureViewDescriptor {
          dimension: Some(wgpu::TextureViewDimension::D2),
          base_array_layer: layer,
          array_layer_count: Some(1),
          ..Default::default()
        })
      })
      .collect();

    Self {
      resolution,
      view: texture.create_view(&wgpu::TextureViewDescriptor {
        dimension: Some(wgpu::TextureViewDimension::D2Array),
        ..Default::default()
      }),
      layers: views,
    }
  }
}

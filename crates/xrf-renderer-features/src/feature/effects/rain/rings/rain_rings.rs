/// Rings the refractive drops leave where they land, seen from overhead over the tile their columns repeat over.
///
/// Each texel holds the tilt the rings give the water in renderer `x` and `z` and that tilt's square. The levels are
/// reduced so that distant water reads them filtered.
pub(crate) struct RainRings {
  /// Side of its first level, in texels.
  pub size: u32,
  /// View of every level, for the water and the puddles.
  pub view: wgpu::TextureView,
  /// View of each level alone, for drawing the first and reducing it into the rest.
  pub level_views: Vec<wgpu::TextureView>,
}

impl RainRings {
  pub(crate) const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

  /// Widest a texel of the first level may be, 0.02 metres, so a ring's waves span a few of them, and the most texels
  /// across.
  const TEXEL: f32 = 0.02;
  const MOST: u32 = 1536;

  /// Side in texels of a reduction workgroup's block, which divides the first level (`frame/rain_rings.wgsl`).
  pub(crate) const BLOCK: u32 = 16;

  /// Number of levels: the first and the four that one dispatch reduces it into (`frame/rain_rings.wgsl`).
  pub(crate) const LEVELS: u32 = 5;

  /// Returns the side in texels of the first level for a tile `tile` metres across.
  pub(crate) fn get_size(tile: f32) -> u32 {
    let blocks: u32 = (tile / Self::TEXEL / Self::BLOCK as f32).ceil() as u32;

    (blocks * Self::BLOCK).clamp(Self::BLOCK << Self::LEVELS, Self::MOST)
  }

  /// Creates the rings of a tile `size` texels across (`get_size`).
  pub(crate) fn new(device: &wgpu::Device, size: u32) -> Self {
    let texture: wgpu::Texture = device.create_texture(&wgpu::TextureDescriptor {
      label: Some("rain rings"),
      size: wgpu::Extent3d {
        width: size,
        height: size,
        depth_or_array_layers: 1,
      },
      mip_level_count: Self::LEVELS,
      sample_count: 1,
      dimension: wgpu::TextureDimension::D2,
      format: Self::FORMAT,
      usage: wgpu::TextureUsages::RENDER_ATTACHMENT
        | wgpu::TextureUsages::STORAGE_BINDING
        | wgpu::TextureUsages::TEXTURE_BINDING,
      view_formats: &[],
      texture_binding_view_dimension: None,
    });
    let level_views: Vec<wgpu::TextureView> = (0..Self::LEVELS)
      .map(|level| {
        texture.create_view(&wgpu::TextureViewDescriptor {
          base_mip_level: level,
          mip_level_count: Some(1),
          ..Default::default()
        })
      })
      .collect();

    Self {
      size,
      view: texture.create_view(&Default::default()),
      level_views,
    }
  }
}

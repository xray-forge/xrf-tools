use crate::feature::lighting::shadows::cascades::sun_shadow_maps::SunShadowMaps;
use crate::feature::weather::wet::puddles::level_surface::LevelSurface;

/// The level's surface where none is made: no lowest heights, no puddles and no water, a texel each.
pub(crate) struct DrySurface {
  pub lowest: wgpu::TextureView,
  pub puddles: wgpu::TextureView,
  pub water: wgpu::TextureView,
}

impl DrySurface {
  pub(crate) fn new(device: &wgpu::Device) -> Self {
    let texel = |label: &str, format: wgpu::TextureFormat| -> wgpu::TextureView {
      device
        .create_texture(&wgpu::TextureDescriptor {
          label: Some(label),
          size: wgpu::Extent3d::default(),
          mip_level_count: 1,
          sample_count: 1,
          dimension: wgpu::TextureDimension::D2,
          format,
          usage: wgpu::TextureUsages::TEXTURE_BINDING,
          view_formats: &[],
          texture_binding_view_dimension: None,
        })
        .create_view(&Default::default())
    };

    Self {
      lowest: texel("level surface lowest none", LevelSurface::HEIGHT_FORMAT),
      puddles: texel("puddles none", LevelSurface::SITES_FORMAT),
      water: texel("level water none", SunShadowMaps::FORMAT),
    }
  }
}

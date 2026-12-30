use xrf_renderer_contract::RENDER_MAX_SHADOW_CASCADES;

use crate::feature::lighting::lights::lights_pass::LightsPass;
use crate::feature::lighting::shadows::cascades::sun_shadow_maps::SunShadowMaps;

/// Empty textures bound where the frame draws no texture for a pass to read, one per kind of binding.
///
/// Colours are half floats, which any pass that reads floats accepts. A pass that needs another value, such as full
/// light where no shadow is drawn, keeps its own texel (`create_texel`).
pub(crate) struct FallbackTextures {
  /// Colour with every channel zero, also held by the frame graph (`ViewTargetHandles::nothing`).
  pub color: wgpu::TextureView,
  pub color_cube: wgpu::TextureView,
  /// Colour layers, as many as the lights' visibility has, in floats and then in integers.
  pub color_array: wgpu::TextureView,
  pub uint_array: wgpu::TextureView,
  /// Depth at the far plane (reversed, so zero), then the same with a layer for each sun cascade.
  pub depth: wgpu::TextureView,
  pub depth_array: wgpu::TextureView,
}

impl FallbackTextures {
  const COLOR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

  pub(crate) fn new(device: &wgpu::Device) -> Self {
    // wgpu clears a new texture to zero.
    let create = |format: wgpu::TextureFormat, layers: u32, dimension: wgpu::TextureViewDimension| {
      device
        .create_texture(&wgpu::TextureDescriptor {
          label: Some("nothing"),
          size: wgpu::Extent3d {
            width: 1,
            height: 1,
            depth_or_array_layers: layers,
          },
          mip_level_count: 1,
          sample_count: 1,
          dimension: dimension.compatible_texture_dimension(),
          format,
          usage: wgpu::TextureUsages::TEXTURE_BINDING,
          view_formats: &[],
          texture_binding_view_dimension: None,
        })
        .create_view(&wgpu::TextureViewDescriptor {
          label: Some("nothing"),
          dimension: Some(dimension),
          ..Default::default()
        })
    };

    Self {
      color: create(Self::COLOR, 1, wgpu::TextureViewDimension::D2),
      color_cube: create(Self::COLOR, 6, wgpu::TextureViewDimension::Cube),
      color_array: create(
        Self::COLOR,
        LightsPass::VISIBILITY_LAYERS,
        wgpu::TextureViewDimension::D2Array,
      ),
      uint_array: create(LightsPass::CONTACT_FORMAT, 1, wgpu::TextureViewDimension::D2Array),
      depth: create(SunShadowMaps::FORMAT, 1, wgpu::TextureViewDimension::D2),
      depth_array: create(
        SunShadowMaps::FORMAT,
        RENDER_MAX_SHADOW_CASCADES as u32,
        wgpu::TextureViewDimension::D2Array,
      ),
    }
  }
}

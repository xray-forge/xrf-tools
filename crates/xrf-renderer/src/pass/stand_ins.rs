use xrf_renderer_contract::RENDER_MAX_SHADOW_CASCADES;

use crate::feature::lighting::lights::lights_pass::LightsPass;
use crate::feature::lighting::shadows::cascades::sun_shadow_maps::SunShadowMaps;

/// What a pass binds where the frame draws no texture for it to read: a texel of nothing, one for each kind of binding,
/// shared by every pass. A colour's is half floats, which any pass reading floats takes whatever the texture's own
/// format.
///
/// A pass reading something other than nothing there, as all of the light where no shadow is drawn, keeps a texel of
/// its own (`create_texel`).
pub(crate) struct StandIns {
  /// A colour, every channel zero: the frame's graph holds it too (`ViewTargetHandles::nothing`).
  pub flat: wgpu::TextureView,
  pub cube: wgpu::TextureView,
  pub volume: wgpu::TextureView,
  /// Layers of a colour, as many as the lights' visibility holds; and one of whole numbers, as its passes count them.
  pub layers: wgpu::TextureView,
  pub whole_layers: wgpu::TextureView,
  /// A depth as far as it goes, reversed, so nothing is behind it; and a layer of it for each of the sun's cascades.
  pub depth: wgpu::TextureView,
  pub depth_layers: wgpu::TextureView,
}

impl StandIns {
  const COLOR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

  pub(crate) fn new(device: &wgpu::Device) -> Self {
    // A texture's texels start at nothing.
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
      flat: create(Self::COLOR, 1, wgpu::TextureViewDimension::D2),
      cube: create(Self::COLOR, 6, wgpu::TextureViewDimension::Cube),
      volume: create(Self::COLOR, 1, wgpu::TextureViewDimension::D3),
      layers: create(
        Self::COLOR,
        LightsPass::VISIBILITY_LAYERS,
        wgpu::TextureViewDimension::D2Array,
      ),
      whole_layers: create(LightsPass::CONTACT_FORMAT, 1, wgpu::TextureViewDimension::D2Array),
      depth: create(SunShadowMaps::FORMAT, 1, wgpu::TextureViewDimension::D2),
      depth_layers: create(
        SunShadowMaps::FORMAT,
        RENDER_MAX_SHADOW_CASCADES as u32,
        wgpu::TextureViewDimension::D2Array,
      ),
    }
  }
}

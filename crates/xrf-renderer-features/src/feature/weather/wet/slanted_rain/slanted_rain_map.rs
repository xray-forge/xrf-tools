use xrf_renderer_core::{GraphDeclaration, GraphTexture};

use crate::feature::view::record::view_record::ViewRecord;
use crate::feature::weather::wet::slanted_rain::slanted_rain_parameters::SlantedRainParameters;
use crate::feature::weather::wet::slanted_rain::slanted_rain_pass::SlantedRainPass;

/// Shares of the slanted rain that reach the ground and the space just over it under a high cover, over the rain shadow
/// map's square.
///
/// A texel holds the ground's height, then the shares at three heights from it up. The search for open sky is thus made
/// once a texel when a map it reads is drawn, and not at every pixel of every frame.
pub(crate) struct SlantedRainMap {
  view: wgpu::TextureView,
}

impl SlantedRainMap {
  pub(crate) const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
  /// Side in texels: half the rain shadow map's, 56 cm a texel at the default wet reach.
  pub(crate) const SIZE: u32 = 1024;

  pub(crate) fn new(device: &wgpu::Device) -> Self {
    Self {
      view: device
        .create_texture(&wgpu::TextureDescriptor {
          label: Some("slanted rain"),
          size: wgpu::Extent3d {
            width: Self::SIZE,
            height: Self::SIZE,
            depth_or_array_layers: 1,
          },
          mip_level_count: 1,
          sample_count: 1,
          dimension: wgpu::TextureDimension::D2,
          format: Self::FORMAT,
          usage: wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::TEXTURE_BINDING,
          view_formats: &[],
          texture_binding_view_dimension: None,
        })
        .create_view(&Default::default()),
    }
  }

  /// Returns the map in the frame's graph.
  pub(crate) fn import<'a>(
    &'a self,
    GraphDeclaration { graph, bindings, .. }: GraphDeclaration<'_, 'a>,
  ) -> GraphTexture {
    bindings.import_view(graph, "slanted rain", &self.view)
  }

  /// Declares the search over the whole map, which `parameters` writes.
  pub(crate) fn add_pass<'a>(
    GraphDeclaration { graph, .. }: GraphDeclaration<'_, 'a>,
    ViewRecord { passes, .. }: ViewRecord<'a>,
    parameters: SlantedRainParameters,
  ) {
    let pass: &'a SlantedRainPass = &passes.weather.slanted_rain;

    graph
      .add_compute_pass("slanted rain")
      .parameters(&parameters)
      .record(move |context| pass.record(context, Self::SIZE, &parameters));
  }
}

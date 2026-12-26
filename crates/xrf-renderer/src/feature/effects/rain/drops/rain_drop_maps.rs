use xrf_error::XrfError;

use crate::asset::render_assets::RenderAssets;
use crate::scene::texture::decoded_texture::DecodedTexture;

/// Maps of the refractive drops from the renderer's assets (`rain/`), uploaded once: a streak's drops and the splash,
/// each with the screen offset it bends the view by and its cover.
pub(crate) struct RainDropMaps {
  pub drop: wgpu::TextureView,
  pub splash: wgpu::TextureView,
}

impl RainDropMaps {
  const DROP: &str = "rain/drop.dds";
  const SPLASH: &str = "rain/splash.dds";

  /// Reads both maps. One that does not decode, or that the GPU cannot make, is replaced by `nothing`, whose empty
  /// cover shows no drop or splash.
  pub(crate) fn new(device: &wgpu::Device, queue: &wgpu::Queue, nothing: &wgpu::TextureView) -> Self {
    let load = |path: &str| -> wgpu::TextureView {
      RenderAssets::read(path)
        .and_then(DecodedTexture::from_dds)
        .and_then(|texture| {
          if texture.is_flat() {
            texture.upload(device, queue, "rain map")
          } else {
            Err(XrfError::invalid("it is not one flat image"))
          }
        })
        .unwrap_or_else(|error| {
          log::error!("The refractive drops read no map '{path}': {error}");

          nothing.clone()
        })
    };

    Self {
      drop: load(Self::DROP),
      splash: load(Self::SPLASH),
    }
  }
}

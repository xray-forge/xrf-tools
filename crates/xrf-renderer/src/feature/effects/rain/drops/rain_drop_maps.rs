use xrf_error::XrfError;

use crate::asset::render_assets::RenderAssets;
use crate::scene::texture::decoded_texture::DecodedTexture;

/// The refractive drops' maps from the renderer's assets (`rain/`), uploaded once: the drops a streak carries and the
/// splash, each the screen offset it bends the view by and its cover.
pub(crate) struct RainDropMaps {
  pub drop: wgpu::TextureView,
  pub splash: wgpu::TextureView,
}

impl RainDropMaps {
  const DROP: &str = "rain/drop.dds";
  const SPLASH: &str = "rain/splash.dds";

  /// Reads both maps; one that does not decode, or the GPU cannot make, is `nothing`, which covers nothing, so no drop
  /// or splash shows.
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

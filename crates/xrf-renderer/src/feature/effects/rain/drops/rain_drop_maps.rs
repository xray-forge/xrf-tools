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

  /// Reads both maps; one that does not decode is `nothing`, which covers nothing, so no drop or splash shows.
  pub(crate) fn new(device: &wgpu::Device, queue: &wgpu::Queue, nothing: &wgpu::TextureView) -> Self {
    let load = |path: &str| -> wgpu::TextureView {
      RenderAssets::read(path)
        .and_then(DecodedTexture::from_dds)
        .inspect_err(|error| log::error!("The refractive drops read no map '{path}': {error}"))
        .ok()
        .filter(|texture| {
          texture.is_flat() || {
            log::error!("The refractive drops read no map '{path}': it is not one flat image");
            false
          }
        })
        .map_or_else(|| nothing.clone(), |texture| texture.upload(device, queue, "rain map"))
    };

    Self {
      drop: load(Self::DROP),
      splash: load(Self::SPLASH),
    }
  }
}

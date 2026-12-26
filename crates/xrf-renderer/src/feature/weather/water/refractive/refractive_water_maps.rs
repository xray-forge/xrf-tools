use xrf_error::XrfError;

use crate::asset::render_assets::RenderAssets;
use crate::scene::texture::decoded_texture::DecodedTexture;

/// Maps of the refractive water from the renderer's assets (`water/`), uploaded once: the reflection's blue noise, the
/// perlin noise over the level, the waves' normals, the wind layer, the caustics, the heights of the parallax and the
/// rain's ripples.
pub(crate) struct RefractiveWaterMaps {
  pub blue_noise: wgpu::TextureView,
  pub perlin: wgpu::TextureView,
  pub normal: wgpu::TextureView,
  pub wind: wgpu::TextureView,
  pub caustics: wgpu::TextureView,
  pub height: wgpu::TextureView,
  pub ripples: wgpu::TextureView,
}

impl RefractiveWaterMaps {
  const BLUE_NOISE: &str = "water/blue_noise.dds";
  const PERLIN: &str = "water/perlin.dds";
  const NORMAL: &str = "water/normal.dds";
  const WIND: &str = "water/wind.dds";
  const CAUSTICS: &str = "water/caustics.dds";
  const HEIGHT: &str = "water/height.dds";
  const RIPPLES: &str = "water/ripples.dds";

  /// Loads every map. `nothing` stands in for a map that does not decode or cannot be created on the GPU, which leaves
  /// the march without jitter, the blur without noise, or the waves flat.
  pub(crate) fn new(device: &wgpu::Device, queue: &wgpu::Queue, nothing: &wgpu::TextureView) -> Self {
    let load = |path: &str| -> wgpu::TextureView {
      RenderAssets::read(path)
        .and_then(DecodedTexture::from_dds)
        .and_then(|texture| {
          if texture.is_flat() {
            texture.upload(device, queue, "refractive water map")
          } else {
            Err(XrfError::invalid("it is not one flat image"))
          }
        })
        .unwrap_or_else(|error| {
          log::error!("The refractive water reads no map '{path}': {error}");

          nothing.clone()
        })
    };

    Self {
      blue_noise: load(Self::BLUE_NOISE),
      perlin: load(Self::PERLIN),
      normal: load(Self::NORMAL),
      wind: load(Self::WIND),
      caustics: load(Self::CAUSTICS),
      height: load(Self::HEIGHT),
      ripples: load(Self::RIPPLES),
    }
  }
}

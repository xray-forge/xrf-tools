use crate::host::render_resources::RenderResources;
use crate::scene::texture::decoded_texture::DecodedTexture;

/// The refractive water's maps from the renderer's bundle (`water/`), uploaded once: the reflection's blue noise, the
/// perlin noise over the level, the waves' normal map, the wind layer, the caustics, the heights the parallax marches
/// and the rain's ripples.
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

  /// Reads every map; one the bundle cannot give is `nothing`: the reflection's march unjittered, its blur unmixed,
  /// the waves flat.
  pub(crate) fn new(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    resources: &dyn RenderResources,
    nothing: &wgpu::TextureView,
  ) -> Self {
    let load = |path: &str| -> wgpu::TextureView {
      resources
        .read_bundled(path)
        .and_then(|bytes| DecodedTexture::from_dds(&bytes))
        .inspect_err(|error| log::error!("The refractive water reads no map '{path}': {error}"))
        .ok()
        .filter(|texture| {
          texture.is_flat() || {
            log::error!("The refractive water reads no map '{path}': it is not one flat image");
            false
          }
        })
        .map_or_else(
          || nothing.clone(),
          |texture| texture.upload(device, queue, "level texture"),
        )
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

use image::RgbaImage;
use image::imageops::FilterType;
use xrf_error::{XrfError, XrfResult};
use xrf_renderer_contract::RENDER_HELPER_ICONS;

use crate::asset::render_assets::RenderAssets;

/// Texture atlas of the helper icons, one cell each in [`RENDER_HELPER_ICONS`] order, row by row, with mips down to an
/// eighth of a cell.
///
/// The pictures are white with a black outline, and a helper tints them by its kind's colour.
pub(crate) struct HelperIconAtlas {
  pub view: wgpu::TextureView,
  pub sampler: wgpu::Sampler,
}

impl HelperIconAtlas {
  /// Path in the renderer's assets, written by `cargo make generate-helper-icons`.
  pub(crate) const PATH: &'static str = "helpers/icons.png";

  /// Cell size in pixels, cells a row, and the clear margin in pixels that keeps a picture's outline and mips out of
  /// the next cell.
  pub(crate) const CELL: u32 = 64;
  pub(crate) const COLUMNS: u32 = 8;
  #[cfg(test)]
  pub(crate) const MARGIN: u32 = 8;

  /// Mip levels; the smallest has cells of eight pixels.
  const MIPS: u32 = 4;

  /// Returns the atlas size in pixels for `count` icons.
  pub(crate) fn get_size(count: usize) -> (u32, u32) {
    (
      Self::COLUMNS * Self::CELL,
      (count as u32).div_ceil(Self::COLUMNS) * Self::CELL,
    )
  }

  /// Loads the atlas from the renderer's assets and builds its mips.
  ///
  /// # Errors
  ///
  /// Returns an error when it does not decode or its size does not match the icon count.
  pub(crate) fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> XrfResult<Self> {
    let image: RgbaImage =
      image::load_from_memory_with_format(RenderAssets::read(Self::PATH)?, image::ImageFormat::Png)
        .map_err(|error| XrfError::internal(format!("The helper icon atlas does not decode: {error}")))?
        .to_rgba8();
    let (width, height) = Self::get_size(RENDER_HELPER_ICONS.len());

    if image.dimensions() != (width, height) {
      return Err(XrfError::internal(format!(
        "The helper icon atlas is {:?} pixels, not the {width}x{height} its icons take; generate it again",
        image.dimensions()
      )));
    }

    let texture: wgpu::Texture = device.create_texture(&wgpu::TextureDescriptor {
      label: Some("helper icon atlas"),
      size: wgpu::Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
      },
      mip_level_count: Self::MIPS,
      sample_count: 1,
      dimension: wgpu::TextureDimension::D2,
      format: wgpu::TextureFormat::Rgba8Unorm,
      usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
      view_formats: &[],
      texture_binding_view_dimension: None,
    });
    let mut level: RgbaImage = image;

    for mip in 0..Self::MIPS {
      if mip > 0 {
        level = image::imageops::resize(&level, level.width() / 2, level.height() / 2, FilterType::Triangle);
      }

      queue.write_texture(
        wgpu::TexelCopyTextureInfo {
          texture: &texture,
          mip_level: mip,
          origin: wgpu::Origin3d::ZERO,
          aspect: wgpu::TextureAspect::All,
        },
        level.as_raw(),
        wgpu::TexelCopyBufferLayout {
          offset: 0,
          bytes_per_row: Some(level.width() * 4),
          rows_per_image: Some(level.height()),
        },
        wgpu::Extent3d {
          width: level.width(),
          height: level.height(),
          depth_or_array_layers: 1,
        },
      );
    }

    Ok(Self {
      view: texture.create_view(&wgpu::TextureViewDescriptor::default()),
      sampler: device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("helper icon atlas"),
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        mipmap_filter: wgpu::MipmapFilterMode::Linear,
        ..Default::default()
      }),
    })
  }
}

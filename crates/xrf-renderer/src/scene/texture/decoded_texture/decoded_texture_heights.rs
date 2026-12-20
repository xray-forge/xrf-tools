use xrf_cache::DerivedDataKey;
use xrf_dds::{DdsFile, DdsMetadata};
use xrf_error::{XrfError, XrfResult};

use crate::scene::texture::decoded_texture::DecodedTexture;
use crate::scene::texture::height_field::HeightField;

/// Texels a side a derived height is integrated at most, the bump read at its largest level within it, so a load spends
/// a fraction of a second on one rather than seconds.
const DERIVED_HEIGHT_MOST: u32 = 2048;

/// Bytes ahead of a cached height's levels: its width and its height, each four little-endian bytes.
const CACHED_HEIGHT_HEADER: usize = 8;

impl DecodedTexture {
  /// The bucket derived heights are kept in.
  pub(crate) const DERIVED_HEIGHT_BUCKET: &'static str = "height";

  /// The revision of the derivation, among every cached height's inputs: raised with any change to what a bump
  /// integrates to, so no height cached from an older one is read.
  pub(crate) const DERIVED_HEIGHT_REVISION: u32 = 1;

  /// What the renderer's cache keeps the heights a bump file integrates to under, `dropped` levels below the largest:
  /// the derivation's revision, the levels dropped and the file's content, so an edited bump is integrated again.
  pub(crate) fn get_cached_height_key(bump: &[u8], dropped: u32) -> DerivedDataKey {
    DerivedDataKey::of(
      Self::DERIVED_HEIGHT_BUCKET,
      &[
        &Self::DERIVED_HEIGHT_REVISION.to_le_bytes(),
        &dropped.to_le_bytes(),
        bump,
      ],
    )
  }

  /// Derived heights as the renderer's cache keeps them: their width and height, then every level, largest first.
  pub(crate) fn to_cached_height(&self) -> Vec<u8> {
    let mut bytes: Vec<u8> = Vec::with_capacity(CACHED_HEIGHT_HEADER + self.levels.iter().map(Vec::len).sum::<usize>());

    bytes.extend_from_slice(&self.width.to_le_bytes());
    bytes.extend_from_slice(&self.height.to_le_bytes());
    self.levels.iter().for_each(|level| bytes.extend_from_slice(level));

    bytes
  }

  /// Heights the renderer's cache kept (`to_cached_height`); none for bytes that do not hold a whole chain of one
  /// channel at sides a derivation gives, which is integrated again instead.
  pub(crate) fn from_cached_height(bytes: &[u8]) -> Option<Self> {
    let (header, mut rest) = bytes.split_first_chunk::<CACHED_HEIGHT_HEADER>()?;
    let (width, height): (u32, u32) = (
      u32::from_le_bytes([header[0], header[1], header[2], header[3]]),
      u32::from_le_bytes([header[4], header[5], header[6], header[7]]),
    );

    if !width.is_power_of_two() || !height.is_power_of_two() || width.max(height) > DERIVED_HEIGHT_MOST {
      return None;
    }

    let mut levels: Vec<Vec<u8>> = Vec::with_capacity(Self::get_chain_length(width, height) as usize);

    for level in 0..Self::get_chain_length(width, height) {
      let (taken, left) = rest.split_at_checked(((width >> level).max(1) * (height >> level).max(1)) as usize)?;

      levels.push(taken.to_vec());
      rest = left;
    }

    rest.is_empty().then(|| Self::from_height_levels(width, height, levels))
  }

  /// The heights a tiling bump's normals integrate to (`height_field`), as a texture of one channel from nought to one
  /// about a half, its mips averaged down to a texel: read at the bump's largest level within `DERIVED_HEIGHT_MOST`
  /// texels a side, `dropped` levels below that, as a texture quality drops them. The normal is a bump's `.wzy`.
  ///
  /// # Errors
  ///
  /// Returns an error for a file that does not parse or decode, or one whose sides are not powers of two.
  pub(crate) fn from_bump_heights(bytes: &[u8], dropped: u32) -> XrfResult<Self> {
    let file: DdsFile = DdsFile::read_from_bytes(bytes)?;
    let metadata: DdsMetadata = file.metadata();
    let levels: u32 = metadata
      .mipmap_levels
      .clamp(1, Self::get_chain_length(metadata.width, metadata.height));
    let largest: u32 = metadata.width.max(metadata.height);
    let within: u32 = largest.div_ceil(DERIVED_HEIGHT_MOST).max(1).ilog2();
    let level: u32 = (within + dropped).min(levels - 1);
    let image = file.decode_rgba(level)?;
    let (width, height): (u32, u32) = (image.width(), image.height());

    if !width.is_power_of_two() || !height.is_power_of_two() {
      return Err(XrfError::invalid(format!(
        "A bump of {width} by {height} texels has no height derived from it"
      )));
    }

    let normals: Vec<[f32; 3]> = image
      .as_raw()
      .as_chunks::<4>()
      .0
      .iter()
      .map(|texel| {
        let unit = |channel: u8| f32::from(channel) / 255.0 * 2.0 - 1.0;

        [unit(texel[3]), unit(texel[2]), unit(texel[1])]
      })
      .collect();
    let heights: Vec<f32> = HeightField::normalize_heights(&HeightField::integrate_normals(
      width as usize,
      height as usize,
      &normals,
      (
        HeightField::BUMP_LOW_CUT,
        width.max(height) as f32 / HeightField::BUMP_GRAIN_TEXELS,
      ),
    ));

    Ok(Self::from_heights(width, height, heights))
  }

  /// Heights from nought to one as a texture of one channel, each mip the average of the four texels above it.
  pub(crate) fn from_heights(width: u32, height: u32, heights: Vec<f32>) -> Self {
    let mut levels: Vec<Vec<u8>> = Vec::new();
    let (mut level_width, mut level_height, mut level): (u32, u32, Vec<f32>) = (width, height, heights);

    loop {
      levels.push(
        level
          .iter()
          .map(|it| (it.clamp(0.0, 1.0) * 255.0).round() as u8)
          .collect(),
      );

      if level_width == 1 && level_height == 1 {
        break;
      }

      let (next_width, next_height): (u32, u32) = ((level_width / 2).max(1), (level_height / 2).max(1));
      let at =
        |column: u32, row: u32| level[(row.min(level_height - 1) * level_width + column.min(level_width - 1)) as usize];

      level = (0..next_width * next_height)
        .map(|index| {
          let (column, row): (u32, u32) = ((index % next_width) * 2, (index / next_width) * 2);

          (at(column, row) + at(column + 1, row) + at(column, row + 1) + at(column + 1, row + 1)) * 0.25
        })
        .collect();
      (level_width, level_height) = (next_width, next_height);
    }

    Self::from_height_levels(width, height, levels)
  }

  /// Heights of one channel from their levels, largest first.
  fn from_height_levels(width: u32, height: u32, levels: Vec<Vec<u8>>) -> Self {
    Self {
      format: wgpu::TextureFormat::R8Unorm,
      width,
      height,
      layers: 1,
      is_volume: false,
      levels,
      layout: String::from("derived height"),
      is_expanded: false,
    }
  }
}

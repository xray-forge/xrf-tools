use xrf_cache::DerivedDataKey;
use xrf_dds::{DdsFile, DdsMetadata};
use xrf_error::XrfResult;

use crate::scene::texture::decoded_texture::DecodedTexture;

/// Bytes ahead of a cached cut-out's levels: its width, its height and its level count, each four little-endian bytes.
const CACHED_CUT_OUT_HEADER: usize = 12;

/// Coverage below which a texel holds no colour of its own and takes its coarser level's.
const LEAST_COVERAGE: f32 = 1.0 / 512.0;

impl DecodedTexture {
  /// The bucket rebuilt cut-outs are kept in.
  pub(crate) const DERIVED_CUT_OUT_BUCKET: &'static str = "cut-out";

  /// The revision of the rebuild, among every cached cut-out's inputs: raised with any change to what a file rebuilds
  /// to, so no cut-out cached from an older one is read.
  pub(crate) const DERIVED_CUT_OUT_REVISION: u32 = 1;

  /// What the renderer's cache keeps the cut-out a file rebuilds to under, `dropped` levels below its largest: the
  /// rebuild's revision, the levels dropped and the file's content, so an edited file is rebuilt again.
  pub(crate) fn get_cached_cut_out_key(bytes: &[u8], dropped: u32) -> DerivedDataKey {
    DerivedDataKey::of(
      Self::DERIVED_CUT_OUT_BUCKET,
      &[
        &Self::DERIVED_CUT_OUT_REVISION.to_le_bytes(),
        &dropped.to_le_bytes(),
        bytes,
      ],
    )
  }

  /// A rebuilt cut-out as the renderer's cache keeps it: its width, height and level count, then every level, largest
  /// first.
  pub(crate) fn to_cached_cut_out(&self) -> Vec<u8> {
    let mut bytes: Vec<u8> =
      Vec::with_capacity(CACHED_CUT_OUT_HEADER + self.levels.iter().map(Vec::len).sum::<usize>());

    bytes.extend_from_slice(&self.width.to_le_bytes());
    bytes.extend_from_slice(&self.height.to_le_bytes());
    bytes.extend_from_slice(&(self.levels.len() as u32).to_le_bytes());
    self.levels.iter().for_each(|level| bytes.extend_from_slice(level));

    bytes
  }

  /// A cut-out the renderer's cache kept (`to_cached_cut_out`); none for bytes that do not hold whole levels of four
  /// channels at the sides they name, which is rebuilt again instead.
  pub(crate) fn from_cached_cut_out(bytes: &[u8]) -> Option<Self> {
    let (header, mut rest) = bytes.split_first_chunk::<CACHED_CUT_OUT_HEADER>()?;
    let word = |at: usize| u32::from_le_bytes([header[at], header[at + 1], header[at + 2], header[at + 3]]);
    let (width, height, count): (u32, u32, u32) = (word(0), word(4), word(8));

    if width == 0 || height == 0 || count == 0 || count > Self::get_chain_length(width, height) {
      return None;
    }

    let mut levels: Vec<Vec<u8>> = Vec::with_capacity(count as usize);

    for level in 0..count {
      let texels: usize = ((width >> level).max(1) * (height >> level).max(1)) as usize;
      let (taken, left) = rest.split_at_checked(texels * 4)?;

      levels.push(taken.to_vec());
      rest = left;
    }

    rest
      .is_empty()
      .then(|| Self::from_cut_out_levels(width, height, levels))
  }

  /// A cut-out diffuse with its colour rebuilt from its largest level, `dropped` below the file's own as a texture
  /// quality drops them: each level keeps the coverage its file ships, so a tuft thins with distance as it always did,
  /// and takes the colour of its solid texels alone, averaged by their coverage. A compressor that averaged the cut
  /// texels' black into its smaller levels darkened them (vanilla's grass atlas loses two fifths of its brightness by
  /// its fifth level); a cut texel takes its coarser level's colour, so no filtered edge reads black.
  ///
  /// # Errors
  ///
  /// Returns an error for a file that does not parse or decode.
  pub(crate) fn from_cut_out(bytes: &[u8], dropped: u32) -> XrfResult<Self> {
    let file: DdsFile = DdsFile::read_from_bytes(bytes)?;
    let metadata: DdsMetadata = file.metadata();
    let shipped: u32 = metadata
      .mipmap_levels
      .clamp(1, Self::get_chain_length(metadata.width, metadata.height));
    let top: u32 = dropped.min(shipped - 1);
    let images = (top..shipped)
      .map(|level| file.decode_rgba(level))
      .collect::<XrfResult<Vec<_>>>()?;
    let (width, height): (u32, u32) = (images[0].width(), images[0].height());
    // Summed down to one texel whatever the file ships, so a cut texel finds colour however far its solid ones lie.
    let coverage: Vec<Vec<[f32; 4]>> = Self::sum_coverage(
      width,
      height,
      images[0].as_raw(),
      Self::get_chain_length(width, height) as usize,
    );
    let colours: Vec<Vec<[f32; 3]>> = Self::fill_colours(width, height, &coverage);
    let byte = |channel: f32| (channel.clamp(0.0, 1.0) * 255.0).round() as u8;
    let levels: Vec<Vec<u8>> = images
      .iter()
      .enumerate()
      .map(|(level, image)| {
        image
          .as_raw()
          .as_chunks::<4>()
          .0
          .iter()
          .enumerate()
          .flat_map(|(index, texel)| {
            // A level a decoder sized otherwise than halving reads black past the rebuilt texels.
            let rgb: [f32; 3] = if level > 0 {
              colours[level].get(index).copied().unwrap_or([0.0; 3])
            } else if f32::from(texel[3]) / 255.0 >= LEAST_COVERAGE {
              return *texel;
            } else {
              Self::get_coarser_colour(&colours, width, height, 0, width, index)
            };

            [byte(rgb[0]), byte(rgb[1]), byte(rgb[2]), texel[3]]
          })
          .collect()
      })
      .collect();

    Ok(Self::from_cut_out_levels(width, height, levels))
  }

  /// Each level below the largest's colour weighed by its coverage and the coverage, summed down from `top`'s texels:
  /// `count` levels, the first left empty since the largest keeps its texels' own colour, and the second summed from
  /// the largest's bytes, so a large atlas's top is never held in floats.
  fn sum_coverage(width: u32, height: u32, top: &[u8], count: usize) -> Vec<Vec<[f32; 4]>> {
    let weighed = |index: usize| -> [f32; 4] {
      let texel: &[u8] = &top[index * 4..][..4];
      let alpha: f32 = f32::from(texel[3]) / 255.0;
      let channel = |at: usize| f32::from(texel[at]) / 255.0 * alpha;

      [channel(0), channel(1), channel(2), alpha]
    };
    let mut levels: Vec<Vec<[f32; 4]>> = vec![Vec::new()];

    for level in 1..count as u32 {
      let (above_width, above_height): (u32, u32) = ((width >> (level - 1)).max(1), (height >> (level - 1)).max(1));
      let (level_width, level_height): (u32, u32) = ((width >> level).max(1), (height >> level).max(1));
      let above: &[[f32; 4]] = &levels[level as usize - 1];
      let at = |column: u32, row: u32| -> [f32; 4] {
        let index: usize = (row.min(above_height - 1) * above_width + column.min(above_width - 1)) as usize;

        if level == 1 { weighed(index) } else { above[index] }
      };
      let next: Vec<[f32; 4]> = (0..level_width * level_height)
        .map(|index| {
          let (column, row): (u32, u32) = ((index % level_width) * 2, (index / level_width) * 2);
          let four: [[f32; 4]; 4] = [
            at(column, row),
            at(column + 1, row),
            at(column, row + 1),
            at(column + 1, row + 1),
          ];

          std::array::from_fn(|channel| four.iter().map(|it| it[channel]).sum::<f32>() * 0.25)
        })
        .collect();

      levels.push(next);
    }

    levels
  }

  /// The colour of every level below the largest, the first left empty: its summed colour over its summed coverage, and
  /// a texel with no coverage its coarser level's, the smallest level's empty texels black.
  fn fill_colours(width: u32, height: u32, coverage: &[Vec<[f32; 4]>]) -> Vec<Vec<[f32; 3]>> {
    let mut colours: Vec<Vec<[f32; 3]>> = vec![Vec::new(); coverage.len()];

    for level in (1..coverage.len()).rev() {
      let level_width: u32 = (width >> level).max(1);
      let filled: Vec<[f32; 3]> = coverage[level]
        .iter()
        .enumerate()
        .map(|(index, sum)| {
          if sum[3] >= LEAST_COVERAGE {
            [sum[0] / sum[3], sum[1] / sum[3], sum[2] / sum[3]]
          } else {
            Self::get_coarser_colour(&colours, width, height, level, level_width, index)
          }
        })
        .collect();

      colours[level] = filled;
    }

    colours
  }

  /// The colour the texel `index` of `level`, `level_width` texels across, takes from the level below it: the coarser
  /// texel it falls in, black where `level` is the smallest.
  fn get_coarser_colour(
    colours: &[Vec<[f32; 3]>],
    width: u32,
    height: u32,
    level: usize,
    level_width: u32,
    index: usize,
  ) -> [f32; 3] {
    let Some(coarser) = colours.get(level + 1).filter(|it| !it.is_empty()) else {
      return [0.0; 3];
    };
    let (coarser_width, coarser_height): (u32, u32) = ((width >> (level + 1)).max(1), (height >> (level + 1)).max(1));
    let (column, row): (u32, u32) = ((index as u32 % level_width) / 2, (index as u32 / level_width) / 2);

    coarser[(row.min(coarser_height - 1) * coarser_width + column.min(coarser_width - 1)) as usize]
  }

  /// A rebuilt cut-out of four channels from its levels, largest first.
  fn from_cut_out_levels(width: u32, height: u32, levels: Vec<Vec<u8>>) -> Self {
    Self {
      format: wgpu::TextureFormat::Rgba8Unorm,
      width,
      height,
      layers: 1,
      is_volume: false,
      levels,
      layout: String::from("rebuilt cut-out"),
      is_expanded: true,
    }
  }
}

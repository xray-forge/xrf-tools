use xrf_cache::DerivedDataKey;
use xrf_dds::{DdsEncoding, DdsFile, DdsMetadata, DdsMipChain, ImageFormat, Quality, RgbaImage};
use xrf_error::{XrfError, XrfResult};

use crate::scene::texture::decoded_texture::DecodedTexture;
use crate::scene::texture::diffuse_alpha::DiffuseAlpha;

/// Coverage below which a texel holds no colour of its own and takes its coarser level's.
const LEAST_COVERAGE: f32 = 1.0 / 512.0;

impl DecodedTexture {
  /// The revision of the rebuild, among every cached diffuse's inputs: raised with any change to what a file rebuilds
  /// to, so none cached from an older one is read.
  pub(crate) const DERIVED_DIFFUSE_REVISION: u32 = 3;

  /// The layout a rebuilt diffuse is stored in: BC7 keeps the rebuilt colour under a cut texel, where BC1's cut-out
  /// mode writes black again, at a byte a texel, twice BC1 and a quarter of eight bits a channel.
  const DIFFUSE_LAYOUT: ImageFormat = ImageFormat::BC7RgbaUnorm;

  /// What the renderer's cache keeps the diffuse a file rebuilds to for its `alpha` under, `dropped` levels below its
  /// largest: the rebuild's revision, the levels dropped and the file's content, so an edited file is rebuilt again.
  pub(crate) fn get_cached_diffuse_key(bytes: &[u8], dropped: u32, alpha: DiffuseAlpha) -> DerivedDataKey {
    DerivedDataKey::of(
      alpha.get_bucket(),
      &[
        &Self::DERIVED_DIFFUSE_REVISION.to_le_bytes(),
        &dropped.to_le_bytes(),
        bytes,
      ],
    )
  }

  /// A diffuse whose `alpha` cuts or weighs it with its colour rebuilt from its largest level, `dropped` below the
  /// file's own as a texture quality drops them, written as a BC7 DDS file that `from_dds` reads: each level keeps the
  /// coverage its file ships, so it thins with distance as it always did, and takes the colour of its solid texels
  /// alone, averaged by
  /// their coverage. A compressor that averaged the cut texels' black into its smaller levels darkened them (vanilla's
  /// grass atlas loses two fifths of its brightness by its fifth level, and Anomaly's water splash turns from white to
  /// grey by its third), and BC1 stores every cut texel black, which
  /// the filter blends into a cut-out's edge as a dark outline; a cut texel takes its coarser level's colour, so no
  /// filtered edge reads black. A cut-out's level whose alpha is one bit takes a smooth outline in place of the
  /// texel grid's steps (`smooth_cut_out_edge`), at the same coverage; a graded or blended alpha is kept as its artist
  /// drew it. None for a file
  /// whose largest kept level cuts no texel, which has no black to keep from an edge and is drawn as shipped, at its own
  /// layout's size.
  ///
  /// # Errors
  ///
  /// Returns an error for a file that does not parse or decode, or levels the encoder refuses.
  pub(crate) fn rebuild_diffuse(bytes: &[u8], dropped: u32, alpha: DiffuseAlpha) -> XrfResult<Option<Vec<u8>>> {
    let file: DdsFile = DdsFile::read_from_bytes(bytes)?;
    let metadata: DdsMetadata = file.metadata();
    let shipped: u32 = metadata
      .mipmap_levels
      .clamp(1, Self::get_chain_length(metadata.width, metadata.height));
    let top: u32 = dropped.min(shipped - 1);
    let mut images: Vec<RgbaImage> = (top..shipped)
      .map(|level| file.decode_rgba(level))
      .collect::<XrfResult<Vec<_>>>()?;
    let (width, height): (u32, u32) = images[0].dimensions();

    if images[0].pixels().all(|texel| Self::is_covered(texel.0[3])) {
      return Ok(None);
    }

    // Summed down to one texel whatever the file ships, so a cut texel finds colour however far its solid ones lie.
    let coverage: Vec<Vec<[f32; 4]>> = Self::sum_coverage(
      width,
      height,
      images[0].as_raw(),
      Self::get_chain_length(width, height) as usize,
    );
    let colours: Vec<Vec<[f32; 3]>> = Self::fill_colours(width, height, &coverage);
    let byte = |channel: f32| (channel.clamp(0.0, 1.0) * 255.0).round() as u8;

    for (level, image) in images.iter_mut().enumerate() {
      let texels: &mut [[u8; 4]] = image.as_chunks_mut::<4>().0;

      if level > 0 && colours[level].len() != texels.len() {
        return Err(XrfError::invalid(format!(
          "Level {level} of a {width}x{height} cut-out holds {} texels, not the {} of half the one above",
          texels.len(),
          colours[level].len()
        )));
      }

      for (index, texel) in texels.iter_mut().enumerate() {
        let rgb: [f32; 3] = if level > 0 {
          colours[level][index]
        } else if Self::is_covered(texel[3]) {
          continue;
        } else {
          Self::get_coarser_colour(&colours, width, height, 0, width, index)
        };

        texel[..3].copy_from_slice(&rgb.map(byte));
      }

      if alpha == DiffuseAlpha::CutOut && Self::is_one_bit(image) {
        Self::smooth_cut_out_edge(image);
      }
    }

    DdsEncoding::new(Self::DIFFUSE_LAYOUT, Quality::Fast)
      .encode(&DdsMipChain::from_levels(images)?)?
      .write_to_bytes()
      .map(Some)
  }

  /// Whether a texel of this alpha holds colour of its own, which a rebuilt one keeps.
  fn is_covered(alpha: u8) -> bool {
    f32::from(alpha) / 255.0 >= LEAST_COVERAGE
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
}

use xrf_image::{Rgba, RgbaImage};
use xrf_math::Vector2d;

use crate::build::level_build_atlas_place::LevelBuildAtlasPlace;
use crate::build::level_build_atlas_sizes::LevelBuildAtlasSizes;

/// Textures merged into one image per layer, as `CImageManager::CreateMergedTexture` merges them for
/// `build_details.dds` and `level_lods.dds`.
///
/// Textures go largest first into the first free spot of a row-by-row scan, turned only where they fit no other way.
pub(crate) struct LevelBuildAtlas {
  /// Merged image of each layer.
  pub(crate) layers: Vec<RgbaImage>,
  /// Place of each texture, in the order the textures were given.
  pub(crate) places: Vec<LevelBuildAtlasPlace>,
}

impl LevelBuildAtlas {
  /// Detail atlas sizes of `EDetailManager::Export`, 256 a side and up, past its limit of 1024: levels of later editors
  /// ship atlases to 4096.
  pub(crate) const DETAIL_SIZES: LevelBuildAtlasSizes = LevelBuildAtlasSizes {
    smallest: (256, 256),
    largest: (4096, 4096),
  };

  /// Impostor atlas sizes of the SDK's Build, one strip to 2048 a side.
  pub(crate) const LOD_SIZES: LevelBuildAtlasSizes = LevelBuildAtlasSizes {
    smallest: (512, 64),
    largest: (2048, 2048),
  };

  /// Impostor atlas sizes up to 4096 a side, past SDK 0.7's limit.
  pub(crate) const EXTENDED_LOD_SIZES: LevelBuildAtlasSizes = LevelBuildAtlasSizes {
    smallest: (512, 64),
    largest: (4096, 4096),
  };

  /// Merges `textures` into the smallest atlas that holds them, or returns `None` where the largest of `sizes` does
  /// not.
  ///
  /// Every texture needs the same number of layers, all of one size. The larger area goes first, then the longer edge,
  /// then the given order; the editor's own sort predicate is no strict ordering, so its order cannot be repeated.
  pub(crate) fn merge(textures: &[&[RgbaImage]], sizes: &LevelBuildAtlasSizes) -> Option<Self> {
    let (mut width, mut height) = sizes.smallest;

    loop {
      if let Some(atlas) = Self::merge_into(textures, width, height) {
        return Some(atlas);
      }

      if width <= height && width < sizes.largest.0 {
        width *= 2;
      } else if height < width && height < sizes.largest.1 {
        height *= 2;
      } else {
        return None;
      }
    }
  }

  /// Merges `textures` into an atlas `width` by `height`, or returns `None` where they do not fit.
  fn merge_into(textures: &[&[RgbaImage]], width: u32, height: u32) -> Option<Self> {
    let size = |index: usize| textures[index].first().map_or((0, 0), RgbaImage::dimensions);
    let area: u64 = (0..textures.len())
      .map(|index| u64::from(size(index).0) * u64::from(size(index).1))
      .sum();

    if area > u64::from(width) * u64::from(height) {
      return None;
    }

    let mut order: Vec<usize> = (0..textures.len()).collect();

    order.sort_by_key(|&index| {
      let (texture_width, texture_height) = size(index);

      (
        std::cmp::Reverse(u64::from(texture_width) * u64::from(texture_height)),
        std::cmp::Reverse(texture_width.max(texture_height)),
      )
    });

    let mut mask: Vec<bool> = vec![false; (width * height) as usize];
    let layer_count: usize = textures.first().map_or(0, |layers| layers.len());
    let mut layers: Vec<RgbaImage> = vec![RgbaImage::from_pixel(width, height, Rgba([0, 0, 0, 0])); layer_count];
    let mut places: Vec<Option<LevelBuildAtlasPlace>> = vec![None; textures.len()];

    for index in order {
      let (texture_width, texture_height) = size(index);
      let (x, y, is_rotated) = Self::place(&mut mask, (width, height), (texture_width, texture_height))?;
      let (placed_width, placed_height) = if is_rotated {
        (texture_height, texture_width)
      } else {
        (texture_width, texture_height)
      };

      for (layer, texture) in layers.iter_mut().zip(textures[index]) {
        for (source_x, source_y, pixel) in texture.enumerate_pixels() {
          let (to_x, to_y) = if is_rotated {
            (x + source_y, y + source_x)
          } else {
            (x + source_x, y + source_y)
          };

          layer.put_pixel(to_x, to_y, *pixel);
        }
      }

      places[index] = Some(LevelBuildAtlasPlace {
        offset: Vector2d::new(x as f32 / width as f32, y as f32 / height as f32),
        scale: Vector2d::new(placed_width as f32 / width as f32, placed_height as f32 / height as f32),
        is_rotated,
      });
    }

    Some(Self {
      layers,
      places: places.into_iter().collect::<Option<_>>()?,
    })
  }

  /// Takes the first free spot for `size`, scanning rows top down, then tries it turned (`_rect_place`).
  fn place(mask: &mut [bool], (width, height): (u32, u32), size: (u32, u32)) -> Option<(u32, u32, bool)> {
    for (is_rotated, (rect_width, rect_height)) in [(false, size), (true, (size.1, size.0))] {
      if rect_width > width || rect_height > height {
        continue;
      }

      for y in 0..=height - rect_height {
        for x in 0..=width - rect_width {
          if !mask[(y * width + x) as usize] && Self::is_free(mask, width, (x, y), (rect_width, rect_height)) {
            for row in y..y + rect_height {
              mask[(row * width + x) as usize..(row * width + x + rect_width) as usize].fill(true);
            }

            return Some((x, y, is_rotated));
          }
        }
      }
    }

    None
  }

  fn is_free(mask: &[bool], width: u32, (x, y): (u32, u32), (rect_width, rect_height): (u32, u32)) -> bool {
    (y..y + rect_height).all(|row| {
      !mask[(row * width + x) as usize..(row * width + x + rect_width) as usize]
        .iter()
        .any(|taken| *taken)
    })
  }
}

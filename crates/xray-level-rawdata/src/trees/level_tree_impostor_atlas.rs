use xray_ogf::OgfLodDefinitionChunk;
use xrf_dds::DdsFile;
use xrf_error::{XrfError, XrfResult};
use xrf_image::{Rgba, RgbaImage};
use xrf_math::Vector2d;

use crate::build::level_build_atlas_place::LevelBuildAtlasPlace;
use crate::trees::level_lod_strip::LevelLodStrip;
use crate::trees::level_tree_impostor::LevelTreeImpostor;

/// Impostor atlas of a level, the colour and normal strips of every multi-use object merged by
/// `SceneBuilder::CompileStatic`, at the places the facets of the `MT_LOD` visuals name.
pub struct LevelTreeImpostorAtlas {
  pub(crate) color: RgbaImage,
  pub(crate) normal: RgbaImage,
}

impl LevelTreeImpostorAtlas {
  /// Name of the colour atlas in the level's directory.
  pub(crate) const COLOR_FILE_NAME: &'static str = "level_lods.dds";
  /// Name of the normal atlas in the level's directory.
  pub(crate) const NORMAL_FILE_NAME: &'static str = "level_lods_nm.dds";

  /// Largest rounding difference of a facet's texture coordinate.
  const TOLERANCE: f32 = 1e-4;

  /// Reads the atlas from its two DDS files.
  ///
  /// # Errors
  ///
  /// Returns an error when a file does not decode as DDS, or the two differ in size.
  pub fn read_from_bytes(color: Vec<u8>, normal: Vec<u8>) -> XrfResult<Self> {
    let decode = |bytes: Vec<u8>| DdsFile::read_from_vec(bytes).and_then(|file| file.decode_rgba(0));

    Self::new(decode(color)?, decode(normal)?)
  }

  /// Creates the atlas from two images of the same size.
  ///
  /// # Errors
  ///
  /// Returns an error when the images differ in size.
  pub(crate) fn new(color: RgbaImage, normal: RgbaImage) -> XrfResult<Self> {
    if color.dimensions() != normal.dimensions() {
      return Err(XrfError::invalid(format!(
        "The impostor atlas is {:?} and its normals {:?}",
        color.dimensions(),
        normal.dimensions()
      )));
    }

    Ok(Self { color, normal })
  }

  /// Cuts the strips of an impostor out of both images.
  ///
  /// The strip may be turned a quarter. Its place comes from the first facet's corners and is checked against every
  /// facet's.
  ///
  /// # Errors
  ///
  /// Returns an error when no whole strip in the atlas matches the corners of every facet.
  pub(crate) fn cut(&self, lod: &OgfLodDefinitionChunk) -> XrfResult<LevelTreeImpostor> {
    let place: LevelBuildAtlasPlace = [false, true]
      .into_iter()
      .filter_map(|is_rotated| self.fit(lod, is_rotated))
      .next()
      .ok_or_else(|| {
        XrfError::invalid("The impostor's facets name no strip of eight frames placed whole in the atlas")
      })?;
    let (width, height) = self.color.dimensions();
    let (x, y) = (
      (place.offset.x * width as f32).round() as u32,
      (place.offset.y * height as f32).round() as u32,
    );
    let cut = |image: &RgbaImage| -> RgbaImage {
      RgbaImage::from_fn(LevelLodStrip::WIDTH, LevelLodStrip::HEIGHT, |strip_x, strip_y| {
        let (at_x, at_y) = if place.is_rotated {
          (x + strip_y, y + strip_x)
        } else {
          (x + strip_x, y + strip_y)
        };

        image
          .get_pixel_checked(at_x, at_y)
          .copied()
          .unwrap_or(Rgba([0, 0, 0, 0]))
      })
    };

    Ok(LevelTreeImpostor {
      color: cut(&self.color),
      normal: cut(&self.normal),
    })
  }

  /// Fits the strip's place from two opposite corners of the first facet, or returns `None` when it does not match
  /// every facet or cover a whole strip of pixels.
  fn fit(&self, lod: &OgfLodDefinitionChunk, is_rotated: bool) -> Option<LevelBuildAtlasPlace> {
    let source: [Vector2d; 4] = LevelLodStrip::get_frame_coordinates(0);
    let stored = |frame: usize, corner: usize| lod.facets[frame].vertices[corner].texture_coordinate;
    let (from, to) = (source[0], source[2]);
    let (from, to) = if is_rotated {
      (Vector2d::new(from.y, from.x), Vector2d::new(to.y, to.x))
    } else {
      (from, to)
    };
    let (start, end) = (stored(0, 0), stored(0, 2));
    let scale: Vector2d = Vector2d::new((end.x - start.x) / (to.x - from.x), (end.y - start.y) / (to.y - from.y));
    let place: LevelBuildAtlasPlace = LevelBuildAtlasPlace {
      offset: Vector2d::new(start.x - scale.x * from.x, start.y - scale.y * from.y),
      scale,
      is_rotated,
    };
    let (width, height) = self.color.dimensions();
    let placed: (f32, f32) = (scale.x * width as f32, scale.y * height as f32);
    let expected: (f32, f32) = if is_rotated {
      (LevelLodStrip::HEIGHT as f32, LevelLodStrip::WIDTH as f32)
    } else {
      (LevelLodStrip::WIDTH as f32, LevelLodStrip::HEIGHT as f32)
    };

    if (placed.0 - expected.0).abs() > 0.5 || (placed.1 - expected.1).abs() > 0.5 {
      return None;
    }

    let fits: bool = (0..LevelLodStrip::FRAMES).all(|frame| {
      LevelLodStrip::get_frame_coordinates(frame)
        .iter()
        .enumerate()
        .all(|(corner, coordinate)| {
          let (u, v) = place.remap(coordinate.x, coordinate.y);
          let at: Vector2d = stored(frame, corner);

          (u - at.x).abs() <= Self::TOLERANCE && (v - at.y).abs() <= Self::TOLERANCE
        })
    });

    fits.then_some(place)
  }
}

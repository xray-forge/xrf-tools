use xrf_dds::{DdsEncoding, DdsMipChain, DdsMipFilter, DdsMipmaps, ImageFormat, Quality};
use xrf_error::XrfResult;
use xrf_image::RgbaImage;
use xrf_math::{Aabb, Vector2d, Vector3d};

/// Impostor layout of an object (`CEditableObject::GetLODFrame`): eight quads through the middle of its box, each
/// turned an eighth of a circle further, drawn from a strip of eight 64 by 64 frames.
pub(crate) struct LevelLodStrip;

impl LevelLodStrip {
  /// Number of frames in a strip (`LOD_SAMPLE_COUNT`).
  pub(crate) const FRAMES: usize = 8;
  /// Side of a frame in pixels (`LOD_IMAGE_SIZE`).
  pub(crate) const FRAME_SIZE: u32 = 64;

  /// Width of a strip in pixels, its frames side by side.
  pub(crate) const WIDTH: u32 = Self::FRAME_SIZE * Self::FRAMES as u32;
  /// Height of a strip in pixels.
  pub(crate) const HEIGHT: u32 = Self::FRAME_SIZE;

  /// Suffix of the normal strip's name after the colour strip's.
  pub(crate) const NORMAL_SUFFIX: &'static str = "_nm";

  /// Encodes a strip or an atlas as the Build saves impostor textures, DXT5 with filtered mips.
  ///
  /// # Errors
  ///
  /// Returns an error when the image does not encode.
  pub(crate) fn encode(image: &RgbaImage) -> XrfResult<Vec<u8>> {
    DdsEncoding::new(ImageFormat::BC3RgbaUnorm, Quality::Normal)
      .encode(&DdsMipChain::build(
        image.clone(),
        DdsMipmaps::Filtered(DdsMipFilter::Kaiser),
      )?)?
      .write_to_bytes()
  }

  /// Returns the strip's texture name for an object, `lod\lod_<reference>` with directories joined by `_`
  /// (`CEditableObject::GetLODTextureName`).
  pub(crate) fn get_texture_name(reference: &str) -> String {
    format!("lod\\lod_{}", reference.replace('\\', "_"))
  }

  /// Returns the texture coordinates of a frame's corners in the strip, half a pixel in from each edge and clockwise
  /// from the top left (`CalculateLODTC`).
  pub(crate) fn get_frame_coordinates(frame: usize) -> [Vector2d; 4] {
    let (half_x, half_y) = (0.5 / Self::WIDTH as f32, 0.5 / Self::HEIGHT as f32);
    let step: f32 = 1.0 / Self::FRAMES as f32;
    let (left, right) = (frame as f32 * step + half_x, (frame + 1) as f32 * step - half_x);
    let (top, bottom) = (half_y, 1.0 - half_y);

    [
      Vector2d::new(left, top),
      Vector2d::new(right, top),
      Vector2d::new(right, bottom),
      Vector2d::new(left, bottom),
    ]
  }

  /// Returns the middle, widest half side and half height of the box behind the first frame's quad `corners`.
  pub(crate) fn get_first_frame_extent(corners: &[Vector3d; 4]) -> (Vector3d, f32, f32) {
    let (offset_x, offset_y) = Self::get_corner_offsets();
    let (top_left, bottom_right) = (corners[0], corners[2]);

    (
      Vector3d::new(
        f32::midpoint(top_left.x, bottom_right.x),
        f32::midpoint(top_left.y, bottom_right.y),
        f32::midpoint(top_left.z, bottom_right.z),
      ),
      (bottom_right.x - top_left.x) / (2.0 * (1.0 - offset_x)),
      (top_left.y - bottom_right.y) / (2.0 * (1.0 - offset_y)),
    )
  }

  /// Returns the inset of the corners of `LOD_pos` from the unit square's: one pixel of the strip across and up.
  fn get_corner_offsets() -> (f32, f32) {
    (1.0 / Self::WIDTH as f32, 1.0 / Self::HEIGHT as f32)
  }

  /// Returns the quad of a frame around an object of `bounds`: the square `LOD_pos`, turned about y by the frame's
  /// angle and stretched over the box's widest half side and half height.
  pub(crate) fn get_frame_corners(frame: usize, bounds: &Aabb) -> [Vector3d; 4] {
    let (offset_x, offset_y) = Self::get_corner_offsets();
    let center: Vector3d = Vector3d::new(
      f32::midpoint(bounds.min.x, bounds.max.x),
      f32::midpoint(bounds.min.y, bounds.max.y),
      f32::midpoint(bounds.min.z, bounds.max.z),
    );
    let half: Vector3d = Vector3d::new(
      (bounds.max.x - bounds.min.x) / 2.0,
      (bounds.max.y - bounds.min.y) / 2.0,
      (bounds.max.z - bounds.min.z) / 2.0,
    );
    let across: f32 = half.x.max(half.z);
    let angle: f32 = frame as f32 * std::f32::consts::TAU / Self::FRAMES as f32;
    let (sin, cos) = angle.sin_cos();

    [
      (-1.0 + offset_x, 1.0 - offset_y),
      (1.0 - offset_x, 1.0 - offset_y),
      (1.0 - offset_x, -1.0 + offset_y),
      (-1.0 + offset_x, -1.0 + offset_y),
    ]
    .map(|(x, y)| {
      // `rotateY(-angle)`, then the box's scale and middle; the square is at z = 0.
      Vector3d::new(
        x * cos * across + center.x,
        y * half.y + center.y,
        x * sin * across + center.z,
      )
    })
  }
}

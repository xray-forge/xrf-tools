use xrf_error::{XrfError, XrfResult};
use xrf_image::{Rgba, RgbaImage};
use xrf_math::glam::UVec2;
use xrf_renderer_contract::RenderCapture;

use crate::capture::object::object_shot::ObjectShot;

/// Converts a drawn object shot into a picture with a transparent background.
///
/// A shot is drawn over black with its coverage in alpha, so its colour is premultiplied. A glow adds light without
/// covering anything, so its brightness becomes its opacity and it looks much the same over any background.
pub struct ObjectPicture;

impl ObjectPicture {
  /// Minimum opacity counted as visible; a glow's fainter rim would otherwise shrink the object within its picture.
  pub(crate) const LEAST_SEEN: u8 = 24;

  /// Reduces the drawing to the picture's pixels with straight alpha, sharpened as the look asks.
  ///
  /// # Errors
  ///
  /// Returns an error when `drawn` does not have the shot's drawn size.
  pub fn reduce(shot: &ObjectShot, mut drawn: RenderCapture) -> XrfResult<RgbaImage> {
    let (width, height): (u32, u32) = shot.get_drawn_size();

    if (drawn.width, drawn.height) != (width, height) {
      return Err(XrfError::invalid(format!(
        "An object came back {} by {} pixels, not the {width} by {height} it was drawn at",
        drawn.width, drawn.height
      )));
    }

    let glow: f32 = shot.capture.look.glow;

    for pixel in drawn.pixels.as_chunks_mut().0 {
      *pixel = Self::strengthen(*pixel, glow);
    }

    let drawn: RgbaImage = RgbaImage::from_raw(width, height, drawn.pixels)
      .ok_or_else(|| XrfError::invalid(format!("An object's pixels do not fill {width} by {height}")))?;
    let supersampling: u32 = shot.capture.supersampling;

    let picture: RgbaImage = RgbaImage::from_fn(width / supersampling, height / supersampling, |x, y| {
      Rgba(Self::average(
        &drawn,
        (x * supersampling, y * supersampling),
        supersampling,
      ))
    });
    let sharpness: f32 = shot.capture.look.sharpness;

    Ok(if sharpness > 0.0 {
      Self::sharpen(&picture, sharpness)
    } else {
      picture
    })
  }

  /// Returns the first visible pixel and one past the last, from the top left, or `None` when nothing is visible.
  pub(crate) fn find_seen(drawn: &RenderCapture) -> Option<(UVec2, UVec2)> {
    let mut bounds: Option<(UVec2, UVec2)> = None;

    for (y, row) in drawn.pixels.chunks_exact((drawn.width as usize * 4).max(1)).enumerate() {
      let is_seen = |pixel: &[u8; 4]| -> bool { Self::get_opacity(*pixel) >= Self::LEAST_SEEN };
      let row: &[[u8; 4]] = row.as_chunks().0;
      let (Some(first), Some(last)) = (row.iter().position(is_seen), row.iter().rposition(is_seen)) else {
        continue;
      };
      let (least, most): (UVec2, UVec2) = (
        UVec2::new(first as u32, y as u32),
        UVec2::new(last as u32 + 1, y as u32 + 1),
      );

      bounds = Some(bounds.map_or((least, most), |(top_left, bottom_right)| {
        (top_left.min(least), bottom_right.max(most))
      }));
    }

    bounds
  }

  /// Returns a drawn pixel's opacity: its coverage, or its brightest channel where that is greater, as in a glow.
  fn get_opacity([red, green, blue, coverage]: [u8; 4]) -> u8 {
    coverage.max(red).max(green).max(blue)
  }

  /// Strengthens the glow of a pixel `glow` times, in proportion to the part left uncovered, and updates its opacity.
  ///
  /// All channels share one gain, limited where the brightest reaches full, so a glow keeps its hue and does not turn
  /// white.
  fn strengthen([red, green, blue, coverage]: [u8; 4], glow: f32) -> [u8; 4] {
    let brightest: u8 = red.max(green).max(blue);

    if brightest == 0 {
      return [red, green, blue, coverage];
    }

    let full: f32 = f32::from(u8::MAX);
    let gain: f32 = (1.0 + (glow - 1.0) * (full - f32::from(coverage)) / full).min(full / f32::from(brightest));
    let scale = |channel: u8| -> u8 { (f32::from(channel) * gain).round() as u8 };
    let pixel: [u8; 4] = [scale(red), scale(green), scale(blue), coverage];

    [pixel[0], pixel[1], pixel[2], Self::get_opacity(pixel)]
  }

  /// Averages `side` by `side` pixels of `drawn` from `(left, top)` into one pixel of straight alpha.
  ///
  /// Averaging premultiplied colour keeps the black background out of the edges. A filter with negative lobes, as in
  /// `CaptureReducer`, would brighten the outline.
  fn average(drawn: &RgbaImage, (left, top): (u32, u32), side: u32) -> [u8; 4] {
    let mut sums: [u32; 4] = [0; 4];

    for y in top..top + side {
      for x in left..left + side {
        for (sum, channel) in sums.iter_mut().zip(drawn.get_pixel(x, y).0) {
          *sum += u32::from(channel);
        }
      }
    }

    let [red, green, blue, opacity]: [u32; 4] = sums;
    let pixels: u32 = side * side;

    if opacity == 0 {
      return [0; 4];
    }

    // No channel exceeds its pixel's opacity, so the result stays within a byte.
    let straighten = |sum: u32| -> u8 { ((sum * 255 + opacity / 2) / opacity) as u8 };

    [
      straighten(red),
      straighten(green),
      straighten(blue),
      ((opacity + pixels / 2) / pixels) as u8,
    ]
  }

  /// Sharpens each pixel by moving its colour away from its four neighbours' mean by `sharpness` times the difference.
  ///
  /// Neighbours are weighted by opacity, so the background does not affect the outline; opacity is unchanged.
  fn sharpen(picture: &RgbaImage, sharpness: f32) -> RgbaImage {
    RgbaImage::from_fn(picture.width(), picture.height(), |x, y| {
      let Rgba([red, green, blue, opacity]) = *picture.get_pixel(x, y);
      let mut sums: [f32; 3] = [0.0; 3];
      let mut weight: f32 = 0.0;

      for (left, top) in [(x.wrapping_sub(1), y), (x + 1, y), (x, y.wrapping_sub(1)), (x, y + 1)] {
        if let Some(Rgba([red, green, blue, opacity])) = picture.get_pixel_checked(left, top) {
          let opacity: f32 = f32::from(*opacity);

          for (sum, channel) in sums.iter_mut().zip([red, green, blue]) {
            *sum += f32::from(*channel) * opacity;
          }

          weight += opacity;
        }
      }

      if weight == 0.0 {
        return Rgba([red, green, blue, opacity]);
      }

      let crispen = |channel: u8, sum: f32| -> u8 {
        let channel: f32 = f32::from(channel);

        (channel + (channel - sum / weight) * sharpness).round() as u8
      };

      Rgba([
        crispen(red, sums[0]),
        crispen(green, sums[1]),
        crispen(blue, sums[2]),
        opacity,
      ])
    })
  }
}

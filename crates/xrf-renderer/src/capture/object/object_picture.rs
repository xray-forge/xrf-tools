use image::{Rgba, RgbaImage};
use xrf_error::{XrfError, XrfResult};
use xrf_math::glam::UVec2;
use xrf_renderer_contract::RenderCapture;

use crate::capture::object::object_shot::ObjectShot;

/// What an object's shot drew, as a picture cut out of its background.
///
/// A shot is drawn over black with its coverage in alpha, which is its colour premultiplied. A glow, adding light and
/// covering nothing, is as opaque as it is bright, so it lays over any background much as it does over black.
pub struct ObjectPicture;

impl ObjectPicture {
  /// The least opacity taken for seen: less is a glow's faint skirt, which would shrink the object within its picture.
  pub(crate) const LEAST_SEEN: u8 = 24;

  /// The picture `shot` drew, reduced to its pixels, its alpha straight, and crispened as its look asks.
  ///
  /// # Errors
  ///
  /// Returns an error where what was drawn is not the shot's size.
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

  /// The first pixel `drawn` shows the object in and the one past the last, from its top left; none where it shows
  /// nothing.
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

  /// How opaque a drawn pixel is: what covers it, or its brightest channel where a glow alone lights it.
  fn get_opacity([red, green, blue, coverage]: [u8; 4]) -> u8 {
    coverage.max(red).max(green).max(blue)
  }

  /// `pixel` with the glow over what it leaves uncovered `glow` times as strong, and as opaque as it then is bright.
  /// Its channels are scaled together and no further than the brightest reaches full, so a glow grows more opaque but
  /// keeps its hue rather than washing out to white.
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

  /// The pixels of `drawn` a pixel of the picture covers, `side` by `side` from `(left, top)`, as one of straight
  /// alpha: their mean while premultiplied, so an edge takes no black from the background beside it, and by no filter
  /// with negative lobes (`CaptureReducer`), which would brighten the object along its outline.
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

    // No channel is brighter than its pixel is opaque, so none passes the whole.
    let straighten = |sum: u32| -> u8 { ((sum * 255 + opacity / 2) / opacity) as u8 };

    [
      straighten(red),
      straighten(green),
      straighten(blue),
      ((opacity + pixels / 2) / pixels) as u8,
    ]
  }

  /// `picture` with each pixel's colour taken `sharpness` times as far again from the mean of those beside it as it is.
  /// They count by their opacity, so an outline takes nothing from the background, and no opacity changes.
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

//! Expansion of uncompressed DDS surfaces that `image_dds` has no format for.
//!
//! Each layout packs its channels into 8, 16, 24 or 32 bits, as the masks in the header describe. Shipped textures use
//! `A8` alpha-only (the bitmap font atlases), `R5G6B5`, 16-bit alpha-luminance, `X8R8G8B8` and `L8`.

use ddsfile::{Caps2, Dds, PixelFormatFlags};
use xrf_error::{XrfError, XrfResult};
use xrf_image::RgbaImage;
use xrf_job::parallel::prelude::*;

use crate::file::dds_block_layout::DdsBlockLayout;
use crate::mip::dds_mip_chain::DdsMipChain;

/// Decoder [`crate::DdsFile::decode_rgba`] falls back to for a packing `image_dds` refuses.
pub(crate) struct DdsUncompressedDecoder;

impl DdsUncompressedDecoder {
  /// Expands one mip level of an uncompressed surface into RGBA.
  ///
  /// # Errors
  ///
  /// Returns an error when the header declares a layout this cannot expand, the file is a cubemap or volume, or
  /// [`DdsBlockLayout::get_level`] finds no such level.
  pub(crate) fn decode(dds: &Dds, mipmap_level: u32) -> XrfResult<RgbaImage> {
    // A cubemap or volume stores faces or slices one after another, so expanding one would show only its first.
    if dds.header.caps2.intersects(Caps2::CUBEMAP | Caps2::VOLUME) {
      return Err(XrfError::invalid(
        "Cannot expand a cubemap or volume texture as a flat image",
      ));
    }

    let layout: Layout = Layout::from_dds(dds)
      .ok_or_else(|| XrfError::invalid("DDS header declares no uncompressed layout that can be expanded"))?;

    // Read before the image is made, so a header's sides never size it past four times the payload.
    let level: &[u8] = DdsBlockLayout::of_pixels(layout.bytes_per_pixel).get_level(dds, mipmap_level)?;
    let (width, height) = DdsMipChain::level_size(dds.get_width(), dds.get_height(), mipmap_level);
    let mut image: RgbaImage = RgbaImage::new(width, height);
    let pixels: &mut [u8] = &mut image;

    // Rows expand in parallel.
    pixels
      .par_chunks_mut(width as usize * 4)
      .zip(level.par_chunks(width as usize * layout.bytes_per_pixel))
      .for_each(|(row, packed_row)| {
        for (texel, pixel) in row
          .as_chunks_mut::<4>()
          .0
          .iter_mut()
          .zip(packed_row.chunks_exact(layout.bytes_per_pixel))
        {
          // DDS payloads are little endian: the first byte is the least significant part of the pixel.
          let packed: u32 = pixel
            .iter()
            .rev()
            .fold(0, |packed, value| (packed << 8) | u32::from(*value));

          *texel = layout.to_rgba(packed);
        }
      });

    Ok(image)
  }
}

/// Position and width of one channel in a packed pixel.
#[derive(Clone, Copy, Debug)]
struct Channel {
  mask: u32,
  shift: u32,
  maximum: u32,
}

impl Channel {
  /// Creates the channel a mask describes, or returns `None` for a mask that selects no bits.
  fn from_mask(mask: Option<u32>) -> Option<Self> {
    let mask: u32 = mask.filter(|it| *it != 0)?;

    Some(Self {
      mask,
      shift: mask.trailing_zeros(),
      maximum: mask >> mask.trailing_zeros(),
    })
  }

  /// Returns this channel's value in the pixel, widened to eight bits.
  ///
  /// It is scaled with rounding rather than shifted, so five bits of white, `31`, become `255` and not `248`. The
  /// product is `u64`, since a channel may take all 32 bits of the pixel.
  fn sample(&self, pixel: u32) -> u8 {
    let value: u64 = u64::from((pixel & self.mask) >> self.shift);
    let maximum: u64 = u64::from(self.maximum);

    ((value * 255 + maximum / 2) / maximum) as u8
  }
}

/// Mapping of one packed layout to RGBA.
#[derive(Clone, Copy, Debug)]
struct Layout {
  bytes_per_pixel: usize,
  red: Option<Channel>,
  green: Option<Channel>,
  blue: Option<Channel>,
  alpha: Option<Channel>,
  /// Whether the red channel is a luminance that green and blue repeat.
  is_luminance: bool,
}

impl Layout {
  /// Reads the layout a header declares, or returns `None` when this cannot expand it.
  ///
  /// `ddsfile` returns the channel masks only for a header flagged `RGB`, and the bit count only for `RGB` or
  /// `LUMINANCE`. The rest follows from the format: an alpha-only surface's mask covers the whole pixel, and luminance
  /// takes the bits the alpha mask leaves.
  fn from_dds(dds: &Dds) -> Option<Self> {
    let format = &dds.header.spf;

    if format.fourcc.is_some() || dds.header10.is_some() {
      return None;
    }

    let is_luminance: bool = format.flags.contains(PixelFormatFlags::LUMINANCE);
    let is_alpha_only: bool = format.flags.contains(PixelFormatFlags::ALPHA);
    let alpha: Option<Channel> = Channel::from_mask(format.a_bit_mask);

    let bits: u32 = match format.rgb_bit_count {
      Some(bits) => bits,
      // Alpha-only: the pixel is the alpha channel, so it is as wide as the mask.
      None if is_alpha_only => alpha?.mask.ilog2() + 1,
      None => return None,
    };

    if !matches!(bits, 8 | 16 | 24 | 32) {
      return None;
    }

    let luminance: Option<Channel> = if is_luminance {
      // The bits the alpha mask leaves: `L8` takes the whole byte, `A8L8` the low one because alpha holds the high one.
      let covered: u32 = alpha.map_or(0, |channel| channel.mask);

      Channel::from_mask(Some(Self::pixel_mask(bits) & !covered))
    } else {
      Channel::from_mask(format.r_bit_mask)
    };

    Some(Self {
      bytes_per_pixel: (bits / 8) as usize,
      red: luminance,
      green: Channel::from_mask(format.g_bit_mask),
      blue: Channel::from_mask(format.b_bit_mask),
      alpha,
      is_luminance,
    })
  }

  /// Expands one packed pixel.
  fn to_rgba(self, pixel: u32) -> [u8; 4] {
    let alpha: u8 = self.alpha.map_or(u8::MAX, |channel| channel.sample(pixel));

    let Some(red) = self.red else {
      // An alpha-only surface has no colour, and white shows its coverage.
      return [u8::MAX, u8::MAX, u8::MAX, alpha];
    };

    let red: u8 = red.sample(pixel);

    if self.is_luminance {
      return [red, red, red, alpha];
    }

    [
      red,
      self.green.map_or(0, |channel| channel.sample(pixel)),
      self.blue.map_or(0, |channel| channel.sample(pixel)),
      alpha,
    ]
  }

  /// Returns a mask of every bit in a pixel of this width.
  fn pixel_mask(bits: u32) -> u32 {
    if bits >= u32::BITS {
      u32::MAX
    } else {
      (1u32 << bits) - 1
    }
  }
}

#[cfg(test)]
mod tests {
  use std::io::Cursor;

  use ddsfile::Dds;
  use xrf_image::RgbaImage;

  use super::DdsUncompressedDecoder;

  const DDS_MAGIC: u32 = 0x2053_4444;
  const HEADER_SIZE: u32 = 124;
  const FLAG_CAPS_HEIGHT_WIDTH_PIXELFORMAT: u32 = 0x1 | 0x2 | 0x4 | 0x1000;
  const PIXEL_FORMAT_SIZE: u32 = 32;

  fn dds(flags: u32, bits: u32, masks: [u32; 4], payload: &[u8]) -> Dds {
    let mut bytes: Vec<u8> = Vec::new();
    let mut header: [u32; 31] = [0; 31];

    header[0] = HEADER_SIZE;
    header[1] = FLAG_CAPS_HEIGHT_WIDTH_PIXELFORMAT;
    header[2] = 2;
    header[3] = 2;
    header[18] = PIXEL_FORMAT_SIZE;
    header[19] = flags;
    header[21] = bits;
    header[22] = masks[0];
    header[23] = masks[1];
    header[24] = masks[2];
    header[25] = masks[3];
    header[26] = 0x1000;

    bytes.extend_from_slice(&DDS_MAGIC.to_le_bytes());

    for value in header {
      bytes.extend_from_slice(&value.to_le_bytes());
    }

    bytes.extend_from_slice(payload);

    Dds::read(&mut Cursor::new(bytes)).expect("expect the crafted header to parse")
  }

  fn pixels(image: &RgbaImage) -> Vec<[u8; 4]> {
    image.pixels().map(|pixel| pixel.0).collect()
  }

  #[test]
  fn expands_alpha_only_as_coverage_over_white() {
    // `A8` states coverage and no colour. Black would make font glyphs invisible on a black field.
    let image: RgbaImage = DdsUncompressedDecoder::decode(&dds(0x2, 8, [0, 0, 0, 0xff], &[0, 0x80, 0xff, 0x40]), 0)
      .expect("expect A8 to expand");

    assert_eq!(
      pixels(&image),
      vec![
        [255, 255, 255, 0],
        [255, 255, 255, 0x80],
        [255, 255, 255, 0xff],
        [255, 255, 255, 0x40]
      ]
    );
  }

  #[test]
  fn expands_luminance_across_the_colour_channels() {
    let image: RgbaImage = DdsUncompressedDecoder::decode(&dds(0x20000, 8, [0xff, 0, 0, 0], &[0, 0x40, 0x80, 0xff]), 0)
      .expect("expect L8 to expand");

    assert_eq!(
      pixels(&image),
      vec![
        [0, 0, 0, 255],
        [0x40, 0x40, 0x40, 255],
        [0x80, 0x80, 0x80, 255],
        [255, 255, 255, 255]
      ]
    );
  }

  #[test]
  fn widens_a_channel_as_wide_as_the_pixel() {
    // Widening a 32-bit channel must not overflow.
    let payload: Vec<u8> = [0_u32, u32::MAX, 0x8000_0000, 0x7fff_ffff]
      .iter()
      .flat_map(|value| value.to_le_bytes())
      .collect();
    let image: RgbaImage = DdsUncompressedDecoder::decode(&dds(0x20000, 32, [u32::MAX, 0, 0, 0], &payload), 0)
      .expect("expect 32-bit luminance to expand");

    assert_eq!(
      pixels(&image),
      vec![
        [0, 0, 0, 255],
        [255, 255, 255, 255],
        [128, 128, 128, 255],
        [127, 127, 127, 255]
      ]
    );
  }

  #[test]
  fn expands_alpha_luminance_into_grey_with_coverage() {
    // Luminance is in the low byte and alpha in the high one.
    let payload: Vec<u8> = vec![0x00, 0xff, 0x80, 0x80, 0xff, 0x00, 0x40, 0xc0];
    let image: RgbaImage = DdsUncompressedDecoder::decode(&dds(0x20001, 16, [0x00ff, 0, 0, 0xff00], &payload), 0)
      .expect("expect alpha-luminance to expand");

    assert_eq!(
      pixels(&image),
      vec![
        [0, 0, 0, 255],
        [0x80, 0x80, 0x80, 0x80],
        [255, 255, 255, 0],
        [0x40, 0x40, 0x40, 0xc0]
      ]
    );
  }

  #[test]
  fn scales_five_and_six_bit_channels_across_the_whole_range() {
    // Shifting would give 248 for five bits of white.
    let white: u16 = 0xffff;
    let red: u16 = 0xf800;
    let payload: Vec<u8> = [white, red, 0x07e0, 0x001f]
      .iter()
      .flat_map(|it| it.to_le_bytes())
      .collect();
    let image: RgbaImage = DdsUncompressedDecoder::decode(&dds(0x40, 16, [0xf800, 0x07e0, 0x001f, 0], &payload), 0)
      .expect("expect R5G6B5 to expand");

    assert_eq!(
      pixels(&image),
      vec![
        [255, 255, 255, 255],
        [255, 0, 0, 255],
        [0, 255, 0, 255],
        [0, 0, 255, 255]
      ]
    );
  }

  #[test]
  fn reads_a_thirty_two_bit_layout_with_no_alpha_mask_as_opaque() {
    // `X8R8G8B8` has eight unused bits where alpha would be; read as alpha, they would make every pixel transparent.
    let payload: Vec<u8> = vec![
      0x00, 0x00, 0xff, 0x7f, // blue, with rubbish in the unused byte
      0x00, 0xff, 0x00, 0x00, // green
      0xff, 0x00, 0x00, 0xff, // red
      0xff, 0xff, 0xff, 0x00, // white
    ];
    let image: RgbaImage =
      DdsUncompressedDecoder::decode(&dds(0x40, 32, [0x00ff0000, 0x0000ff00, 0x000000ff, 0], &payload), 0)
        .expect("expect X8R8G8B8 to expand");

    assert_eq!(
      pixels(&image),
      vec![
        [255, 0, 0, 255],
        [0, 255, 0, 255],
        [0, 0, 255, 255],
        [255, 255, 255, 255]
      ]
    );
  }

  #[test]
  fn refuses_a_payload_shorter_than_the_level_it_describes() {
    let error =
      DdsUncompressedDecoder::decode(&dds(0x2, 8, [0, 0, 0, 0xff], &[0, 0x80]), 0).expect_err("expect a short payload");

    assert!(error.to_string().contains("needs 4"), "got {error}");
  }

  #[test]
  fn refuses_a_level_larger_than_memory_before_making_its_image() {
    let mut dds: Dds = dds(0x40, 32, [0x00ff0000, 0x0000ff00, 0x000000ff, 0], &[0xff; 16]);

    dds.header.width = 1 << 31;
    dds.header.height = 1 << 31;

    assert!(DdsUncompressedDecoder::decode(&dds, 0).is_err());
  }
}

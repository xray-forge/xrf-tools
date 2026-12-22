use ddsfile::Dds;
use image_dds::ImageFormat;
use xrf_error::{XrfError, XrfResult};

use crate::mip::dds_mip_chain::DdsMipChain;

/// How a layout stores its texels: in square blocks, row of blocks after row of blocks, a plain pixel being a block of
/// one texel. The one rule the decoders, the patcher and the encoder size their pieces and find a level by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct DdsBlockLayout {
  /// Texels along one edge of a block.
  side: u32,
  /// Bytes a block takes.
  pub(crate) bytes: usize,
}

impl DdsBlockLayout {
  /// Texels along one edge of a compressed block.
  pub(crate) const SIDE: u32 = 4;

  /// A block of BC1 or BC4: two endpoints and sixteen two-bit indices, or one channel's equivalent.
  pub(crate) const NARROW: Self = Self {
    side: Self::SIDE,
    bytes: 8,
  };

  /// A block of every other compressed family: BC2, BC3, BC5, BC6H and BC7.
  pub(crate) const WIDE: Self = Self {
    side: Self::SIDE,
    bytes: 16,
  };

  /// The layout of plain pixels of `bytes` each.
  pub(crate) const fn of_pixels(bytes: usize) -> Self {
    Self { side: 1, bytes }
  }

  /// The blocks of a block-compressed format, or `None` for any other format.
  pub(crate) fn of_compressed(format: ImageFormat) -> Option<Self> {
    use ImageFormat as F;

    match format {
      F::BC1RgbaUnorm | F::BC1RgbaUnormSrgb | F::BC4RUnorm | F::BC4RSnorm => Some(Self::NARROW),
      F::BC2RgbaUnorm
      | F::BC2RgbaUnormSrgb
      | F::BC3RgbaUnorm
      | F::BC3RgbaUnormSrgb
      | F::BC5RgUnorm
      | F::BC5RgSnorm
      | F::BC6hRgbUfloat
      | F::BC6hRgbSfloat
      | F::BC7RgbaUnorm
      | F::BC7RgbaUnormSrgb => Some(Self::WIDE),
      _ => None,
    }
  }

  /// Bytes one row of blocks takes across an image `width` texels wide.
  pub(crate) fn row_bytes(self, width: u32) -> usize {
    width.div_ceil(self.side) as usize * self.bytes
  }

  /// Bytes an image of `width` by `height` texels takes, for one already in memory.
  pub(crate) fn image_bytes(self, width: u32, height: u32) -> usize {
    height.div_ceil(self.side) as usize * self.row_bytes(width)
  }

  /// The bytes of one mip level of a flat texture stored in this layout, where each level follows the larger one above
  /// it. A header stating no levels still holds its base.
  ///
  /// # Errors
  ///
  /// Returns an error when the texture has no such level, or its payload ends before the level does.
  pub(crate) fn get_level(self, dds: &Dds, level: u32) -> XrfResult<&[u8]> {
    let levels: u32 = dds.get_num_mipmap_levels().max(1);

    if level >= levels {
      return Err(XrfError::invalid(format!(
        "DDS carries {levels} mipmap levels, so level {level} cannot be read"
      )));
    }

    let start: u128 = (0..level).map(|above| self.level_bytes(dds, above)).sum();
    let end: u128 = start + self.level_bytes(dds, level);

    usize::try_from(start)
      .ok()
      .zip(usize::try_from(end).ok())
      .and_then(|(start, end)| dds.data.get(start..end))
      .ok_or_else(|| {
        XrfError::invalid(format!(
          "DDS payload holds {} bytes, and mipmap level {level} needs {end}",
          dds.data.len()
        ))
      })
  }

  /// Bytes the header gives one level, in `u128` since no product of two of its sides, nor a sum of levels, wraps there.
  fn level_bytes(self, dds: &Dds, level: u32) -> u128 {
    let (width, height): (u32, u32) = DdsMipChain::level_size(dds.get_width(), dds.get_height(), level);

    u128::from(width.div_ceil(self.side)) * u128::from(height.div_ceil(self.side)) * self.bytes as u128
  }
}

#[cfg(test)]
mod tests {
  use ddsfile::{D3DFormat, Dds, NewD3dParams};

  use super::DdsBlockLayout;

  /// A header of 8x4 texels in three levels over a payload counting up from nought.
  fn dds(payload: u8) -> Dds {
    let mut dds: Dds = Dds::new_d3d(NewD3dParams {
      height: 4,
      width: 8,
      depth: None,
      format: D3DFormat::A8,
      mipmap_levels: Some(3),
      caps2: None,
    })
    .expect("expect the test DDS to be constructible");

    dds.data = (0..payload).collect();

    dds
  }

  #[test]
  fn finds_each_level_after_the_larger_ones() {
    // 8x4, 4x2 and 2x1 texels: two bytes each as pixels; two blocks, one and one as compressed.
    for (layout, ranges) in [
      (DdsBlockLayout::of_pixels(2), [0..64, 64..80, 80..84]),
      (DdsBlockLayout::NARROW, [0..16, 16..24, 24..32]),
    ] {
      let dds: Dds = dds(84);

      for (level, range) in (0..).zip(ranges) {
        assert_eq!(
          layout.get_level(&dds, level).expect("expect the level to be found"),
          &dds.data[range],
          "{layout:?} level {level}"
        );
      }
    }
  }

  #[test]
  fn refuses_a_level_the_file_does_not_hold() {
    let layout: DdsBlockLayout = DdsBlockLayout::of_pixels(1);
    let missing = layout.get_level(&dds(42), 3).expect_err("expect no fourth level");
    let short = layout.get_level(&dds(41), 2).expect_err("expect a level cut short");

    assert!(missing.to_string().contains("carries 3 mipmap levels"), "got {missing}");
    assert!(short.to_string().contains("needs 42"), "got {short}");
  }

  #[test]
  fn reads_the_base_of_a_header_stating_no_levels() {
    let mut dds: Dds = dds(32);

    dds.header.mip_map_count = Some(0);

    assert!(DdsBlockLayout::of_pixels(1).get_level(&dds, 0).is_ok());
    assert!(DdsBlockLayout::of_pixels(1).get_level(&dds, 1).is_err());
  }

  #[test]
  fn refuses_sides_whose_bytes_pass_what_a_machine_counts() {
    let mut dds: Dds = dds(32);

    dds.header.width = 1 << 31;
    dds.header.height = 1 << 31;

    // Four bytes a pixel make the base 2^64 bytes, which 64 bits would count as none.
    let error = DdsBlockLayout::of_pixels(4)
      .get_level(&dds, 0)
      .expect_err("expect the base to be refused");

    assert!(error.to_string().contains("needs 18446744073709551616"), "got {error}");
  }
}

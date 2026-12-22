//! Paints patches over the base level of a texture of one level, touching only the blocks they change.

use ddsfile::{Dds, Header};
use image::{RgbaImage, imageops};
use image_dds::{ImageFormat, Quality, Surface};
use xrf_error::{MapXrfErr, XrfError, XrfResult};
use xrf_job::parallel::prelude::*;
use xrf_math::Rect;

use crate::encode::dds_encoding::DdsEncoding;
use crate::file::dds_base_patch::DdsBasePatch;
use crate::file::dds_block_layout::DdsBlockLayout;
use crate::file::dds_file::DdsFile;

/// Where one block of a patched level comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DdsBlockSource {
  /// The bytes of the level's block at this column and row of blocks: its own where no patch touches it and the level
  /// shows the same pixels of it, or one a move carries whole along block boundaries.
  Copied { column: u32, row: u32 },
  /// Encoded again from the painted pixels: a patch cuts through it, clears it, or carries it off the block grid.
  Encoded,
}

/// What [`DdsFile::patch_base_sized`] does. A block-compressed level keeps the bytes of every block no patch changes
/// and of every block a move carries whole between block boundaries, so a sheet whose slots move by whole blocks is
/// written back without one block encoded anew; only the blocks a patch cuts through or clears are, and those a new
/// size cuts short or adds. Any other layout is encoded again whole, as its pixels are what it stores. The header
/// changes only in the level's size.
pub(crate) struct DdsBasePatcher<'a> {
  dds: &'a Dds,
  patches: &'a [DdsBasePatch],
  /// The level at its new size with every patch painted.
  painted: RgbaImage,
  encoding: DdsEncoding,
  /// The level's size as it was.
  read_width: u32,
  read_height: u32,
  width: u32,
  height: u32,
}

impl<'a> DdsBasePatcher<'a> {
  /// How blocks encoded anew are encoded, as every sheet writer here encodes them.
  const QUALITY: Quality = Quality::Slow;

  /// The patches of a flat texture of one level whose level decodes to `base`, onto a level `width` by `height` pixels
  /// from its top left.
  ///
  /// # Errors
  ///
  /// Returns an error for a cube, an array, a volume or a texture with mip levels, whose other levels and layers a
  /// patch of the base would leave telling another story; for a layout this crate cannot name; for a new level of no
  /// texels; and where `base` is not the level's size or a patch lies off it.
  pub(crate) fn new(
    dds: &'a Dds,
    base: &RgbaImage,
    patches: &'a [DdsBasePatch],
    width: u32,
    height: u32,
  ) -> XrfResult<Self> {
    let surface: Surface<&[u8]> = Surface::from_dds(dds).map_invalid_err()?;

    if surface.layers != 1 || surface.depth != 1 || surface.mipmaps != 1 {
      return Err(XrfError::invalid(format!(
        "Only a flat texture of one level is patched, not one of {} layer(s), {} slice(s) and {} level(s)",
        surface.layers, surface.depth, surface.mipmaps
      )));
    }

    if base.dimensions() != (surface.width, surface.height) {
      return Err(XrfError::invalid(format!(
        "A level of {}x{} pixels was given for a texture of {}x{}",
        base.width(),
        base.height(),
        surface.width,
        surface.height
      )));
    }

    if width == 0 || height == 0 {
      return Err(XrfError::invalid(format!(
        "A texture cannot be cut to {width}x{height} pixels"
      )));
    }

    let encoding: DdsEncoding = DdsEncoding::new(surface.image_format, Self::QUALITY);

    Ok(Self {
      dds,
      patches,
      painted: DdsBasePatch::paint_sized(base, width, height, patches)?,
      // BC1's alpha below half cut out, so a cleared pixel reads transparent as it did.
      encoding: if surface.image_format == ImageFormat::BC1RgbaUnorm {
        encoding.with_cut_out()
      } else {
        encoding
      },
      read_width: surface.width,
      read_height: surface.height,
      width,
      height,
    })
  }

  /// The texture with every patch painted.
  ///
  /// # Errors
  ///
  /// Returns an error when the payload is short of the level, or the encoder refuses the pixels.
  pub(crate) fn patch(&self) -> XrfResult<DdsFile> {
    let data: Vec<u8> = match DdsBlockLayout::of_compressed(self.encoding.format) {
      Some(layout) => self.patch_blocks(layout)?,
      None => self.encoding.encode_level(&self.painted)?,
    };
    let mut header: Header = self.dds.header.clone();
    let bytes: u32 = u32::try_from(data.len()).map_invalid_err()?;

    header.width = self.width;
    header.height = self.height;
    header.linear_size = header.linear_size.map(|_| bytes);
    header.pitch = header.pitch.map(|_| bytes / self.height.max(1));

    DdsFile::from_encoded(Dds {
      header,
      header10: self.dds.header10.clone(),
      data,
    })
  }

  /// The level's payload with the blocks every patch changes written anew, on every worker a row of blocks at a time.
  fn patch_blocks(&self, layout: DdsBlockLayout) -> XrfResult<Vec<u8>> {
    let read_row_bytes: usize = layout.row_bytes(self.read_width);
    let original: &[u8] = layout.get_level(self.dds, 0)?;
    let mut data: Vec<u8> = vec![0; layout.image_bytes(self.width, self.height)];

    data
      .par_chunks_mut(layout.row_bytes(self.width))
      .enumerate()
      .try_for_each(|(row, blocks)| {
        self.patch_row(original, read_row_bytes, blocks, u32::try_from(row).map_invalid_err()?)
      })?;

    Ok(data)
  }

  /// Writes one row of blocks into `blocks`, copying from `original`, whose rows of blocks take `read_row_bytes`.
  fn patch_row(&self, original: &[u8], read_row_bytes: usize, blocks: &mut [u8], row: u32) -> XrfResult {
    let side: u32 = DdsBlockLayout::SIDE;
    let row_bytes: usize = blocks.len();
    let columns: u32 = self.width.div_ceil(side);
    let block_bytes: usize = row_bytes / columns as usize;
    let sources: Vec<DdsBlockSource> = (0..columns).map(|column| self.find_source(column, row)).collect();

    for (column, source) in sources.iter().enumerate() {
      if let DdsBlockSource::Copied {
        column: from,
        row: from_row,
      } = *source
      {
        let start: usize = from_row as usize * read_row_bytes + from as usize * block_bytes;

        blocks[column * block_bytes..][..block_bytes].copy_from_slice(&original[start..][..block_bytes]);
      }
    }

    let Some(first) = sources.iter().position(|source| *source == DdsBlockSource::Encoded) else {
      return Ok(());
    };
    let last: usize = sources
      .iter()
      .rposition(|source| *source == DdsBlockSource::Encoded)
      .unwrap_or(first);
    let x: u32 = u32::try_from(first).map_invalid_err()? * side;
    let y: u32 = row * side;
    let width: u32 = (u32::try_from(last + 1).map_invalid_err()? * side).min(self.width) - x;
    let encoded: Vec<u8> = self
      .encoding
      .encode_level(&imageops::crop_imm(&self.painted, x, y, width, side.min(self.height - y)).to_image())?;

    for (offset, source) in sources[first..=last].iter().enumerate() {
      if *source == DdsBlockSource::Encoded {
        blocks[(first + offset) * block_bytes..][..block_bytes]
          .copy_from_slice(&encoded[offset * block_bytes..][..block_bytes]);
      }
    }

    Ok(())
  }

  /// Where the block at `column` and `row` comes from, as the topmost patch reaching it says.
  fn find_source(&self, column: u32, row: u32) -> DdsBlockSource {
    let side: u32 = DdsBlockLayout::SIDE;
    let x: u32 = column * side;
    let y: u32 = row * side;
    let block: Rect<u32> = Rect::new(x, y, side.min(self.width - x), side.min(self.height - y));

    let Some(patch) = self
      .patches
      .iter()
      .rev()
      .find(|patch| patch.get_target().intersect(&block).is_some())
    else {
      // Kept where the level read held the same pixels of it: a new size neither cuts it short nor uncovers it.
      let read: Option<Rect<u32>> = (x < self.read_width && y < self.read_height)
        .then(|| Rect::new(x, y, side.min(self.read_width - x), side.min(self.read_height - y)));

      return if read == Some(block) {
        DdsBlockSource::Copied { column, row }
      } else {
        DdsBlockSource::Encoded
      };
    };

    match *patch {
      // A block cut short by the level's edge carries the padding of its own place, which no other place shares.
      DdsBasePatch::Moved { from, x: to_x, y: to_y }
        if patch.get_target().intersect(&block) == Some(block)
          && block.width == side
          && block.height == side
          && from.x.abs_diff(to_x) % side == 0
          && from.y.abs_diff(to_y) % side == 0 =>
      {
        DdsBlockSource::Copied {
          column: (x - to_x + from.x) / side,
          row: (y - to_y + from.y) / side,
        }
      }
      _ => DdsBlockSource::Encoded,
    }
  }
}

#[cfg(test)]
mod tests {
  use std::sync::Arc;

  use image::{Rgba, RgbaImage};
  use image_dds::{ImageFormat, Quality};
  use xrf_error::XrfResult;
  use xrf_math::Rect;

  use crate::encode::dds_encoding::DdsEncoding;
  use crate::file::dds_base_patch::DdsBasePatch;
  use crate::file::dds_file::DdsFile;
  use crate::mip::dds_mip_chain::DdsMipChain;
  use crate::mip::dds_mip_filter::DdsMipFilter;
  use crate::mip::dds_mipmaps::DdsMipmaps;

  /// Bytes of one BC3 block.
  const BLOCK: usize = 16;

  /// A 16x8 picture of flat 8x4 tiles in colours BC3 stores exactly, so every block it encodes decodes as painted.
  fn tiles() -> RgbaImage {
    const COLOURS: [Rgba<u8>; 4] = [
      Rgba([255, 0, 0, 255]),
      Rgba([0, 0, 255, 255]),
      Rgba([255, 255, 255, 255]),
      Rgba([0, 0, 0, 255]),
    ];

    RgbaImage::from_fn(16, 8, |x, y| COLOURS[((x / 8) + (y / 4) * 2) as usize])
  }

  fn encode(image: &RgbaImage, mipmaps: DdsMipmaps) -> XrfResult<DdsFile> {
    DdsEncoding::new(ImageFormat::BC3RgbaUnorm, Quality::Fast).encode(&DdsMipChain::build(image.clone(), mipmaps)?)
  }

  fn block(file: &DdsFile, column: usize, row: usize) -> &[u8] {
    &file.get_data()[(row * 4 + column) * BLOCK..][..BLOCK]
  }

  #[test]
  fn carries_blocks_moved_along_block_boundaries_byte_for_byte() -> XrfResult {
    let file: DdsFile = encode(&tiles(), DdsMipmaps::Disabled)?;
    let patched: DdsFile = file.patch_base(&[
      DdsBasePatch::Cleared {
        rect: Rect::new(0, 0, 8, 4),
      },
      DdsBasePatch::Moved {
        from: Rect::new(0, 0, 8, 4),
        x: 8,
        y: 4,
      },
    ])?;

    // Carried, then left alone.
    assert_eq!(block(&patched, 2, 1), block(&file, 0, 0));
    assert_eq!(block(&patched, 3, 1), block(&file, 1, 0));
    assert_eq!(block(&patched, 2, 0), block(&file, 2, 0));
    assert_eq!(block(&patched, 0, 1), block(&file, 0, 1));
    assert_eq!(patched.decode_rgba(0)?.get_pixel(0, 0), &Rgba([0; 4]));

    Ok(())
  }

  #[test]
  fn encodes_again_only_the_blocks_a_move_cuts_through() -> XrfResult {
    let file: DdsFile = encode(&tiles(), DdsMipmaps::Disabled)?;
    let patches: [DdsBasePatch; 1] = [DdsBasePatch::Moved {
      from: Rect::new(0, 0, 8, 4),
      x: 2,
      y: 4,
    }];
    let patched: DdsFile = file.patch_base(&patches)?;

    assert_eq!(patched.decode_rgba(0)?, DdsBasePatch::paint(&tiles(), &patches)?);
    assert_eq!(block(&patched, 3, 1), block(&file, 3, 1));
    assert_eq!(block(&patched, 0, 0), block(&file, 0, 0));

    Ok(())
  }

  #[test]
  fn paints_a_picture_over_the_blocks_it_covers_alone() -> XrfResult {
    let file: DdsFile = encode(&tiles(), DdsMipmaps::Disabled)?;
    let picture: RgbaImage = RgbaImage::from_pixel(8, 4, Rgba([0, 0, 0, 255]));
    let patched: DdsFile = file.patch_base(&[DdsBasePatch::Painted {
      image: Arc::new(picture),
      x: 8,
      y: 0,
    }])?;

    assert_eq!(patched.decode_rgba(0)?.get_pixel(12, 2), &Rgba([0, 0, 0, 255]));
    assert_eq!(block(&patched, 0, 0), block(&file, 0, 0));
    assert_eq!(block(&patched, 2, 1), block(&file, 2, 1));

    Ok(())
  }

  #[test]
  fn keeps_every_block_a_new_size_neither_cuts_nor_uncovers_byte_for_byte() -> XrfResult {
    let file: DdsFile = encode(&tiles(), DdsMipmaps::Disabled)?;
    let grown: DdsFile = file.patch_base_sized(24, 8, &[])?;
    let shrunk: DdsFile = file.patch_base_sized(8, 4, &[])?;
    let grown_block = |column: usize, row: usize| &grown.get_data()[(row * 6 + column) * BLOCK..][..BLOCK];

    assert_eq!((grown.metadata().width, grown.metadata().height), (24, 8));
    assert_eq!(grown_block(3, 1), block(&file, 3, 1));
    assert_eq!(grown.decode_rgba(0)?.get_pixel(20, 6), &Rgba([0; 4]));
    assert_eq!(shrunk.get_data(), [block(&file, 0, 0), block(&file, 1, 0)].concat());
    assert!(
      file
        .patch_base_sized(
          8,
          4,
          &[DdsBasePatch::Cleared {
            rect: Rect::new(8, 0, 4, 4)
          }]
        )
        .is_err()
    );

    Ok(())
  }

  #[test]
  fn refuses_a_texture_with_levels_and_a_patch_off_the_level() -> XrfResult {
    let outside: [DdsBasePatch; 1] = [DdsBasePatch::Cleared {
      rect: Rect::new(12, 0, 8, 4),
    }];

    assert!(
      encode(&tiles(), DdsMipmaps::Filtered(DdsMipFilter::Box))?
        .patch_base(&[])
        .is_err()
    );
    assert!(encode(&tiles(), DdsMipmaps::Disabled)?.patch_base(&outside).is_err());

    Ok(())
  }

  #[test]
  fn refuses_a_new_size_of_no_texels() -> XrfResult {
    let file: DdsFile = encode(&tiles(), DdsMipmaps::Disabled)?;

    assert!(file.patch_base_sized(0, 8, &[]).is_err());
    assert!(file.patch_base_sized(16, 0, &[]).is_err());

    Ok(())
  }
}

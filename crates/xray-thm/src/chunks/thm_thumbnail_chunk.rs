use std::io::Write;

use serde::{Deserialize, Serialize};
use xray_chunk::{CHUNK_ID_COMPRESSED_MASK, CHUNK_ID_MASK, ChunkDataSource, ChunkReader, ChunkWriter};
use xray_lzhuf::{LzhufDecoder, LzhufEncoder};
use xrf_error::{XrfError, XrfResult};
use xrf_image::{Rgba, RgbaImage};

/// Preview picture of a thumbnail, `THM_CHUNK_DATA` in the engine (`ETextureParams.h`).
///
/// The SDK stores `THUMB_WIDTH` by `THUMB_HEIGHT` `D3DCOLOR`s, bottom row first, compressed with `_compressLZ`
/// (`EObjectThumbnail::Save`). Only older SDKs wrote one into a texture descriptor.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThmThumbnailChunk {
  /// Whether the payload is the engine's compressed stream, the only form known in shipped files.
  pub is_compressed: bool,
  /// Payload exactly as stored.
  pub data: Vec<u8>,
}

impl ThmThumbnailChunk {
  pub const CHUNK_ID: u32 = 0x0811;

  /// Width and height of the preview in texels, `THUMB_WIDTH` and `THUMB_HEIGHT`.
  pub const SIZE: u32 = 128;

  /// Decodes the preview into a picture, top row first.
  ///
  /// # Errors
  ///
  /// Returns an error when a compressed payload does not decode, or the picture is not [`Self::SIZE`] square.
  pub fn decode(&self) -> XrfResult<RgbaImage> {
    let bytes: Vec<u8> = if self.is_compressed {
      LzhufDecoder::decompress(&self.data)?
    } else {
      self.data.clone()
    };
    let expected: usize = Self::SIZE as usize * Self::SIZE as usize * 4;

    if bytes.len() != expected {
      return Err(XrfError::invalid(format!(
        "Thumbnail preview holds {} bytes, not the {expected} of a {}x{} picture",
        bytes.len(),
        Self::SIZE,
        Self::SIZE
      )));
    }

    Ok(RgbaImage::from_fn(Self::SIZE, Self::SIZE, |x, y| {
      let offset: usize = ((Self::SIZE - 1 - y) * Self::SIZE + x) as usize * 4;
      let [blue, green, red, alpha]: [u8; 4] = bytes[offset..offset + 4].try_into().expect("four bytes a texel");

      Rgba([red, green, blue, alpha])
    }))
  }

  /// Encodes `picture` as a compressed preview, as the SDK writes an object's or a group's.
  ///
  /// # Errors
  ///
  /// Returns an error when the picture is not [`Self::SIZE`] square.
  pub fn encode(picture: &RgbaImage) -> XrfResult<Self> {
    if picture.dimensions() != (Self::SIZE, Self::SIZE) {
      return Err(XrfError::invalid(format!(
        "Thumbnail preview is {}x{}, not the {}x{} the SDK draws",
        picture.width(),
        picture.height(),
        Self::SIZE,
        Self::SIZE
      )));
    }

    let bytes: Vec<u8> = (0..Self::SIZE)
      .rev()
      .flat_map(|y| (0..Self::SIZE).map(move |x| (x, y)))
      .flat_map(|(x, y)| {
        let [red, green, blue, alpha] = picture.get_pixel(x, y).0;

        [blue, green, red, alpha]
      })
      .collect();

    Ok(Self {
      is_compressed: true,
      data: LzhufEncoder::compress(&bytes)?,
    })
  }

  /// Returns whether a chunk id names this chunk, with or without the compression mark.
  pub const fn matches(id: u32) -> bool {
    id & CHUNK_ID_MASK == Self::CHUNK_ID
  }

  /// Reads the payload of a chunk found under `id`, whose compression mark says whether it is compressed.
  pub fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>, id: u32) -> XrfResult<Self> {
    Ok(Self {
      is_compressed: id & CHUNK_ID_COMPRESSED_MASK != 0,
      data: reader.read_remaining()?,
    })
  }

  /// Returns the id this chunk is written under, with the compression mark where it is compressed.
  pub const fn to_chunk_id(&self) -> u32 {
    if self.is_compressed {
      Self::CHUNK_ID | CHUNK_ID_COMPRESSED_MASK
    } else {
      Self::CHUNK_ID
    }
  }

  /// Writes the payload as stored, without encoding it again.
  pub fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    writer.write_all(&self.data)?;

    Ok(())
  }
}

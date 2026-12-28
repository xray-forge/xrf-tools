use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xrf_error::XrfResult;

use crate::texture::thm_format::ThmFormat;
use crate::texture::thm_mip_filter::ThmMipFilter;
use crate::texture::thm_texture_flags::ThmTextureFlags;
use crate::texture::thm_texture_type::ThmTextureType;

/// Conversion parameters of a texture, `THM_CHUNK_TEXTUREPARAM` in the engine (`ETextureParams.cpp:68`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThmTextureParamChunk {
  pub format: ThmFormat,
  pub flags: ThmTextureFlags,
  pub border_color: u32,
  pub fade_color: u32,
  pub fade_amount: u32,
  pub mip_filter: ThmMipFilter,
  pub width: u32,
  pub height: u32,
}

impl ThmTextureParamChunk {
  pub const CHUNK_ID: u32 = 0x0812;

  /// Applies the changes the SDK's editor makes for `texture_type`, `STextureParams::OnTypeChange`.
  ///
  /// It clears the type's flags, then sets others, then sets the format and mip filter where the type has its own.
  pub fn apply_texture_type(&mut self, texture_type: ThmTextureType) {
    self.flags = self
      .flags
      .without_all(texture_type.get_cleared_flags())
      .with_all(texture_type.get_set_flags());

    if let Some(format) = texture_type.get_format() {
      self.format = format;
    }

    if let Some(mip_filter) = texture_type.get_mip_filter() {
      self.mip_filter = mip_filter;
    }
  }
}

impl Default for ThmTextureParamChunk {
  /// Uses the values `STextureParams::STextureParams` gives a new descriptor (`ETextureParams.h`).
  fn default() -> Self {
    Self {
      format: ThmFormat::default(),
      flags: ThmTextureFlags::DEFAULT,
      border_color: 0,
      fade_color: 0,
      fade_amount: 0,
      mip_filter: ThmMipFilter::default(),
      width: 0,
      height: 0,
    }
  }
}

impl ChunkReadWrite for ThmTextureParamChunk {
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    Ok(Self {
      format: ThmFormat::from(reader.read_u32()?),
      flags: ThmTextureFlags::from(reader.read_u32()?),
      border_color: reader.read_u32()?,
      fade_color: reader.read_u32()?,
      fade_amount: reader.read_u32()?,
      mip_filter: ThmMipFilter::from(reader.read_u32()?),
      width: reader.read_u32()?,
      height: reader.read_u32()?,
    })
  }

  fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    writer.write_u32(self.format.into())?;
    writer.write_u32(self.flags.raw())?;
    writer.write_u32(self.border_color)?;
    writer.write_u32(self.fade_color)?;
    writer.write_u32(self.fade_amount)?;
    writer.write_u32(self.mip_filter.into())?;
    writer.write_u32(self.width)?;
    writer.write_u32(self.height)?;

    Ok(())
  }
}

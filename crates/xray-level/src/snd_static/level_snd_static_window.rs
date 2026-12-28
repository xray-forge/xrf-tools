use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xrf_error::XrfResult;

/// Range of time of a static sound, in milliseconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelSndStaticWindow {
  pub from: u32,
  pub to: u32,
}

impl LevelSndStaticWindow {
  /// Bytes a window occupies.
  pub const SERIALIZED_SIZE: u64 = 4 + 4;

  /// Returns whether either end of the window is non-zero.
  pub const fn is_bounded(&self) -> bool {
    self.from != 0 || self.to != 0
  }
}

impl ChunkReadWrite for LevelSndStaticWindow {
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    Ok(Self {
      from: reader.read_u32()?,
      to: reader.read_u32()?,
    })
  }

  fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    writer.write_u32(self.from)?;
    writer.write_u32(self.to)?;

    Ok(())
  }
}

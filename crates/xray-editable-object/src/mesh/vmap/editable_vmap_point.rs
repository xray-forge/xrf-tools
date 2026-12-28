use xray_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xrf_error::XrfResult;

/// Reference to one vertex map entry, `st_VMapPt`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EditableVMapPoint {
  /// Index into the mesh's vertex maps.
  pub vmap: u32,
  /// Index into that map's entries.
  pub index: u32,
}

impl EditableVMapPoint {
  /// Size of two `int`s.
  pub const SIZE: u64 = 2 * 4;
}

impl ChunkReadWrite for EditableVMapPoint {
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    Ok(Self {
      vmap: reader.read_u32()?,
      index: reader.read_u32()?,
    })
  }

  fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    writer.write_u32(self.vmap)?;
    writer.write_u32(self.index)?;

    Ok(())
  }
}

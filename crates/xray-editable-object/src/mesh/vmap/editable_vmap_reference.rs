use xray_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xrf_bytes::FormatWidth;
use xrf_error::XrfResult;

use crate::mesh::vmap::editable_vmap_point::EditableVMapPoint;

/// Vertex map entries of one face corner, `st_VMapPtLst`: its UV, then a weight per bone that moves it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EditableVMapReference {
  /// Entries, at most 255 because the count is a byte.
  pub points: Vec<EditableVMapPoint>,
}

impl EditableVMapReference {
  /// Size of an empty list, its count byte.
  pub const MIN_SERIALIZED_SIZE: u64 = 1;
}

impl ChunkReadWrite for EditableVMapReference {
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let count: u8 = reader.read_u8()?;
    let mut points: Vec<EditableVMapPoint> =
      reader.reserve_declared(count.into(), EditableVMapPoint::SIZE, "vertex map points")?;

    for _ in 0..count {
      points.push(reader.read_xr()?);
    }

    Ok(Self { points })
  }

  fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    writer.write_u8(u8::narrow(self.points.len(), "Vertex map points")?)?;

    for point in &self.points {
      point.write(writer)?;
    }

    Ok(())
  }
}

use xray_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xrf_bytes::FormatWidth;
use xrf_error::XrfResult;

/// Faces of a mesh covered by one surface, an entry of `EMESH_CHUNK_SFACE`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditableSurfaceFaces {
  /// Name of the object's surface.
  pub surface: String,
  /// Indices into the mesh's faces, in stored order; the SDK sorts them on load.
  pub faces: Vec<u32>,
}

impl EditableSurfaceFaces {
  /// Size of an entry with an empty name and no faces.
  pub const MIN_SERIALIZED_SIZE: u64 = 1 + 4;
}

impl ChunkReadWrite for EditableSurfaceFaces {
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let surface: String = reader.read_w1251_string()?;
    let count: u32 = reader.read_u32()?;
    let faces: Vec<u32> = reader.read_records(count.into(), "surface faces")?;

    Ok(Self { surface, faces })
  }

  fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    writer.write_w1251_string(&self.surface)?;
    writer.write_u32(u32::narrow(self.faces.len(), "Surface faces")?)?;
    writer.write_records(&self.faces)
  }
}

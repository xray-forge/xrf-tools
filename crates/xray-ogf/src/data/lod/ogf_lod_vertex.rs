use xray_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xrf_error::XrfResult;
use xrf_math::{Vector2d, Vector3d};

/// One corner of an impostor facet, `FLOD::_vertex`: its level position, its place in the level's impostor atlas, and
/// its baked light.
#[derive(Clone, Debug, PartialEq)]
pub struct OgfLodVertex {
  pub position: Vector3d,
  pub texture_coordinate: Vector2d,
  /// `D3DCOLOR`: the baked colour, and the hemisphere term in the alpha byte.
  pub rgb_hemi: u32,
  pub sun: u8,
  /// Struct padding after the sun byte, which xrLC leaves uninitialized. Kept so the vertex writes back as read.
  pub padding: [u8; Self::PADDING],
}

impl OgfLodVertex {
  /// Bytes of the struct on disk, padding included, since `FLOD::Load` reads the facets as a block.
  pub const SIZE: usize = 28;

  /// Padding bytes after the sun byte.
  pub const PADDING: usize = 3;
}

impl ChunkReadWrite for OgfLodVertex {
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    Ok(Self {
      position: reader.read_xr()?,
      texture_coordinate: reader.read_xr()?,
      rgb_hemi: reader.read_u32()?,
      sun: reader.read_u8()?,
      padding: [reader.read_u8()?, reader.read_u8()?, reader.read_u8()?],
    })
  }

  fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    writer.write_xr(&self.position)?;
    writer.write_xr(&self.texture_coordinate)?;
    writer.write_u32(self.rgb_hemi)?;
    writer.write_u8(self.sun)?;

    for byte in self.padding {
      writer.write_u8(byte)?;
    }

    Ok(())
  }
}

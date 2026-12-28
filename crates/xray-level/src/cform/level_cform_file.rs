use std::path::Path;

use serde::{Deserialize, Serialize};
use xray_chunk::{
  ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter, InMemoryChunkDataSource, XrayRead, XrayWrite,
};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{File, open_file};
use xrf_math::Aabb;

use crate::cform::level_cform_geometry::LevelCformGeometry;
use crate::cform::level_cform_materials::LevelCformMaterials;

/// Header of a `level.cform`, `hdrCFORM`.
///
/// The file is not chunked: `CObjectSpace` reads this structure from its first 36 bytes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelCformHeader {
  pub version: u32,
  pub vertex_count: u32,
  pub face_count: u32,
  /// Box every vertex lies in, `aabb`.
  pub bounds: Aabb,
}

impl LevelCformHeader {
  /// Byte size of the header as laid out by the engine.
  pub const SIZE: u64 = 36;

  /// `CFORM_CURRENT_VERSION`, the only version the engine reads.
  pub const CURRENT_VERSION: u32 = 4;

  /// Creates the header of `geometry` as xrLC writes it (`xrBuildCForm.cpp`): the current version, the counts and the
  /// box.
  ///
  /// # Errors
  ///
  /// Returns an error for a form with no vertex, or with more vertices or faces than a 32-bit count holds.
  pub fn of(geometry: &LevelCformGeometry) -> XrfResult<Self> {
    let count = |count: usize, what: &str| -> XrfResult<u32> {
      u32::try_from(count)
        .map_err(|_| XrfError::invalid(format!("A collision form holds {count} {what}, past 32-bit counts")))
    };

    Ok(Self {
      version: Self::CURRENT_VERSION,
      vertex_count: count(geometry.get_vertices().len(), "vertices")?,
      face_count: count(geometry.get_faces().len(), "faces")?,
      bounds: Aabb::from_points(geometry.get_vertices())
        .ok_or_else(|| XrfError::invalid("A collision form of no vertex has no box"))?,
    })
  }
}

impl ChunkReadWrite for LevelCformHeader {
  /// Reads the header.
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    Ok(Self {
      version: reader.read_u32()?,
      vertex_count: reader.read_u32()?,
      face_count: reader.read_u32()?,
      bounds: reader.read_xr()?,
    })
  }

  /// Writes the header.
  fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    writer.write_u32(self.version)?;
    writer.write_u32(self.vertex_count)?;
    writer.write_u32(self.face_count)?;
    writer.write_xr(&self.bounds)?;

    Ok(())
  }
}

/// Collision form of a level, `level.cform`, read down to its header.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelCformFile {
  pub header: LevelCformHeader,
}

impl LevelCformFile {
  /// File name of a level's collision form, in its directory.
  pub const FILE_NAME: &'static str = "level.cform";

  /// Reads the header from a path.
  pub fn read_from_path<P: AsRef<Path>>(path: &P) -> XrfResult<Self> {
    Self::read_from_file(open_file(path, "Level collision form file was not read")?)
  }

  /// Reads the header from an open file.
  pub fn read_from_file(file: File) -> XrfResult<Self> {
    Self::read_from_chunk(&mut ChunkReader::from_file(file)?)
  }

  /// Reads the header from a chunk reader over any data source.
  pub fn read_from_chunk<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    Ok(Self {
      header: reader.read_xr()?,
    })
  }

  /// Reads the header and the game materials its faces use.
  ///
  /// # Errors
  ///
  /// Returns an error when the header or the payload it counts is truncated.
  pub fn read_with_materials_from_chunk<D: ChunkDataSource>(
    reader: &mut ChunkReader<D>,
  ) -> XrfResult<(Self, LevelCformMaterials)> {
    let file: Self = Self::read_from_chunk(reader)?;
    let materials: LevelCformMaterials = LevelCformMaterials::read_from_chunk(reader, &file.header)?;

    Ok((file, materials))
  }

  /// Reads the header and the vertices and faces it counts.
  pub fn read_with_geometry_from_bytes(bytes: Vec<u8>) -> XrfResult<(Self, LevelCformGeometry)> {
    let mut reader: ChunkReader<InMemoryChunkDataSource> = ChunkReader::from_vec(bytes)?;
    let file: Self = Self::read_from_chunk(&mut reader)?;
    let geometry: LevelCformGeometry = LevelCformGeometry::read_from_chunk(&mut reader, &file.header)?;

    Ok((file, geometry))
  }

  /// Reads the vertices and faces, without returning the header.
  pub fn read_geometry_from_bytes(bytes: Vec<u8>) -> XrfResult<LevelCformGeometry> {
    Self::read_with_geometry_from_bytes(bytes).map(|(_, geometry)| geometry)
  }

  /// Writes the header as held, then `geometry`. A file read and written again is identical byte for byte.
  ///
  /// # Errors
  ///
  /// Returns an error when the header's counts are not `geometry`'s.
  pub fn write_with_geometry(&self, geometry: &LevelCformGeometry, writer: &mut ChunkWriter) -> XrfResult {
    let counts: (usize, usize) = (geometry.get_vertices().len(), geometry.get_faces().len());

    if (self.header.vertex_count as usize, self.header.face_count as usize) != counts {
      return Err(XrfError::invalid(format!(
        "A collision form's header counts {} vertices and {} faces where it holds {} and {}",
        self.header.vertex_count, self.header.face_count, counts.0, counts.1
      )));
    }

    writer.write_xr(&self.header)?;
    geometry.write(writer)
  }
}

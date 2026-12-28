use std::path::Path;

use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter};
use xrf_bytes::FormatWidth;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{File, open_file};
use xrf_geometry::{BvhTracer, Triangle};
use xrf_math::glam::Vec3;
use xrf_math::{Aabb, Vector3d};

use crate::build_cform::build_cform_face::BuildCformFace;
use crate::build_cform::build_cform_raycast_face::BuildCformRaycastFace;
use crate::cform::level_cform_file::LevelCformHeader;

/// Collision form xrLC writes for the AI and detail light compilers, `build.cform`
/// (`utils/xrLC/xrBuildRapidModel.cpp`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildCformFile {
  /// Header version, `CFORM_CURRENT_VERSION`, which both compilers assert.
  pub version: u32,
  /// Box of the compiled scene, which xrAI takes as the level's.
  pub bounds: Aabb,
  pub vertices: Vec<Vector3d<f32>>,
  pub faces: Vec<BuildCformFace>,
  /// Surface records, one per face in the same order.
  pub raycast_faces: Vec<BuildCformRaycastFace>,
}

impl BuildCformFile {
  /// File name of the compiler's collision form in a level's directory.
  pub const FILE_NAME: &'static str = "build.cform";

  /// `CFORM_CURRENT_VERSION`, the only version xrAI and the detail light compiler accept.
  pub const CURRENT_VERSION: u32 = 4;

  pub const GEOMETRY_CHUNK_ID: u32 = 0;

  pub const RAYCAST_FACES_CHUNK_ID: u32 = 1;

  /// Reads a compiler collision form from a path.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be opened, or is not a compiler collision form this reads.
  pub fn read_from_path<P: AsRef<Path>>(path: &P) -> XrfResult<Self> {
    Self::read_from_file(open_file(path, "Build collision form was not read")?)
  }

  /// Reads a compiler collision form from an open file.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read, or is not a compiler collision form this reads.
  pub fn read_from_file(file: File) -> XrfResult<Self> {
    Self::read_from_chunk(&mut ChunkReader::from_file(file)?)
  }

  /// Reads a compiler collision form from bytes in memory.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are not a compiler collision form this reads.
  pub fn read_from_bytes(bytes: Vec<u8>) -> XrfResult<Self> {
    Self::read_from_chunk(&mut ChunkReader::from_vec(bytes)?)
  }

  /// Reads from a chunk reader over any data source.
  ///
  /// # Errors
  ///
  /// Returns an error when a chunk is absent or unknown, the version is not the current one, the geometry is not
  /// exactly what its header counts, or the form is inconsistent (see [`Self::write`]).
  pub fn read_from_chunk<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let chunks: Vec<ChunkReader<D>> = reader.read_children()?;

    if let Some(chunk) = chunks
      .iter()
      .find(|chunk| chunk.id != Self::GEOMETRY_CHUNK_ID && chunk.id != Self::RAYCAST_FACES_CHUNK_ID)
    {
      return Err(XrfError::invalid(format!(
        "Build collision form carries chunk {}, which the compilers never write",
        chunk.id
      )));
    }

    let mut geometry: ChunkReader<D> = ChunkReader::find_required_by_id(&chunks, Self::GEOMETRY_CHUNK_ID)?;
    let header: LevelCformHeader = geometry.read_xr()?;

    if header.version != Self::CURRENT_VERSION {
      return Err(XrfError::invalid(format!(
        "Build collision form version {} is not {}, the one the compilers read",
        header.version,
        Self::CURRENT_VERSION
      )));
    }

    let vertices: Vec<Vector3d<f32>> =
      geometry.read_records(header.vertex_count.into(), "build collision form vertices")?;
    let mut faces: Vec<BuildCformFace> = geometry.reserve_declared(
      u64::from(header.face_count),
      BuildCformFace::SERIALIZED_SIZE,
      "build collision form faces",
    )?;

    for _ in 0..header.face_count {
      faces.push(geometry.read_xr()?);
    }

    geometry.ensure_read("Expect all data to be read from build collision form geometry")?;

    let file: Self = Self {
      version: header.version,
      bounds: header.bounds,
      vertices,
      faces,
      raycast_faces: ChunkReader::find_required_by_id(&chunks, Self::RAYCAST_FACES_CHUNK_ID)?.read_xr_records(
        BuildCformRaycastFace::SERIALIZED_SIZE,
        "build collision form raycast faces chunk",
      )?,
    };

    file.ensure_consistent()?;

    Ok(file)
  }

  /// Writes the form in xrLC's layout, with the header counts taken from the form.
  ///
  /// # Errors
  ///
  /// Returns an error when a face names a vertex the form does not hold, the raycast records are not one per face, or
  /// the writer fails.
  pub fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    self.ensure_consistent()?;

    let mut geometry: ChunkWriter = ChunkWriter::new();

    LevelCformHeader {
      version: self.version,
      vertex_count: u32::narrow(self.vertices.len(), "build collision form vertices")?,
      face_count: u32::narrow(self.faces.len(), "build collision form faces")?,
      bounds: self.bounds,
    }
    .write(&mut geometry)?;

    geometry.write_records(&self.vertices)?;

    for face in &self.faces {
      geometry.write_xr(face)?;
    }

    geometry.flush_chunk_into(&mut writer.buffer, Self::GEOMETRY_CHUNK_ID)?;

    let mut raycast_faces: ChunkWriter = ChunkWriter::new();

    for face in &self.raycast_faces {
      raycast_faces.write_xr(face)?;
    }

    raycast_faces.flush_chunk_into(&mut writer.buffer, Self::RAYCAST_FACES_CHUNK_ID)?;

    Ok(())
  }

  /// Builds a tracer over the form's faces for ray and box queries, as the light and AI compilers use it
  /// (`RCAST_Model`). It names a face by its index, which its raycast record shares.
  pub fn build_tracer(&self) -> BvhTracer {
    BvhTracer::of_triangles(self.get_triangles())
  }

  /// Returns the form's faces as triangles in order, for another kind of tracer ([`xrf_geometry::XrlcTracer`]).
  pub fn get_triangles(&self) -> Vec<Triangle> {
    self
      .faces
      .iter()
      .map(|face| Triangle::new(face.vertices.map(|index| Vec3::from(&self.vertices[index as usize]))))
      .collect()
  }

  /// Refuses a face naming a vertex the form does not hold, and raycast records that are not one per face.
  fn ensure_consistent(&self) -> XrfResult {
    if let Some(face) = self
      .faces
      .iter()
      .find(|face| face.vertices.iter().any(|index| *index as usize >= self.vertices.len()))
    {
      return Err(XrfError::invalid(format!(
        "A build collision form face names vertex {:?} of {}",
        face.vertices,
        self.vertices.len()
      )));
    }

    if self.raycast_faces.len() != self.faces.len() {
      return Err(XrfError::invalid(format!(
        "Build collision form holds {} raycast records for {} faces",
        self.raycast_faces.len(),
        self.faces.len()
      )));
    }

    Ok(())
  }
}

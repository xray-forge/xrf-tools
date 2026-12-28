use std::path::Path;

use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter};
use xrf_bytes::FormatWidth;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{File, open_file};
use xrf_math::{Aabb, Vector3d};

use crate::cform::level_cform_file::LevelCformHeader;
use crate::snd_env::level_snd_env_face::LevelSndEnvFace;

/// Sound environment mesh of a level, `level.snd_env`, which sets the reverb where the listener is.
///
/// One chunk holds the environment names, sections of the sound environment library. The other holds a mesh laid out as
/// a collision form (`hdrCFORM`, vertices, faces), whose faces name the environment on either side
/// (`CSoundRender_Scene::set_geometry_env`). Shipped meshes are whole boxes of 8 vertices and 12 faces.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelSndEnvFile {
  /// Environments the faces name by index, each a section of the sound environment library.
  pub environments: Vec<String>,
  /// Version in the mesh header, `CFORM_CURRENT_VERSION` from the editor; the sound renderer does not check it.
  pub version: u32,
  /// Box in the mesh header, which the sound renderer does not read.
  pub bounds: Aabb,
  pub vertices: Vec<Vector3d<f32>>,
  pub faces: Vec<LevelSndEnvFace>,
}

impl LevelSndEnvFile {
  /// File name of a level's sound environment mesh, in its directory.
  pub const FILE_NAME: &'static str = "level.snd_env";

  pub const NAMES_CHUNK_ID: u32 = 0;

  pub const GEOMETRY_CHUNK_ID: u32 = 1;

  /// Reads a sound environment mesh from a path.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be opened, or is not a sound environment mesh this reads.
  pub fn read_from_path<P: AsRef<Path>>(path: &P) -> XrfResult<Self> {
    Self::read_from_file(open_file(path, "Level sound environment mesh was not read")?)
  }

  /// Reads a sound environment mesh from an open file.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read, or is not a sound environment mesh this reads.
  pub fn read_from_file(file: File) -> XrfResult<Self> {
    Self::read_from_chunk(&mut ChunkReader::from_file(file)?)
  }

  /// Reads from bytes in memory.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are not a sound environment mesh this reads.
  pub fn read_from_bytes(bytes: Vec<u8>) -> XrfResult<Self> {
    Self::read_from_chunk(&mut ChunkReader::from_vec(bytes)?)
  }

  /// Reads from a chunk reader over any data source.
  ///
  /// # Errors
  ///
  /// Returns an error when a chunk is absent, the mesh is not exactly what its header counts, or a face names a vertex
  /// or an environment the file does not hold.
  pub fn read_from_chunk<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let chunks: Vec<ChunkReader<D>> = reader.read_children()?;
    let mut names: ChunkReader<D> = ChunkReader::find_required_by_id(&chunks, Self::NAMES_CHUNK_ID)?;
    let mut environments: Vec<String> = Vec::new();

    while names.has_data() {
      environments.push(names.read_w1251_string()?);
    }

    let mut geometry: ChunkReader<D> = ChunkReader::find_required_by_id(&chunks, Self::GEOMETRY_CHUNK_ID)?;
    let header: LevelCformHeader = geometry.read_xr()?;
    let vertices: Vec<Vector3d<f32>> =
      geometry.read_records(header.vertex_count.into(), "sound environment vertices")?;
    let mut faces: Vec<LevelSndEnvFace> = geometry.reserve_declared(
      u64::from(header.face_count),
      LevelSndEnvFace::SERIALIZED_SIZE,
      "sound environment faces",
    )?;

    for _ in 0..header.face_count {
      faces.push(geometry.read_xr()?);
    }

    geometry.ensure_read("Expect all data to be read from level sound environment geometry chunk")?;

    let file: Self = Self {
      environments,
      version: header.version,
      bounds: header.bounds,
      vertices,
      faces,
    };

    file.ensure_faces_resolve()?;

    Ok(file)
  }

  /// Writes the mesh in the layout the sound renderer reads.
  ///
  /// # Errors
  ///
  /// Returns an error when a face names a vertex or an environment the file does not hold, or the writer fails.
  pub fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    self.ensure_faces_resolve()?;

    let mut names: ChunkWriter = ChunkWriter::new();

    for environment in &self.environments {
      names.write_w1251_string(environment)?;
    }

    names.flush_chunk_into(&mut writer.buffer, Self::NAMES_CHUNK_ID)?;

    let mut geometry: ChunkWriter = ChunkWriter::new();

    LevelCformHeader {
      version: self.version,
      vertex_count: u32::narrow(self.vertices.len(), "sound environment vertices")?,
      face_count: u32::narrow(self.faces.len(), "sound environment faces")?,
      bounds: self.bounds,
    }
    .write(&mut geometry)?;

    geometry.write_records(&self.vertices)?;

    for face in &self.faces {
      geometry.write_xr(face)?;
    }

    geometry.flush_chunk_into(&mut writer.buffer, Self::GEOMETRY_CHUNK_ID)?;

    Ok(())
  }

  /// Refuses a face naming a vertex or an environment the file does not hold.
  fn ensure_faces_resolve(&self) -> XrfResult {
    for face in &self.faces {
      if let Some(vertex) = face
        .vertices
        .iter()
        .find(|index| **index as usize >= self.vertices.len())
      {
        return Err(XrfError::invalid(format!(
          "A sound environment face names vertex {vertex} of {}",
          self.vertices.len()
        )));
      }

      if let Some(environment) = [face.front, face.back]
        .into_iter()
        .find(|index| usize::from(*index) >= self.environments.len())
      {
        return Err(XrfError::invalid(format!(
          "A sound environment face names environment {environment} of {}",
          self.environments.len()
        )));
      }
    }

    Ok(())
  }
}

impl LevelSndEnvFile {
  /// Returns the environment in front of a face.
  pub fn get_front_environment(&self, face: &LevelSndEnvFace) -> Option<&str> {
    self.environments.get(usize::from(face.front)).map(String::as_str)
  }

  /// Returns the environment behind a face.
  pub fn get_back_environment(&self, face: &LevelSndEnvFace) -> Option<&str> {
    self.environments.get(usize::from(face.back)).map(String::as_str)
  }
}

use std::path::Path;

use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xrf_bytes::FormatWidth;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{File, open_file};
use xrf_math::Aabb;

use crate::details::detail_vertex::DetailVertex;

/// One detail object, `CDetail` (`Layers/xrRender/DetailModel.cpp`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DetailModel {
  /// Blender the object draws through, a definition in `shaders.xr` rather than a file.
  pub shader: String,
  /// Texture file the object draws with.
  pub texture: String,
  pub flags: u32,
  pub min_scale: f32,
  pub max_scale: f32,
  pub vertices: Vec<DetailVertex>,
  /// Triangle list into [`Self::vertices`].
  pub indices: Vec<u16>,
}

impl DetailModel {
  /// Flag that turns the vertex shader's wind sway off, `DO_NO_WAVING` (`Layers/xrRender/DetailFormat.h`).
  pub const NO_WAVING: u32 = 0x0001;

  /// Reads a standalone detail model, a `.dm`, from a path.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be opened, or is not a detail model this reads.
  pub fn read_from_path<P: AsRef<Path>>(path: &P) -> XrfResult<Self> {
    Self::read_from_file(open_file(path, "Detail model file was not read")?)
  }

  /// Reads a standalone detail model from an open file.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read, or is not a detail model this reads.
  pub fn read_from_file(file: File) -> XrfResult<Self> {
    Self::read_whole(&mut ChunkReader::from_file(file)?)
  }

  /// Reads a standalone detail model from bytes in memory.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are not a detail model this reads, or do not end where its mesh does.
  pub fn read_from_bytes(bytes: Vec<u8>) -> XrfResult<Self> {
    Self::read_whole(&mut ChunkReader::from_vec(bytes)?)
  }

  /// Reads a model that is a whole file, so nothing may follow it.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are not a detail model this reads, or do not end where its mesh does.
  fn read_whole<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let model: Self = Self::read::<D>(reader)?;

    reader.ensure_read("Expect all data to be read from detail model file")?;

    Ok(model)
  }
}

impl DetailModel {
  /// Returns whether the object sways in the wind, which means [`Self::NO_WAVING`] is clear.
  pub const fn is_waving(&self) -> bool {
    self.flags & Self::NO_WAVING == 0
  }

  /// Returns the triangle count of the mesh.
  pub const fn get_triangles_count(&self) -> usize {
    self.indices.len() / 3
  }

  /// Returns the box of the mesh, or `None` for a model without vertices.
  ///
  /// It is in engine units, before the slot's own scale applies.
  pub fn get_bounds(&self) -> Option<Aabb> {
    Aabb::from_points(self.vertices.iter().map(|vertex: &DetailVertex| &vertex.position))
  }
}

impl ChunkReadWrite for DetailModel {
  /// Reads a detail model, `CDetail::Load`.
  ///
  /// # Errors
  ///
  /// Returns an error when the payload ends inside the mesh, or the indices are not whole triangles, which the engine
  /// asserts on.
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let shader: String = reader.read_w1251_string()?;
    let texture: String = reader.read_w1251_string()?;
    let flags: u32 = reader.read_u32()?;
    let min_scale: f32 = reader.read_f32()?;
    let max_scale: f32 = reader.read_f32()?;
    let vertices_count: u32 = reader.read_u32()?;
    let indices_count: u32 = reader.read_u32()?;

    if !indices_count.is_multiple_of(3) {
      return Err(XrfError::invalid(format!(
        "Unexpected detail model index count {indices_count}, expected whole triangles"
      )));
    }

    let mut vertices: Vec<DetailVertex> =
      reader.reserve_declared(vertices_count.into(), DetailVertex::SERIALIZED_SIZE, "detail vertices")?;

    for _ in 0..vertices_count {
      vertices.push(reader.read_xr()?);
    }

    let indices: Vec<u16> = reader.read_records(indices_count.into(), "detail indices")?;

    Ok(Self {
      shader,
      texture,
      flags,
      min_scale,
      max_scale,
      vertices,
      indices,
    })
  }

  /// Writes the detail model.
  ///
  /// # Errors
  ///
  /// Returns an error when either count exceeds a `u32`, or the indices are not whole triangles.
  fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    if !self.indices.len().is_multiple_of(3) {
      return Err(XrfError::invalid(format!(
        "Unexpected detail model index count {} on write, expected whole triangles",
        self.indices.len()
      )));
    }

    writer.write_w1251_string(&self.shader)?;
    writer.write_w1251_string(&self.texture)?;
    writer.write_u32(self.flags)?;
    writer.write_f32(self.min_scale)?;
    writer.write_f32(self.max_scale)?;
    writer.write_u32(u32::narrow(self.vertices.len(), "detail vertices")?)?;
    writer.write_u32(u32::narrow(self.indices.len(), "detail indices")?)?;

    for vertex in &self.vertices {
      writer.write_xr(vertex)?;
    }

    writer.write_records(&self.indices)
  }
}

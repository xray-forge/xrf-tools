use std::io::SeekFrom;
use std::path::Path;

use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader, XrayRead};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{File, open_file};

use crate::geom::buffers::level_geom_index_buffer::LevelGeomIndexBuffer;
use crate::geom::buffers::level_geom_vertex_buffer::LevelGeomVertexBuffer;
use crate::geom::buffers::level_geom_vertex_element::LevelGeomVertexElement;
use crate::geom::window::level_geom_slide_window::LevelGeomSlideWindow;
use crate::geom::window::level_geom_slide_window_item::LevelGeomSlideWindowItem;

/// Layout of a level's render geometry, `level.geom` or its fast-path twin `level.geomx`, without the buffers'
/// contents.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelGeomFile {
  pub vertex_buffers: Vec<LevelGeomVertexBuffer>,
  pub index_buffers: Vec<LevelGeomIndexBuffer>,
  /// Slide windows of the progressive meshes, absent from `level.geomx`.
  pub slide_windows: Vec<LevelGeomSlideWindowItem>,
}

impl LevelGeomFile {
  /// File name of a level's render geometry, in its directory.
  pub const FILE_NAME: &'static str = "level.geom";

  /// File name of a level's fast-path geometry, absent for a level with none.
  pub const DETAIL_FILE_NAME: &'static str = "level.geomx";

  /// `fsL_VB` (`Common/LevelStructure.hpp`).
  pub const VERTEX_BUFFERS_CHUNK_ID: u32 = 9;

  /// `fsL_IB`.
  pub const INDEX_BUFFERS_CHUNK_ID: u32 = 10;

  /// `fsL_SWIS`, which `CRender::LoadSWIs` accepts being absent.
  pub const SLIDE_WINDOWS_CHUNK_ID: u32 = 11;

  /// Reads render geometry from a path.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be opened, or is not render geometry this reads.
  pub fn read_from_path<P: AsRef<Path>>(path: &P) -> XrfResult<Self> {
    Self::read_from_file(open_file(path, "Level render geometry was not read")?)
  }

  /// Reads render geometry from an open file.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read, or is not render geometry this reads.
  pub fn read_from_file(file: File) -> XrfResult<Self> {
    Self::read_from_chunk(&mut ChunkReader::from_file(file)?)
  }

  /// Reads from bytes in memory.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are not render geometry this reads.
  pub fn read_from_bytes(bytes: Vec<u8>) -> XrfResult<Self> {
    Self::read_from_chunk(&mut ChunkReader::from_vec(bytes)?)
  }

  /// Reads from a chunk reader over any data source.
  ///
  /// # Errors
  ///
  /// Returns an error when a required chunk is absent, a declaration names a type `D3DDECLTYPE` does not, or a
  /// chunk does not end exactly where its buffers say it should.
  pub fn read_from_chunk<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    Self::read_from_children(&reader.read_children()?)
  }

  /// Reads render geometry from children already read from it.
  ///
  /// # Errors
  ///
  /// Returns an error when a required chunk is absent, a declaration names a type `D3DDECLTYPE` does not, or a
  /// chunk does not end exactly where its buffers say it should.
  pub fn read_from_children<D: ChunkDataSource>(chunks: &[ChunkReader<D>]) -> XrfResult<Self> {
    let mut vertices: ChunkReader<D> = ChunkReader::find_required_by_id(chunks, Self::VERTEX_BUFFERS_CHUNK_ID)?;
    let vertex_buffers: Vec<LevelGeomVertexBuffer> = Self::read_vertex_buffers::<D>(&mut vertices)?;

    vertices.ensure_read("Expect all data to be read from level render geometry vertex buffers chunk")?;

    let mut indices: ChunkReader<D> = ChunkReader::find_required_by_id(chunks, Self::INDEX_BUFFERS_CHUNK_ID)?;
    let index_buffers: Vec<LevelGeomIndexBuffer> = Self::read_index_buffers::<D>(&mut indices)?;

    indices.ensure_read("Expect all data to be read from level render geometry index buffers chunk")?;

    let slide_windows: Vec<LevelGeomSlideWindowItem> =
      ChunkReader::read_optional_by_id(chunks, Self::SLIDE_WINDOWS_CHUNK_ID, |chunk| {
        let windows: Vec<LevelGeomSlideWindowItem> = Self::read_slide_windows::<D>(chunk)?;

        chunk.ensure_read("Expect all data to be read from level render geometry slide windows chunk")?;

        Ok(windows)
      })?
      .unwrap_or_default();

    Ok(Self {
      vertex_buffers,
      index_buffers,
      slide_windows,
    })
  }

  /// Reads every vertex buffer's declaration and count, skipping its vertices.
  fn read_vertex_buffers<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Vec<LevelGeomVertexBuffer>> {
    let count: u32 = reader.read_u32()?;
    let mut buffers: Vec<LevelGeomVertexBuffer> = reader.reserve_declared(
      u64::from(count),
      LevelGeomVertexElement::SERIALIZED_SIZE + 4,
      "level render geometry vertex buffers",
    )?;

    for _ in 0..count {
      let declaration: Vec<LevelGeomVertexElement> = Self::read_declaration::<D>(reader)?;
      let vertex_count: u32 = reader.read_u32()?;

      let buffer: LevelGeomVertexBuffer = LevelGeomVertexBuffer {
        declaration,
        payload_offset: reader.read_bytes_len(),
        vertex_count,
      };

      let payload: u64 = buffer.get_payload_size().ok_or_else(|| {
        XrfError::invalid("Unexpected level render geometry vertex declaration naming a type D3DDECLTYPE does not")
      })?;

      Self::skip::<D>(reader, payload, "vertices")?;

      buffers.push(buffer);
    }

    Ok(buffers)
  }

  /// Reads one declaration through its terminator, which is not returned.
  fn read_declaration<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Vec<LevelGeomVertexElement>> {
    let mut declaration: Vec<LevelGeomVertexElement> = Vec::new();

    loop {
      let element: LevelGeomVertexElement = LevelGeomVertexElement::read::<D>(reader)?;

      if element.is_terminator() {
        return Ok(declaration);
      }

      if declaration.len() >= LevelGeomVertexElement::MAXIMUM_LENGTH {
        return Err(XrfError::invalid(format!(
          "Unexpected level render geometry vertex declaration of more than {} elements",
          LevelGeomVertexElement::MAXIMUM_LENGTH
        )));
      }

      declaration.push(element);
    }
  }

  /// Reads every index buffer's count, skipping its indices.
  fn read_index_buffers<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Vec<LevelGeomIndexBuffer>> {
    let count: u32 = reader.read_u32()?;
    let mut buffers: Vec<LevelGeomIndexBuffer> =
      reader.reserve_declared(u64::from(count), 4, "level render geometry index buffers")?;

    for _ in 0..count {
      let index_count: u32 = reader.read_u32()?;

      let buffer: LevelGeomIndexBuffer = LevelGeomIndexBuffer {
        index_count,
        payload_offset: reader.read_bytes_len(),
      };

      Self::skip::<D>(reader, buffer.get_payload_size(), "indices")?;

      buffers.push(buffer);
    }

    Ok(buffers)
  }

  /// Reads every progressive mesh's slide windows.
  fn read_slide_windows<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Vec<LevelGeomSlideWindowItem>> {
    let count: u32 = reader.read_u32()?;
    let mut items: Vec<LevelGeomSlideWindowItem> = reader.reserve_declared(
      u64::from(count),
      LevelGeomSlideWindowItem::HEADER_SIZE,
      "level render geometry slide windows",
    )?;

    for _ in 0..count {
      let reserved: [u32; 4] = [
        reader.read_u32()?,
        reader.read_u32()?,
        reader.read_u32()?,
        reader.read_u32()?,
      ];

      let count: u32 = reader.read_u32()?;
      let mut windows: Vec<LevelGeomSlideWindow> = reader.reserve_declared(
        u64::from(count),
        LevelGeomSlideWindow::SERIALIZED_SIZE,
        "level render geometry detail levels",
      )?;

      for _ in 0..count {
        windows.push(reader.read_xr()?);
      }

      items.push(LevelGeomSlideWindowItem { reserved, windows });
    }

    Ok(items)
  }

  /// Skips a buffer's payload, refusing one that reaches past its chunk.
  fn skip<D: ChunkDataSource>(reader: &mut ChunkReader<D>, size: u64, what: &str) -> XrfResult {
    if size > reader.read_bytes_remain() {
      return Err(XrfError::invalid(format!(
        "Unexpected level render geometry buffer claiming {size} bytes of {what}, past the end of its chunk"
      )));
    }

    reader.data.set_seek(SeekFrom::Start(reader.read_bytes_len() + size))?;

    Ok(())
  }
}

impl LevelGeomFile {
  /// Returns the vertex count across every buffer.
  pub fn get_vertices_count(&self) -> u64 {
    self
      .vertex_buffers
      .iter()
      .map(|buffer| u64::from(buffer.vertex_count))
      .sum()
  }

  /// Returns the index count across every buffer.
  pub fn get_indices_count(&self) -> u64 {
    self
      .index_buffers
      .iter()
      .map(|buffer| u64::from(buffer.index_count))
      .sum()
  }

  /// Returns the triangle count of the indices, taken as triangle lists.
  pub fn get_triangles_count(&self) -> u64 {
    self
      .index_buffers
      .iter()
      .map(|buffer| u64::from(buffer.get_triangles_count()))
      .sum()
  }

  /// Returns the number of detail levels across every progressive mesh.
  pub fn get_detail_levels_count(&self) -> usize {
    self.slide_windows.iter().map(|item| item.windows.len()).sum()
  }
}

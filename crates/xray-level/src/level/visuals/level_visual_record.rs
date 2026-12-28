use xray_chunk::{ChunkReadWrite, ChunkWriter};
use xray_ogf::{
  OgfChildrenLinkChunk, OgfFastpathChunk, OgfGeometryContainerChunk, OgfHeaderChunk, OgfLodDefinitionChunk,
  OgfSwiContainerChunk, OgfSwiDataChunk, OgfTreeDefinitionChunk,
};
use xrf_error::XrfResult;

/// One visual of a compiled level as xrLC writes it; [`LevelVisual`](crate::LevelVisual) reads it back.
///
/// The chunk order depends on the kind (`xrLC/OGF_Face_Save.cpp`, `OGF_Face.cpp`):
///
/// - a static visual (`OGF::Save_Normal_PM`): geometry, windows, fast path, header;
/// - a tree (`OGF_Reference::Save`): geometry, placement, header, window table;
/// - a hierarchy or LOD node (`OGF_Node::Save`, `OGF_LOD::Save`): header, children, impostor.
#[derive(Debug)]
pub struct LevelVisualRecord {
  pub header: OgfHeaderChunk,
  pub geometry: Option<OgfGeometryContainerChunk>,
  pub swi: Option<OgfSwiDataChunk>,
  pub fastpath: Option<OgfFastpathChunk>,
  pub tree: Option<OgfTreeDefinitionChunk>,
  pub swi_container: Option<OgfSwiContainerChunk>,
  pub children: Option<Vec<u32>>,
  pub lod: Option<OgfLodDefinitionChunk>,
}

impl LevelVisualRecord {
  /// Writes the visual's chunks into `writer`; the caller wraps them in the visual's own chunk.
  ///
  /// # Errors
  ///
  /// Returns an error when the writer fails.
  pub fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    if self.tree.is_some() {
      Self::put(writer, OgfGeometryContainerChunk::CHUNK_ID, self.geometry.as_ref())?;
      Self::put(writer, OgfTreeDefinitionChunk::CHUNK_ID, self.tree.as_ref())?;
      Self::put(writer, OgfHeaderChunk::CHUNK_ID, Some(&self.header))?;
      Self::put(writer, OgfSwiContainerChunk::CHUNK_ID, self.swi_container.as_ref())?;
    } else if self.geometry.is_some() {
      Self::put(writer, OgfGeometryContainerChunk::CHUNK_ID, self.geometry.as_ref())?;
      Self::put(writer, OgfSwiDataChunk::CHUNK_ID, self.swi.as_ref())?;
      Self::put(writer, OgfFastpathChunk::CHUNK_ID, self.fastpath.as_ref())?;
      Self::put(writer, OgfHeaderChunk::CHUNK_ID, Some(&self.header))?;
    } else {
      Self::put(writer, OgfHeaderChunk::CHUNK_ID, Some(&self.header))?;

      if let Some(children) = &self.children {
        Self::put(
          writer,
          OgfChildrenLinkChunk::CHUNK_ID,
          Some(&OgfChildrenLinkChunk {
            children: children.clone(),
          }),
        )?;
      }

      Self::put(writer, OgfLodDefinitionChunk::CHUNK_ID, self.lod.as_ref())?;
    }

    Ok(())
  }

  /// Writes `record`, when present, as chunk `id`.
  fn put<R: ChunkReadWrite>(writer: &mut ChunkWriter, id: u32, record: Option<&R>) -> XrfResult {
    if let Some(record) = record {
      let mut chunk: ChunkWriter = ChunkWriter::new();

      chunk.write_xr(record)?;
      chunk.flush_chunk_into(&mut writer.buffer, id)?;
    }

    Ok(())
  }
}

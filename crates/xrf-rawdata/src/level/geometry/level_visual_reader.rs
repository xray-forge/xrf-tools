use xrf_chunk::ChunkDataSource;
use xrf_error::{XrfError, XrfResult};
use xrf_level::{LevelGeomSource, LevelShaderEntry, LevelShadersChunk, LevelVertex, LevelVisual};

use crate::object::decompile::geometry::source::level_visual_geometry::LevelVisualGeometry;
use crate::object::decompile::geometry::source::surface_dress::SurfaceDress;

/// Reads a compiled level's visuals as the geometry the object decompile takes.
pub(crate) struct LevelVisualReader;

impl LevelVisualReader {
  /// The geometry of `visual`: texture and shader from its own chunk, else the first texture of its `shaders` row, and
  /// full-detail vertices and indices from `source` (a progressive visual's first slide window). `None` for a visual
  /// drawing nothing from the buffers.
  ///
  /// # Errors
  ///
  /// Returns an error when the shader row is not a shader reference, or the geometry or its window cannot be read.
  pub(crate) fn read<D: ChunkDataSource>(
    visual: &LevelVisual,
    shaders: &LevelShadersChunk,
    source: &LevelGeomSource<D>,
  ) -> XrfResult<Option<LevelVisualGeometry>> {
    let Some(container) = &visual.geometry else {
      return Ok(None);
    };
    let (texture, shader): (String, String) = match &visual.texture {
      Some(chunk) => (chunk.texture_name.clone(), chunk.shader_name.clone()),
      None => match shaders.entries.get(usize::from(visual.header.shader_id)) {
        Some(LevelShaderEntry::Reference(reference)) => (
          reference.textures.first().cloned().unwrap_or_default(),
          reference.shader.clone(),
        ),
        _ => {
          return Err(XrfError::invalid(format!(
            "A visual names shader row {} of {}, which is no shader reference",
            visual.header.shader_id,
            shaders.entries.len()
          )));
        }
      },
    };
    let vertices: Vec<LevelVertex> = source.read_vertices(
      container.vertex_buffer_id,
      container.vertex_base,
      container.vertex_count,
    )?;
    let indices: Vec<u16> = source
      .read_full_detail_indices(visual)?
      .expect("a visual with a geometry container has indices");

    Ok(Some(LevelVisualGeometry {
      texture,
      shader,
      dress: SurfaceDress::default(),
      vertices,
      indices,
    }))
  }
}

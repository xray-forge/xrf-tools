use xray_chunk::ChunkDataSource;
use xray_level::{LevelGeomSource, LevelShaderEntry, LevelShadersChunk, LevelVertex, LevelVisual};
use xray_object_rawdata::{LevelVisualGeometry, SurfaceDress};
use xrf_error::{XrfError, XrfResult};

/// Reads a compiled level's visuals as geometry for the object decompile.
pub(crate) struct LevelVisualReader;

impl LevelVisualReader {
  /// Reads a visual's full-detail geometry from `source`, or returns `None` when it draws nothing from the buffers.
  ///
  /// The texture and shader come from the visual's own chunk, else from its row of `shaders` and that row's first
  /// texture.
  ///
  /// # Errors
  ///
  /// Returns an error when the shader row is not a shader reference, or the geometry cannot be read.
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

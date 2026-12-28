use xray_chunk::{ChunkDataSource, ChunkReader};
use xray_ogf::{
  OgfChildrenLinkChunk, OgfFastpathChunk, OgfGeometryContainerChunk, OgfHeaderChunk, OgfLodDefinitionChunk,
  OgfModelType, OgfSwiContainerChunk, OgfSwiDataChunk, OgfTextureChunk, OgfTreeDefinitionChunk,
};
use xrf_error::{XrfError, XrfResult};
use xrf_math::Matrix4x4;

use crate::geom::level_geom_file::LevelGeomFile;
use crate::geom::window::level_geom_slide_window::LevelGeomSlideWindow;
use crate::geom::window::level_geom_slide_window_item::LevelGeomSlideWindowItem;
use crate::level::visuals::level_visual_windows::LevelVisualWindows;

/// One visual of a compiled level, from the `fsL_VISUALS` chunk.
#[derive(Debug)]
pub struct LevelVisual {
  pub header: OgfHeaderChunk,
  /// Shader and texture of the visual, absent when it takes them from the level shader table by `header.shader_id`.
  pub texture: Option<OgfTextureChunk>,
  /// Buffers and ranges of the visual's geometry in `level.geom`.
  pub geometry: Option<OgfGeometryContainerChunk>,
  /// Ranges in `level.geomx` and a progressive visual's windows over them, absent for a visual without a fast path.
  pub fastpath: Option<OgfFastpathChunk>,
  /// Child visuals of a hierarchy visual, by index in the run.
  pub children: Vec<u32>,
  /// Placement and lighting of a tree, absent for any other visual.
  pub tree: Option<OgfTreeDefinitionChunk>,
  /// Impostor an `MT_LOD` visual draws from afar in place of its trees, or the reason it could not be read.
  pub lod: Option<XrfResult<OgfLodDefinitionChunk>>,
  /// Slide windows of a progressive static mesh, or the reason they could not be read.
  pub swi: Option<XrfResult<OgfSwiDataChunk>>,
  /// Window table of `level.geom` a progressive tree draws from, or the reason it could not be read.
  pub swi_container: Option<XrfResult<OgfSwiContainerChunk>>,
}

impl LevelVisual {
  /// Reads one visual from a reader positioned at its chunk.
  ///
  /// The impostor and slide windows keep their own read errors, so a malformed one does not fail the visual.
  ///
  /// # Errors
  ///
  /// Returns an error when the header is absent, or any other chunk does not end where its record does.
  pub fn read_from_chunk<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let chunks: Vec<ChunkReader<D>> = reader.read_children()?;

    Ok(Self {
      header: ChunkReader::find_required_by_id(&chunks, OgfHeaderChunk::CHUNK_ID)?.read_xr()?,
      texture: ChunkReader::read_optional_xr_by_id(&chunks, OgfTextureChunk::CHUNK_ID)?,
      children: ChunkReader::read_optional_xr_by_id(&chunks, OgfChildrenLinkChunk::CHUNK_ID)?
        .map(|links: OgfChildrenLinkChunk| links.children)
        .unwrap_or_default(),
      geometry: ChunkReader::read_optional_xr_by_id(&chunks, OgfGeometryContainerChunk::CHUNK_ID)?,
      fastpath: ChunkReader::read_optional_xr_by_id(&chunks, OgfFastpathChunk::CHUNK_ID)?,
      tree: ChunkReader::read_optional_xr_by_id(&chunks, OgfTreeDefinitionChunk::CHUNK_ID)?,
      lod: ChunkReader::find_optional_by_id(&chunks, OgfLodDefinitionChunk::CHUNK_ID).map(|mut chunk| chunk.read_xr()),
      swi: ChunkReader::find_optional_by_id(&chunks, OgfSwiDataChunk::CHUNK_ID).map(|mut chunk| chunk.read_xr()),
      swi_container: ChunkReader::find_optional_by_id(&chunks, OgfSwiContainerChunk::CHUNK_ID)
        .map(|mut chunk| chunk.read_xr()),
    })
  }

  /// Returns whether the visual draws from the level's shared buffers.
  pub const fn is_drawable(&self) -> bool {
    self.geometry.is_some()
  }

  /// Returns the first slide window, which holds the full detail; `None` for a visual that is not progressive and draws
  /// every index.
  ///
  /// # Errors
  ///
  /// Returns an error as [`Self::get_windows`] does.
  pub fn get_full_detail_window(&self, geometry: &LevelGeomFile) -> XrfResult<Option<LevelGeomSlideWindow>> {
    Ok(
      self
        .get_windows(geometry)?
        .and_then(|windows| windows.get_full_detail()),
    )
  }

  /// Returns the visual's slide windows, finest first; `None` for a visual without any, which draws every index.
  ///
  /// # Errors
  ///
  /// Returns an error when the windows cannot be read, the named table is not in `geometry`, or a progressive visual
  /// has no window, which the engine asserts against (`FProgressive::Load`, `FTreeVisual_PM::Load`).
  pub fn get_windows<'a>(&'a self, geometry: &'a LevelGeomFile) -> XrfResult<Option<LevelVisualWindows<'a>>> {
    let windows: Option<LevelVisualWindows<'_>> = match (&self.swi, &self.swi_container) {
      (Some(swi), _) => {
        let swi: &OgfSwiDataChunk = swi
          .as_ref()
          .map_err(|error| XrfError::invalid(format!("A visual's slide windows were not read: {error}")))?;

        Some(LevelVisualWindows::Own(&swi.windows))
      }
      (None, Some(container)) => {
        let container: &OgfSwiContainerChunk = container
          .as_ref()
          .map_err(|error| XrfError::invalid(format!("A visual's slide window table was not read: {error}")))?;
        // `CRender::getSWI` does not check this index.
        let table: &LevelGeomSlideWindowItem = geometry
          .slide_windows
          .get(container.ext_swib_index as usize)
          .ok_or_else(|| {
            XrfError::invalid(format!(
              "A visual draws from slide window table {} of the {} the level holds",
              container.ext_swib_index,
              geometry.slide_windows.len()
            ))
          })?;

        Some(LevelVisualWindows::Table(&table.windows))
      }
      (None, None) => None,
    }
    .filter(|windows| !windows.is_empty());

    if windows.is_none() && OgfModelType::from_raw(self.header.model_type).is_some_and(OgfModelType::is_progressive) {
      return Err(XrfError::invalid(format!(
        "A visual is {} and carries no slide window, so its full detail is unknown",
        OgfModelType::label(self.header.model_type)
      )));
    }

    Ok(windows)
  }

  /// Returns the transform placing this visual in the level, for one stored in its own space.
  pub const fn get_placement(&self) -> Option<&Matrix4x4> {
    match &self.tree {
      Some(definition) => Some(&definition.transform),
      None => None,
    }
  }
}

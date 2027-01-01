use xrf_collections::BTreeMap;
use xrf_error::XrfError;
use xrf_renderer_contract::VertexLayout;
use xrf_visual::{SectorSkip, VisualSkipCause};

use crate::sector::gathering::sector_mesh_gathering::SectorMeshGathering;
use crate::sector::gathering::sector_mesh_key::SectorMeshKey;
use crate::sector::gathering::sector_section_gathering::SectorSectionGathering;
use crate::sector::gathering::sector_vertex_range::SectorVertexRange;
use crate::sector::sector_vertices::SectorVertices;

/// Everything gathered from a sector's visuals before its geometry is laid out.
#[derive(Debug)]
pub(crate) struct SectorGathering {
  pub(crate) vertices: SectorVertices,
  /// First vertex of each range already read.
  pub(crate) ranges: BTreeMap<SectorVertexRange, u32>,
  /// Baked visuals by shader id.
  pub(crate) sections: BTreeMap<u16, SectorSectionGathering>,
  pub(crate) meshes: BTreeMap<SectorMeshKey, SectorMeshGathering>,
  pub(crate) skipped: Vec<SectorSkip>,
}

impl SectorGathering {
  /// Creates a gathering with room for the sector's `baked_vertices`.
  pub(crate) fn with_capacity(baked_vertices: usize) -> Self {
    Self {
      vertices: SectorVertices::with_capacity(VertexLayout::Baked, baked_vertices),
      ranges: BTreeMap::new(),
      sections: BTreeMap::new(),
      meshes: BTreeMap::new(),
      skipped: Vec::new(),
    }
  }

  /// Records a visual left out because of `error`, graded by whether the reader supports its storage form.
  pub(crate) fn skip(&mut self, visual: u32, error: &XrfError) {
    self.skipped.push(SectorSkip {
      cause: match error {
        XrfError::Unsupported { .. } => VisualSkipCause::Unsupported,
        _ => VisualSkipCause::Malformed,
      },
      drawable: visual,
      reason: error.to_string(),
    });
  }
}

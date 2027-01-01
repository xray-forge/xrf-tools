use xray_level::{LevelSectorComposition, LevelVisualsChunk};
use xrf_collections::BTreeSet;
use xrf_renderer_contract::StaticSectorSize;

use crate::sector::gathering::sector_mesh_key::SectorMeshKey;
use crate::sector::gathering::sector_vertex_range::SectorVertexRange;

/// Measuring of the geometry that a sector's visuals declare.
pub struct XraySectorSize;

impl XraySectorSize {
  /// Returns an upper bound of a sector's geometry, read from the headers of its visuals alone.
  ///
  /// The imported sector can be smaller: an unreadable visual has no geometry in it, and a baked progressive mesh only
  /// its finest window.
  pub fn measure(visuals: &LevelVisualsChunk, composition: &LevelSectorComposition) -> StaticSectorSize {
    let mut ranges: BTreeSet<SectorVertexRange> = BTreeSet::new();
    let mut meshes: BTreeSet<SectorMeshKey> = BTreeSet::new();
    let mut size: StaticSectorSize = StaticSectorSize::default();

    for index in &composition.drawables {
      let Some(visual) = visuals.visuals.get(*index as usize) else {
        continue;
      };
      let Some(container) = &visual.geometry else {
        continue;
      };

      if visual.tree.is_some() {
        if meshes.insert(SectorMeshKey::of(container, visual.header.shader_id)) {
          size.mesh_vertices += u64::from(container.vertex_count);
          size.indices += u64::from(container.index_count);
        }
      } else {
        if ranges.insert(SectorVertexRange::of(container)) {
          size.baked_vertices += u64::from(container.vertex_count);
        }

        size.indices += u64::from(container.index_count);
      }
    }

    size
  }
}

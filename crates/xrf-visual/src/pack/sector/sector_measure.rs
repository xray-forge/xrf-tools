use std::collections::BTreeSet;
use std::iter::Sum;
use std::ops::Add;

use xrf_level::{LevelSectorComposition, LevelVisualsChunk};

use crate::pack::sector::gathering::sector_instance_key::SectorInstanceKey;
use crate::pack::sector::gathering::sector_vertex_range::SectorVertexRange;

/// The most geometry packing sectors yields, read from the level's visual headers alone, so a renderer can size its
/// arenas once before the first sector arrives instead of growing them as each lands.
///
/// It follows the packer's rules: a sector's baked vertices once a vertex range, each instanced mesh's vertices once a
/// sector, and every drawable's indices. A drawable that fails to read packs nothing, and a progressive mesh packs one
/// window of its indices, so the packed sectors take this or less.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SectorMeasure {
  /// Vertices of the sections baked into the sectors.
  pub baked_vertices: u64,
  /// Vertices of the meshes the sectors place as instances, each once a sector.
  pub instance_vertices: u64,
  /// Indices of both.
  pub indices: u64,
}

impl SectorMeasure {
  /// What packing the sector `composition` describes yields at most.
  pub fn of(visuals: &LevelVisualsChunk, composition: &LevelSectorComposition) -> Self {
    let mut ranges: BTreeSet<SectorVertexRange> = BTreeSet::new();
    let mut meshes: BTreeSet<SectorInstanceKey> = BTreeSet::new();
    let mut measure: Self = Self::default();

    for drawable in &composition.drawables {
      let Some(visual) = visuals.visuals.get(*drawable as usize) else {
        continue;
      };
      let Some(container) = &visual.geometry else {
        continue;
      };

      if visual.tree.is_some() {
        if meshes.insert(SectorInstanceKey::of(container, visual.header.shader_id)) {
          measure.instance_vertices += u64::from(container.vertex_count);
          measure.indices += u64::from(container.index_count);
        }
      } else {
        if ranges.insert(SectorVertexRange::of(container)) {
          measure.baked_vertices += u64::from(container.vertex_count);
        }

        measure.indices += u64::from(container.index_count);
      }
    }

    measure
  }
}

impl Add for SectorMeasure {
  type Output = Self;

  fn add(self, other: Self) -> Self {
    Self {
      baked_vertices: self.baked_vertices + other.baked_vertices,
      instance_vertices: self.instance_vertices + other.instance_vertices,
      indices: self.indices + other.indices,
    }
  }
}

impl Sum for SectorMeasure {
  fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
    iter.fold(Self::default(), Add::add)
  }
}

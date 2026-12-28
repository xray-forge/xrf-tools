use std::iter::Sum;
use std::ops::Add;

use xray_level::{LevelSectorComposition, LevelVisualsChunk};
use xrf_collections::BTreeSet;

use crate::pack::sector::gathering::sector_instance_key::SectorInstanceKey;
use crate::pack::sector::gathering::sector_vertex_range::SectorVertexRange;

/// Upper bound of the geometry that packing sectors yields, for sizing buffers before the first sector is packed.
///
/// It is read from the visual headers alone. The packed sectors can be smaller, because an unreadable drawable packs
/// nothing and a baked progressive mesh packs only its finest window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SectorSize {
  /// Vertices of baked geometry, each vertex range counted once per sector.
  pub baked_vertices: u64,
  /// Vertices of instanced meshes, each mesh counted once per sector.
  pub instance_vertices: u64,
  /// Indices of baked geometry and instanced meshes.
  pub indices: u64,
}

impl SectorSize {
  /// Returns the upper bound for one sector.
  pub fn of(visuals: &LevelVisualsChunk, composition: &LevelSectorComposition) -> Self {
    let mut ranges: BTreeSet<SectorVertexRange> = BTreeSet::new();
    let mut meshes: BTreeSet<SectorInstanceKey> = BTreeSet::new();
    let mut size: Self = Self::default();

    for drawable in &composition.drawables {
      let Some(visual) = visuals.visuals.get(*drawable as usize) else {
        continue;
      };
      let Some(container) = &visual.geometry else {
        continue;
      };

      if visual.tree.is_some() {
        if meshes.insert(SectorInstanceKey::of(container, visual.header.shader_id)) {
          size.instance_vertices += u64::from(container.vertex_count);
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

impl Add for SectorSize {
  type Output = Self;

  fn add(self, other: Self) -> Self {
    Self {
      baked_vertices: self.baked_vertices + other.baked_vertices,
      instance_vertices: self.instance_vertices + other.instance_vertices,
      indices: self.indices + other.indices,
    }
  }
}

impl Sum for SectorSize {
  fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
    iter.fold(Self::default(), Add::add)
  }
}

use xrf_visual::{SectorGeometry, SectorPackage};

use crate::model::section_bytes::read_pods;
use crate::model::static_geometry_words::StaticGeometryWords;
use crate::model::static_layout::StaticLayout;
use crate::model::static_vertex_words::StaticVertexWords;

/// A sector packed on a loader thread for the static scene: its package, and its baked geometry and each instanced
/// mesh's as the scene's arenas hold them, converted beside the package so the renderer stages them for the GPU to copy
/// as they are.
#[derive(Debug)]
pub struct StaticSector {
  pub package: SectorPackage,
  /// Its baked sections' geometry, in the baked layout.
  pub baked: StaticGeometryWords,
  /// Each instanced mesh's geometry, in the package's order, in its layout (`StaticSector::get_instance_layout`).
  pub instances: Vec<StaticGeometryWords>,
}

impl From<SectorPackage> for StaticSector {
  /// Converts `package`'s geometries: a geometry of no indices, which draws nothing, is left empty.
  fn from(package: SectorPackage) -> Self {
    let convert = |layout: StaticLayout, geometry: &SectorGeometry| -> StaticGeometryWords {
      if geometry.index_count == 0 {
        return StaticGeometryWords::default();
      }

      StaticGeometryWords {
        words: StaticVertexWords::pack_vertex_words(layout, geometry, &package.buffer),
        indices: read_pods::<u32>(&package.buffer, &geometry.indices),
      }
    };
    let baked: StaticGeometryWords = convert(StaticLayout::Baked, &package.description.geometry);
    let instances: Vec<StaticGeometryWords> = package
      .description
      .instances
      .iter()
      .map(|group| convert(Self::get_instance_layout(&group.geometry), &group.geometry))
      .collect();

    Self {
      package,
      baked,
      instances,
    }
  }
}

impl StaticSector {
  /// The layout an instanced mesh's vertices take: a tree's carry a second texture coordinate pair, which only the tree
  /// layout holds.
  pub fn get_instance_layout(geometry: &SectorGeometry) -> StaticLayout {
    if geometry.uv_components >= 4 {
      StaticLayout::Tree
    } else {
      StaticLayout::Baked
    }
  }
}

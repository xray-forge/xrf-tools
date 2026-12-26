use xrf_visual::{SectorGeometry, SectorPackage};

use crate::model::section_bytes::read_pods;
use crate::model::static_geometry_words::StaticGeometryWords;
use crate::model::static_layout::StaticLayout;
use crate::model::static_vertex_words::StaticVertexWords;

/// Sector packed for the static scene on a loader thread, with its geometry already in the arenas' format.
#[derive(Debug)]
pub struct StaticSector {
  pub package: SectorPackage,
  /// Geometry of the baked sections, in the baked layout.
  pub baked: StaticGeometryWords,
  /// Geometry of each instanced mesh in package order, in the layout of `StaticSector::get_instance_layout`.
  pub instances: Vec<StaticGeometryWords>,
}

impl From<SectorPackage> for StaticSector {
  /// Converts the package's geometries; one without indices becomes empty.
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
  /// Returns the layout of an instanced mesh: `Tree` when it has a second pair of texture coordinates, else `Baked`.
  pub fn get_instance_layout(geometry: &SectorGeometry) -> StaticLayout {
    if geometry.uv_components >= 4 {
      StaticLayout::Tree
    } else {
      StaticLayout::Baked
    }
  }
}

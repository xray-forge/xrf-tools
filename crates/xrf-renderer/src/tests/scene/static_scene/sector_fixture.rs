use std::ops::Range;
use std::slice::from_ref;

use xrf_math::glam::{Mat4, Vec3};
use xrf_math::{Aabb, Vector3d};
use xrf_renderer_contract::{
  StaticGeometryWords, StaticMeshCluster, StaticMeshRange, StaticSector, StaticSectorMesh, StaticSectorPlace,
  StaticSectorSection, StaticSectorSurface, VertexLayout,
};

/// Creates sector `sector` of two sections: a ground quad two metres across at the origin, and a triangle five metres
/// up and ten along.
pub(crate) fn create_sector(sector: u32) -> StaticSector {
  let positions: [[f32; 3]; 7] = [
    [-1.0, 0.0, -1.0],
    [1.0, 0.0, -1.0],
    [1.0, 0.0, 1.0],
    [-1.0, 0.0, 1.0],
    [9.0, 5.0, -1.0],
    [11.0, 5.0, -1.0],
    [10.0, 5.0, 1.0],
  ];

  pack_sector(sector, &positions, vec![0, 1, 2, 0, 2, 3, 4, 5, 6], &[0..6, 6..9])
}

/// Creates sector `sector` of one strip of `triangles` triangles a kilometre below the origin, out of every probe's
/// way, which makes the scene's arenas grow.
pub(crate) fn create_large_sector(sector: u32, triangles: u32) -> StaticSector {
  let positions: Vec<[f32; 3]> = (0..triangles + 2)
    .map(|vertex| [vertex as f32 * 0.01, -1000.0, (vertex % 2) as f32])
    .collect();
  let indices: Vec<u32> = (0..triangles)
    .flat_map(|triangle| [triangle, triangle + 1, triangle + 2])
    .collect();

  pack_sector(sector, &positions, indices, from_ref(&(0..triangles * 3)))
}

/// Creates the sector of [`create_sector`] with its mesh also standing as a tree at each of `places`.
pub(crate) fn create_sector_with_trees(sector: u32, places: &[Vec3]) -> StaticSector {
  let mut sector: StaticSector = create_sector(sector);

  sector.meshes.push(StaticSectorMesh {
    surface: StaticSectorSurface::default(),
    layout: VertexLayout::Tree,
    bands: vec![cut_range(&sector.baked, 0..sector.baked.indices.len() as u32)],
    geometry: sector.baked.clone(),
    detail_steps: 1,
    places: places
      .iter()
      .map(|place| StaticSectorPlace {
        transform: Mat4::from_translation(*place),
        hemi_scale: 1.0,
        hemi_offset: 0.0,
        impostor: None,
      })
      .collect(),
  });

  sector
}

fn cut_range(geometry: &StaticGeometryWords, indices: Range<u32>) -> StaticMeshRange {
  StaticMeshRange {
    clusters: StaticMeshCluster::cut(&geometry.words, &geometry.indices, indices.clone()),
    indices,
  }
}

/// Packs a sector of `positions` and `indices`, with a section for each index range of `sections`.
fn pack_sector(sector: u32, positions: &[[f32; 3]], indices: Vec<u32>, sections: &[Range<u32>]) -> StaticSector {
  let baked: StaticGeometryWords = StaticGeometryWords {
    words: positions
      .iter()
      .flat_map(|[x, y, z]| {
        [
          x.to_bits(),
          y.to_bits(),
          z.to_bits(),
          VertexLayout::NEUTRAL_BINORMAL,
          VertexLayout::NEUTRAL_NORMAL,
          VertexLayout::NEUTRAL_TANGENT,
          0,
          0,
        ]
      })
      .collect(),
    indices,
  };

  StaticSector {
    sector,
    sections: sections
      .iter()
      .map(|range| StaticSectorSection {
        surface: StaticSectorSurface::default(),
        mesh_count: 1,
        range: cut_range(&baked, range.clone()),
        bounds: Aabb::from_points(
          baked.indices[range.start as usize..range.end as usize]
            .iter()
            .map(|index| Vector3d::from(positions[*index as usize])),
        ),
      })
      .collect(),
    baked,
    ..StaticSector::default()
  }
}

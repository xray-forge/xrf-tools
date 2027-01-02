use std::ops::Range;

use xrf_math::glam::Mat4;
use xrf_renderer_contract::{
  StaticGeometryWords, StaticMeshRange, StaticSector, StaticSectorMesh, StaticSectorPlace, StaticSectorSection,
  StaticSectorSurface, VertexLayout,
};

use crate::contract::level::world_surface_geometry::WorldSurfaceGeometry;
use crate::contract::level::world_surface_span::WorldSurfaceSpan;
use crate::level::streaming::surface_tally::SurfaceTally;

const SURFACE: StaticSectorSurface = StaticSectorSurface {
  material: 7,
  sky_visibility: None,
  lightmap: None,
};

fn create_range(indices: Range<u32>) -> StaticMeshRange {
  StaticMeshRange {
    indices,
    clusters: Vec::new(),
  }
}

/// Two triangles over four vertices, the second of which has a fraction of its coordinate in its tangent.
fn create_geometry() -> StaticGeometryWords {
  let words: Vec<u32> = [(0u32, 0u32, 0u32), (1024, 0, 51 << 24), (1024, 2048, 0), (0, 512, 0)]
    .into_iter()
    .flat_map(|(u, v, tangent)| [0, 0, 0, 0, 0, tangent, u | (v << 16), 0])
    .collect();

  StaticGeometryWords {
    words,
    indices: vec![0, 1, 2, 0, 2, 3],
  }
}

/// Sector that draws each triangle as a section of one surface.
fn create_sector() -> StaticSector {
  StaticSector {
    baked: create_geometry(),
    sections: [(2, 0..3), (1, 3..6)]
      .into_iter()
      .map(|(mesh_count, indices)| StaticSectorSection {
        surface: SURFACE,
        mesh_count,
        range: create_range(indices),
        bounds: None,
      })
      .collect(),
    ..StaticSector::default()
  }
}

#[test]
fn surface_tally_counts_an_entry_across_its_sections() {
  let measured: Vec<WorldSurfaceGeometry> = SurfaceTally::measure(&create_sector()).list();
  let fraction: f32 = (1024.0 + 51.0 / 255.0) / 1024.0;

  assert_eq!(measured.len(), 1);
  assert_eq!(measured[0].shader_id, 7);
  assert_eq!(measured[0].drawables, 3);
  assert_eq!(measured[0].triangles, 2);
  assert_eq!(
    measured[0].span,
    Some(WorldSurfaceSpan {
      u_min: 0.0,
      u_max: fraction,
      v_min: 0.0,
      v_max: 2.0,
    })
  );
  // The second triangle does not use the vertex with the fraction, so it covers less.
  assert_eq!(
    measured[0].narrowest,
    Some(WorldSurfaceSpan {
      u_min: 0.0,
      u_max: 1.0,
      v_min: 0.0,
      v_max: 2.0,
    })
  );
}

#[test]
fn surface_tally_counts_the_finest_band_of_a_mesh_once_a_place() {
  let place: StaticSectorPlace = StaticSectorPlace {
    transform: Mat4::IDENTITY,
    sky_visibility_scale: 1.0,
    sky_visibility_offset: 0.0,
    impostor: None,
  };
  let sector: StaticSector = StaticSector {
    meshes: vec![StaticSectorMesh {
      surface: SURFACE,
      layout: VertexLayout::Tree,
      geometry: create_geometry(),
      bands: vec![create_range(0..6), create_range(3..6)],
      detail_steps: 2,
      places: vec![place; 5],
    }],
    ..StaticSector::default()
  };

  let measured: Vec<WorldSurfaceGeometry> = SurfaceTally::measure(&sector).list();

  assert_eq!((measured[0].drawables, measured[0].triangles), (5, 10));
  // A tree's shorts count 2048 a tile.
  assert_eq!(
    measured[0].span,
    Some(WorldSurfaceSpan {
      u_min: 0.0,
      u_max: 0.5,
      v_min: 0.0,
      v_max: 1.0,
    })
  );
}

#[test]
fn surface_tally_merges_sectors() {
  let mut tally: SurfaceTally = SurfaceTally::measure(&create_sector());

  tally.merge(SurfaceTally::measure(&create_sector()));

  let measured: Vec<WorldSurfaceGeometry> = tally.list();

  assert_eq!(measured[0].drawables, 6);
  assert_eq!(measured[0].triangles, 4);
}

#[test]
fn surface_tally_reads_no_coordinates_past_the_indices() {
  let mut short: StaticSector = create_sector();

  short.baked.indices.clear();

  let measured: Vec<WorldSurfaceGeometry> = SurfaceTally::measure(&short).list();

  assert_eq!(measured[0].triangles, 2);
  assert_eq!(measured[0].span, None);
}

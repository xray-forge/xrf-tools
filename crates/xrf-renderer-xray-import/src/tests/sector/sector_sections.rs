use xray_level::LevelVisualsChunk;
use xray_ogf::OgfSwiDataChunk;
use xrf_math::{Aabb, Vector3d};
use xrf_renderer_contract::{StaticMeshCluster, StaticSector, StaticSectorSection};
use xrf_visual::VisualSkipCause;

use crate::sector::imported_sector::ImportedSector;
use crate::tests::sector::level_fixtures::{
  PROGRESSIVE_WINDOWS, import_sector, new_chunk, new_drawable, new_geometry, new_hierarchy, new_progressive_drawable,
  new_progressive_drawable_from, new_progressive_geometry, new_visuals,
};

// Stored indices count from their visual's vertex base.
#[test]
fn test_moves_indices_onto_the_vertices_a_range_was_packed_at() {
  let run: LevelVisualsChunk = new_visuals(&[
    new_hierarchy(&[1, 2]),
    new_drawable(1, 0, 2, 0, 3),
    new_drawable(1, 2, 2, 3, 3),
  ]);

  let imported: ImportedSector = import_sector(&run, None, new_geometry());

  // The drawables store 0, 1, 0 and 1, 1, 0; each is moved to its packed vertices, and its winding is reversed.
  assert_eq!(imported.sector.baked.indices, vec![0, 0, 1, 3, 2, 3]);
  assert!(imported.skipped.is_empty());
}

#[test]
fn test_draws_the_visuals_of_one_surface_as_one_section() {
  let run: LevelVisualsChunk = new_visuals(&[
    new_hierarchy(&[1, 2, 3]),
    new_drawable(1, 0, 2, 0, 3),
    new_drawable(2, 0, 2, 0, 3),
    new_drawable(1, 2, 2, 3, 3),
  ]);

  let sector: StaticSector = import_sector(&run, None, new_geometry()).sector;
  let sections: &[StaticSectorSection] = &sector.sections;

  assert_eq!(sections.len(), 2);
  assert_eq!((sections[0].surface.material, sections[0].mesh_count), (1, 2));
  assert_eq!(sections[0].range.indices, 0..6);
  assert_eq!((sections[1].surface.material, sections[1].mesh_count), (2, 1));
  assert_eq!(sections[1].range.indices, 6..9);
}

#[test]
fn test_bounds_each_section_by_the_vertices_it_draws() {
  let run: LevelVisualsChunk = new_visuals(&[
    new_hierarchy(&[1, 2]),
    new_drawable(1, 0, 2, 0, 3),
    new_drawable(2, 2, 2, 3, 3),
  ]);

  let sector: StaticSector = import_sector(&run, None, new_geometry()).sector;
  let bounds: Vec<Option<Aabb>> = sector.sections.iter().map(|section| section.bounds).collect();

  assert_eq!(
    bounds,
    vec![
      Some(Aabb {
        min: Vector3d::new(0.0, 0.0, -2.0),
        max: Vector3d::new(1.0, 0.0, -1.0),
      }),
      Some(Aabb {
        min: Vector3d::new(0.0, 1.0, -4.0),
        max: Vector3d::new(1.0, 1.0, -3.0),
      }),
    ],
    "each around its own two vertices, not the sector's four"
  );
}

#[test]
fn test_cuts_each_drawable_of_a_section_into_clusters_of_its_own() {
  let run: LevelVisualsChunk = new_visuals(&[
    new_hierarchy(&[1, 2]),
    new_drawable(1, 0, 2, 0, 3),
    new_drawable(1, 2, 2, 3, 3),
  ]);

  let sector: StaticSector = import_sector(&run, None, new_geometry()).sector;
  let clusters: &[StaticMeshCluster] = &sector.sections[0].range.clusters;

  assert_eq!(
    clusters
      .iter()
      .map(|cluster| (cluster.first_index, cluster.triangles))
      .collect::<Vec<(u32, u32)>>(),
    vec![(0, 1), (3, 1)]
  );
}

#[test]
fn test_leaves_out_a_drawable_whose_range_it_cannot_read() {
  let run: LevelVisualsChunk = new_visuals(&[
    new_hierarchy(&[1, 2, 3]),
    new_drawable(1, 0, 2, 0, 3),
    new_drawable(1, 3, 9, 0, 3),
    // Room for as many vertices as this declares would take a hundred gigabytes.
    new_drawable(1, 0, u32::MAX, 0, 3),
  ]);

  let imported: ImportedSector = import_sector(&run, None, new_geometry());

  assert_eq!(
    imported.skipped.iter().map(|skip| skip.drawable).collect::<Vec<u32>>(),
    [2, 3]
  );
  assert_eq!(imported.skipped[0].cause, VisualSkipCause::Malformed);
  assert_eq!(imported.sector.baked.get_vertex_count(), 2, "the rest still packs");
  assert_eq!(imported.sector.baked.indices.len(), 3);
}

#[test]
fn test_imports_a_sector_that_reaches_nothing_as_an_empty_one() {
  let run: LevelVisualsChunk = new_visuals(&[new_hierarchy(&[])]);

  let sector: StaticSector = import_sector(&run, None, new_geometry()).sector;

  assert_eq!(sector.get_bytes(), 0);
  assert!(sector.sections.is_empty());
}

#[test]
fn test_bakes_a_progressive_static_at_its_whole_detail_alone() {
  let windowed: LevelVisualsChunk = new_visuals(&[
    new_hierarchy(&[1]),
    new_progressive_drawable(1, 4, 9, &PROGRESSIVE_WINDOWS),
  ]);
  let plain: LevelVisualsChunk = new_visuals(&[new_hierarchy(&[1]), new_drawable(1, 0, 4, 3, 6)]);

  let indices: Vec<u32> = import_sector(&windowed, None, new_progressive_geometry(false, &[]))
    .sector
    .baked
    .indices;

  assert_eq!(indices.len(), 6, "the whole detail's two triangles");
  assert_eq!(
    indices,
    import_sector(&plain, None, new_progressive_geometry(false, &[]))
      .sector
      .baked
      .indices
  );
}

#[test]
fn test_leaves_out_a_progressive_static_whose_windows_it_cannot_read() {
  let mut broken: Vec<u8> = new_drawable(1, 0, 4, 0, 9);

  broken.extend(new_chunk(OgfSwiDataChunk::CHUNK_ID, &[0; 3]));

  let run: LevelVisualsChunk = new_visuals(&[new_hierarchy(&[1, 2]), broken, new_drawable(1, 0, 4, 3, 6)]);

  let imported: ImportedSector = import_sector(&run, None, new_progressive_geometry(false, &[]));

  assert_eq!(imported.skipped.len(), 1);
  assert_eq!(imported.skipped[0].drawable, 1);
  assert_eq!(imported.sector.baked.indices.len(), 6, "the other drawable still packs");
}

#[test]
fn test_leaves_out_a_progressive_static_carrying_no_window() {
  let run: LevelVisualsChunk = new_visuals(&[new_hierarchy(&[1]), new_progressive_drawable(1, 4, 9, &[])]);

  let imported: ImportedSector = import_sector(&run, None, new_progressive_geometry(false, &[]));

  assert!(imported.sector.baked.indices.is_empty());
  assert!(
    imported.skipped[0]
      .reason
      .contains("MT_PROGRESSIVE and carries no slide window")
  );
}

// Added in 32 bits, the window's start would wrap back inside the buffer.
#[test]
fn test_leaves_out_a_drawable_whose_window_starts_past_what_a_buffer_addresses() {
  let run: LevelVisualsChunk = new_visuals(&[
    new_hierarchy(&[1]),
    new_progressive_drawable_from(1, 4, u32::MAX - 2, 9, &PROGRESSIVE_WINDOWS),
  ]);

  let imported: ImportedSector = import_sector(&run, None, new_progressive_geometry(false, &[]));

  assert!(imported.sector.baked.indices.is_empty());
  assert_eq!(imported.skipped[0].cause, VisualSkipCause::Malformed);
  assert!(imported.skipped[0].reason.contains("past what a buffer addresses"));
}

use xray_level::{LevelShadersChunk, LevelVisualsChunk};
use xray_ogf::OgfLodDefinitionChunk;
use xrf_math::glam::{Vec2, Vec3, Vec4};
use xrf_renderer_contract::{StaticSector, StaticSectorImpostorCorner};

use crate::sector::imported_sector::ImportedSector;
use crate::tests::sector::level_fixtures::{
  import_sector, new_chunk, new_hierarchy, new_lod, new_shaders, new_tree, new_tree_geometry, new_visuals,
};

fn list_place_impostors(sector: &StaticSector) -> Vec<Option<u32>> {
  sector.meshes[0].places.iter().map(|place| place.impostor).collect()
}

#[test]
fn test_imports_an_impostor_and_names_it_from_every_tree_of_its_clump() {
  let run: LevelVisualsChunk = new_visuals(&[
    new_hierarchy(&[1, 4]),
    new_lod(3, &[2, 3]),
    new_tree(1, 0, 2, 3, 100.0),
    new_tree(1, 0, 2, 3, -100.0),
    new_tree(1, 0, 2, 3, 50.0),
  ]);
  let table: LevelShadersChunk = new_shaders(&["", "trees\\trees/pine", "", "details\\lod/level_lods"]);

  let sector: StaticSector = import_sector(&run, Some(&table), new_tree_geometry()).sector;

  assert_eq!(sector.impostors.len(), 1);
  assert_eq!(sector.impostors[0].sphere, Vec4::new(1.0, 2.0, -3.0, 2.0));
  assert_eq!(sector.impostors[0].surface, 0);
  assert_eq!(sector.impostor_surfaces.len(), 1);
  assert_eq!(sector.impostor_surfaces[0].base_texture.as_deref(), Some("level_lods"));
  // The facet's plane z = 1 is mirrored.
  assert_eq!(
    sector.impostors[0].facets[1].corners[2],
    StaticSectorImpostorCorner {
      position: Vec3::new(1.0, 1.0, -1.0),
      uv: Vec2::ONE,
      sky_visibility: 77.0 / 255.0,
      sun: 16.0 / 255.0,
    }
  );
  // Visual 4 does not belong to the clump.
  assert_eq!(list_place_impostors(&sector), vec![Some(0), Some(0), None]);
}

#[test]
fn test_shares_a_surface_between_the_impostors_that_draw_it() {
  let run: LevelVisualsChunk = new_visuals(&[
    new_hierarchy(&[1, 2, 3]),
    new_lod(3, &[4]),
    new_lod(2, &[5]),
    new_lod(3, &[6]),
    new_tree(1, 0, 2, 3, 1.0),
    new_tree(1, 0, 2, 3, 2.0),
    new_tree(1, 0, 2, 3, 3.0),
  ]);

  let sector: StaticSector = import_sector(&run, None, new_tree_geometry()).sector;

  assert_eq!(
    sector
      .impostor_surfaces
      .iter()
      .map(|surface| surface.id)
      .collect::<Vec<u16>>(),
    vec![2, 3]
  );
  assert_eq!(
    sector
      .impostors
      .iter()
      .map(|impostor| impostor.surface)
      .collect::<Vec<u32>>(),
    vec![0, 1, 1]
  );
  assert_eq!(list_place_impostors(&sector), vec![Some(1), Some(0), Some(2)]);
}

#[test]
fn test_stands_a_clump_without_an_impostor_it_cannot_read() {
  let mut lod: Vec<u8> = new_lod(3, &[2]);
  let facets: usize = lod.len() - 8 - 896;

  // Cuts the impostor chunk short of its eight facets.
  lod.truncate(facets);
  lod.extend(new_chunk(OgfLodDefinitionChunk::CHUNK_ID, &[0; 100]));

  let run: LevelVisualsChunk = new_visuals(&[new_hierarchy(&[1]), lod, new_tree(1, 0, 2, 3, 100.0)]);

  let imported: ImportedSector = import_sector(&run, None, new_tree_geometry());

  assert!(imported.sector.impostors.is_empty());
  assert_eq!(list_place_impostors(&imported.sector), vec![None]);
  assert_eq!(imported.skipped[0].drawable, 1);
  assert!(imported.skipped[0].reason.contains("impostor"));
}

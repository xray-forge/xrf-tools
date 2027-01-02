use xray_level::LevelVisualsChunk;
use xrf_math::glam::{Mat4, Vec3};
use xrf_renderer_contract::{StaticSector, StaticSectorMesh, StaticSectorPlace};
use xrf_visual::VisualSkipCause;

use crate::sector::imported_sector::ImportedSector;
use crate::tests::sector::level_fixtures::{
  PROGRESSIVE_WINDOWS, Window, import_sector, new_geometry, new_hierarchy, new_lit_tree, new_progressive_geometry,
  new_progressive_tree, new_progressive_tree_without_table, new_tree, new_tree_geometry, new_visuals,
};

#[test]
fn test_packs_one_mesh_for_every_place_it_stands() {
  let run: LevelVisualsChunk = new_visuals(&[
    new_hierarchy(&[1, 2]),
    new_tree(1, 0, 2, 3, 100.0),
    new_tree(1, 0, 2, 3, -100.0),
  ]);

  let imported: ImportedSector = import_sector(&run, None, new_geometry());
  let [mesh]: &[StaticSectorMesh] = &imported.sector.meshes[..] else {
    panic!("one mesh, not {}", imported.sector.meshes.len());
  };

  assert!(imported.sector.baked.words.is_empty(), "a placed visual is not baked");
  assert_eq!(mesh.geometry.get_vertex_count(), 2);
  assert_eq!(mesh.bands.len(), 1);
  assert_eq!(mesh.bands[0].indices, 0..3);
  assert_eq!(
    mesh.places.iter().map(|place| place.transform).collect::<Vec<Mat4>>(),
    [100.0, -100.0].map(|x| Mat4::from_translation(Vec3::new(x, 0.0, 0.0)))
  );
}

// `FTreeVisual` halves both terms when reading and multiplies them by `ps_r__Tree_SBC` and 1.3333 when binding.
#[test]
fn test_scales_each_places_hemisphere_terms_as_the_engine_binds_them() {
  let run: LevelVisualsChunk = new_visuals(&[
    new_hierarchy(&[1, 2]),
    new_lit_tree(1, 0, 2, 3, 100.0, [0.8, 0.2]),
    new_lit_tree(1, 0, 2, 3, -100.0, [0.4, 0.6]),
  ]);

  let imported: ImportedSector = import_sector(&run, None, new_geometry());
  let places: &[StaticSectorPlace] = &imported.sector.meshes[0].places;
  let correction: f32 = 0.5 * 1.5 * 1.3333;

  assert_eq!(
    (places[0].sky_visibility_scale, places[0].sky_visibility_offset),
    (0.8 * correction, 0.2 * correction)
  );
  assert_eq!(
    (places[1].sky_visibility_scale, places[1].sky_visibility_offset),
    (0.4 * correction, 0.6 * correction)
  );
}

#[test]
fn test_keeps_places_of_different_surfaces_apart() {
  let run: LevelVisualsChunk = new_visuals(&[
    new_hierarchy(&[1, 2]),
    new_tree(1, 0, 2, 3, 100.0),
    new_tree(2, 0, 2, 3, -100.0),
  ]);

  let imported: ImportedSector = import_sector(&run, None, new_geometry());

  assert_eq!(
    imported
      .sector
      .meshes
      .iter()
      .map(|mesh| mesh.surface.material)
      .collect::<Vec<u16>>(),
    vec![1, 2]
  );
}

#[test]
fn test_packs_a_progressive_tree_whole_with_a_band_for_each_window() {
  let run: LevelVisualsChunk = new_visuals(&[new_hierarchy(&[1]), new_progressive_tree(1, 4, 9, 0)]);

  let imported: ImportedSector = import_sector(&run, None, new_progressive_geometry(true, &[&PROGRESSIVE_WINDOWS]));
  let mesh: &StaticSectorMesh = &imported.sector.meshes[0];

  assert_eq!(mesh.geometry.indices.len(), 9, "every window's indices, once");
  assert_eq!(mesh.detail_steps, 2);
  assert_eq!(mesh.bands.len(), 2);

  for (band, indices) in mesh.bands.iter().zip([3..9, 0..3]) {
    assert_eq!(band.indices, indices);
    assert_eq!(band.clusters.len(), 1, "cut from the band's own window");
    assert_eq!(band.clusters[0].first_index, indices.start);
    assert_eq!(band.clusters[0].triangles, indices.len() as u32 / 3);
  }
}

#[test]
fn test_cuts_a_table_of_many_windows_into_a_few_bands() {
  let windows: Vec<Window> = (0..10u32).map(|window| ((9 - window) * 3, 1, 3)).collect();
  let run: LevelVisualsChunk = new_visuals(&[new_hierarchy(&[1]), new_progressive_tree(1, 4, 30, 0)]);

  let imported: ImportedSector = import_sector(&run, None, new_progressive_geometry(true, &[&windows]));
  let mesh: &StaticSectorMesh = &imported.sector.meshes[0];

  assert_eq!(mesh.detail_steps, 10);
  // Windows 0, 2, 5 and 7.
  assert_eq!(
    mesh.bands.iter().map(|band| band.indices.start).collect::<Vec<u32>>(),
    vec![27, 21, 12, 6]
  );
}

#[test]
fn test_leaves_out_a_tree_whose_window_reaches_past_its_indices() {
  // In 32 bits the second one's offset and length would wrap back inside the indices.
  for window in [(6, 2, 4), (u32::MAX, 2, 4)] {
    let run: LevelVisualsChunk = new_visuals(&[new_hierarchy(&[1]), new_progressive_tree(1, 4, 9, 0)]);

    let imported: ImportedSector = import_sector(&run, None, new_progressive_geometry(true, &[&[window, (0, 1, 3)]]));

    assert!(imported.sector.meshes.is_empty());
    assert_eq!(imported.skipped[0].cause, VisualSkipCause::Malformed);
    assert!(imported.skipped[0].reason.contains("past the 9 the index chunk holds"));
  }
}

#[test]
fn test_leaves_out_every_place_of_a_tree_whose_indices_name_a_vertex_past_its_mesh() {
  let run: LevelVisualsChunk = new_visuals(&[
    new_hierarchy(&[1, 2]),
    new_tree(1, 0, 1, 3, 0.0),
    new_tree(1, 0, 1, 3, 5.0),
  ]);

  let imported: ImportedSector = import_sector(&run, None, new_tree_geometry());

  assert!(imported.sector.meshes.is_empty());
  assert_eq!(
    imported.skipped.iter().map(|skip| skip.drawable).collect::<Vec<u32>>(),
    vec![1, 2]
  );
  assert!(imported.skipped[0].reason.contains("references vertex 1, past the 1"));
}

// Drawing all the indices instead would draw every window at once.
#[test]
fn test_leaves_out_a_progressive_tree_whose_window_table_the_level_lacks() {
  let run: LevelVisualsChunk = new_visuals(&[
    new_hierarchy(&[1, 2]),
    new_progressive_tree(1, 4, 9, 5),
    new_progressive_tree_without_table(2, 4, 9),
  ]);

  let imported: ImportedSector = import_sector(&run, None, new_progressive_geometry(true, &[&PROGRESSIVE_WINDOWS]));

  assert!(imported.sector.meshes.is_empty());
  assert_eq!(imported.skipped.len(), 2);

  for (skip, reason) in imported.skipped.iter().zip([
    "slide window table 5 of the 1",
    "MT_TREE_PM and carries no slide window",
  ]) {
    assert_eq!(skip.cause, VisualSkipCause::Malformed);
    assert!(skip.reason.contains(reason), "{}", skip.reason);
  }
}

#[test]
fn test_holds_the_indices_of_the_only_window_alone() {
  let run: LevelVisualsChunk = new_visuals(&[new_hierarchy(&[1]), new_progressive_tree(1, 4, 9, 0)]);

  let sector: StaticSector =
    import_sector(&run, None, new_progressive_geometry(true, &[&PROGRESSIVE_WINDOWS[..1]])).sector;
  let mesh: &StaticSectorMesh = &sector.meshes[0];

  assert_eq!(mesh.geometry.indices.len(), 6);
  assert_eq!(mesh.bands.len(), 1);
  assert_eq!(mesh.bands[0].indices, 0..6);
}

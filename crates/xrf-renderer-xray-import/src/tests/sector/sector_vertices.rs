use xray_level::{LevelShadersChunk, LevelVisualsChunk};
use xrf_renderer_contract::{StaticSectorMesh, VertexLayout};
use xrf_visual::VisualSkipCause;

use crate::sector::imported_sector::ImportedSector;
use crate::tests::sector::level_fixtures::{
  GeomBuffer, import_sector, new_drawable, new_drawable_of_buffer, new_geometry, new_geometry_fixture, new_hierarchy,
  new_lightmapped_declaration, new_lightmapped_vertex, new_position_vertex, new_positions_declaration, new_shaders,
  new_tree, new_tree_geometry, new_vertex_lit_declaration, new_vertex_lit_vertex, new_visuals,
};

const STRIDE: usize = VertexLayout::STRIDE as usize;

const fn pack_shorts(low: i16, high: i16) -> u32 {
  u32::from_le_bytes([
    low.to_le_bytes()[0],
    low.to_le_bytes()[1],
    high.to_le_bytes()[0],
    high.to_le_bytes()[1],
  ])
}

#[test]
fn test_packs_the_stored_vertex_byte_for_byte_but_each_direction_z() {
  let run: LevelVisualsChunk = new_visuals(&[new_hierarchy(&[1]), new_drawable(1, 1, 1, 2, 3)]);
  let table: LevelShadersChunk = new_shaders(&["", "default/stone"]);

  let words: Vec<u32> = import_sector(&run, Some(&table), new_geometry_of_one_index())
    .sector
    .baked
    .words;

  // Stored in blue, green, red, alpha order: normal [0, 128, 255, 77], tangent [0, 128, 255, 0], binormal [255, 128, 0,
  // 0]. The position's z is mirrored too.
  assert_eq!(
    words,
    [
      1.0_f32.to_bits(),
      0.0_f32.to_bits(),
      (-2.0_f32).to_bits(),
      u32::from_le_bytes([0, 128, 0, 0]),
      u32::from_le_bytes([255, 128, 255, 77]),
      u32::from_le_bytes([255, 128, 255, 0]),
      pack_shorts(1024, 512),
      pack_shorts(16384, -16384),
    ]
  );
}

fn new_geometry_of_one_index() -> Vec<u8> {
  new_geometry_fixture(
    &[GeomBuffer {
      declaration: new_lightmapped_declaration(),
      vertices: vec![
        new_lightmapped_vertex(0.0, 0.0, 1.0),
        new_lightmapped_vertex(1.0, 0.0, 2.0),
      ],
    }],
    &[0; 6],
  )
}

#[test]
fn test_packs_a_baked_colour_in_place_of_a_missing_lightmap_coordinate() {
  let geometry: Vec<u8> = new_geometry_fixture(
    &[
      GeomBuffer {
        declaration: new_vertex_lit_declaration(),
        vertices: vec![new_vertex_lit_vertex(0.0, 0.0, 0.0, [16, 32, 64, 255])],
      },
      GeomBuffer {
        declaration: new_lightmapped_declaration(),
        vertices: vec![new_lightmapped_vertex(1.0, 0.0, 0.0)],
      },
    ],
    &[0, 0, 0],
  );
  let run: LevelVisualsChunk = new_visuals(&[
    new_hierarchy(&[1, 2]),
    new_drawable(1, 0, 1, 0, 3),
    new_drawable_of_buffer(1, 1, 0, 1, 0, 3),
  ]);

  let words: Vec<u32> = import_sector(&run, None, geometry).sector.baked.words;

  assert_eq!(words[VertexLayout::EXTRA], u32::from_le_bytes([16, 32, 64, 255]));
  assert_eq!(words[STRIDE + VertexLayout::EXTRA], pack_shorts(16384, -16384));
  // The vertex-lit declaration has neither of these.
  assert_eq!(words[VertexLayout::TANGENT], VertexLayout::NEUTRAL_TANGENT);
  assert_eq!(words[VertexLayout::BINORMAL], VertexLayout::NEUTRAL_BINORMAL);
}

#[test]
fn test_packs_neutral_values_for_what_a_declaration_lacks() {
  let geometry: Vec<u8> = new_geometry_fixture(
    &[GeomBuffer {
      declaration: new_positions_declaration(),
      vertices: vec![new_position_vertex(0.0, 1.0, 0.0)],
    }],
    &[0, 0, 0],
  );
  let run: LevelVisualsChunk = new_visuals(&[new_hierarchy(&[1]), new_drawable(1, 0, 1, 0, 3)]);

  let words: Vec<u32> = import_sector(&run, None, geometry).sector.baked.words;

  assert_eq!(
    words[VertexLayout::BINORMAL..],
    [
      VertexLayout::NEUTRAL_BINORMAL,
      VertexLayout::NEUTRAL_NORMAL,
      VertexLayout::NEUTRAL_TANGENT,
      0,
      0
    ]
  );
}

#[test]
fn test_packs_a_trees_mesh_in_its_own_layout() {
  let run: LevelVisualsChunk = new_visuals(&[new_hierarchy(&[1]), new_tree(1, 0, 2, 3, 100.0)]);

  let imported: ImportedSector = import_sector(&run, None, new_tree_geometry());
  let mesh: &StaticSectorMesh = &imported.sector.meshes[0];

  assert_eq!(mesh.layout, VertexLayout::Tree);
  assert_eq!(
    mesh.geometry.words[VertexLayout::UV..STRIDE],
    [pack_shorts(2048, 1024), pack_shorts(7, 9)]
  );
}

// A tree's four shorts do not fit the two of a baked surface.
#[test]
fn test_leaves_out_a_tree_declaration_baked_into_a_sector() {
  let run: LevelVisualsChunk = new_visuals(&[new_hierarchy(&[1]), new_drawable(1, 0, 2, 0, 3)]);

  let imported: ImportedSector = import_sector(&run, None, new_tree_geometry());

  assert_eq!(imported.skipped.len(), 1);
  assert_eq!(imported.skipped[0].cause, VisualSkipCause::Unsupported);
  assert!(imported.sector.baked.words.is_empty());
}

#[test]
fn test_packs_a_range_two_drawables_share_only_once() {
  let run: LevelVisualsChunk = new_visuals(&[
    new_hierarchy(&[1, 2]),
    new_drawable(1, 0, 2, 0, 3),
    new_drawable(1, 0, 2, 0, 3),
  ]);

  let imported: ImportedSector = import_sector(&run, None, new_geometry());

  assert_eq!(imported.sector.baked.get_vertex_count(), 2);
  assert_eq!(imported.sector.baked.indices.len(), 6, "both drawables still draw");
  assert!(imported.sector.meshes.is_empty());
}

//! Tests of packing one sector.

use xray_level::{LevelSectorComposition, LevelShadersChunk, LevelVisualsChunk};

use crate::data::sector::instance::sector_instance_group::SectorInstanceGroup;
use crate::data::sector::instance::sector_progressive::SectorProgressive;
use crate::data::sector::sector_attributes::SectorAttributes;
use crate::data::sector::sector_description::SectorDescription;
use crate::data::sector::sector_skip::SectorSkip;
use crate::data::visual::geometry::visual_clusters::VisualClusters;
use crate::data::visual::geometry::visual_draw_range::VisualDrawRange;
use crate::data::visual::geometry::visual_skip_cause::VisualSkipCause;
use crate::pack::sector::sector_package::SectorPackage;
use crate::pack::sector::sector_packer::SectorPacker;
use crate::pack::tests::sector::level_fixtures::{
  GeomBuffer, Window, new_chunk, new_drawable, new_drawable_of_buffer, new_geometry_fixture, new_hierarchy,
  new_lightmapped_declaration, new_lightmapped_vertex, new_lit_tree, new_lod, new_open_geometry, new_position_vertex,
  new_positions_declaration, new_progressive_drawable, new_progressive_drawable_from, new_progressive_tree,
  new_progressive_tree_without_table, new_shaders, new_slide_windows, new_tree, new_tree_declaration, new_tree_vertex,
  new_vertex_lit_declaration, new_vertex_lit_vertex, new_visuals,
};

fn new_geometry() -> Vec<u8> {
  new_geometry_fixture(
    &[GeomBuffer {
      declaration: new_lightmapped_declaration(),
      vertices: vec![
        new_lightmapped_vertex(0.0, 0.0, 1.0),
        new_lightmapped_vertex(1.0, 0.0, 2.0),
        new_lightmapped_vertex(0.0, 1.0, 3.0),
        new_lightmapped_vertex(1.0, 1.0, 4.0),
      ],
    }],
    &[0, 1, 0, 1, 1, 0],
  )
}

fn new_composition(run: &LevelVisualsChunk) -> LevelSectorComposition {
  LevelSectorComposition::of(run, 0)
}

fn new_read_indices(package: &SectorPackage) -> Vec<u32> {
  let section = package.description.geometry.indices;
  let start: usize = section.byte_offset as usize;

  package.buffer[start..start + section.byte_length as usize]
    .as_chunks::<4>()
    .0
    .iter()
    .map(|bytes| u32::from_le_bytes(*bytes))
    .collect()
}

fn new_read_bytes(
  package: &SectorPackage,
  section: crate::data::visual::geometry::visual_section::VisualSection,
) -> Vec<u8> {
  let start: usize = section.byte_offset as usize;

  package.buffer[start..start + section.byte_length as usize].to_vec()
}

fn new_read_shorts(
  package: &SectorPackage,
  section: crate::data::visual::geometry::visual_section::VisualSection,
) -> Vec<i16> {
  new_read_bytes(package, section)
    .as_chunks::<2>()
    .0
    .iter()
    .map(|bytes| i16::from_le_bytes(*bytes))
    .collect()
}

fn new_read_floats(
  package: &SectorPackage,
  section: crate::data::visual::geometry::visual_section::VisualSection,
) -> Vec<f32> {
  let start: usize = section.byte_offset as usize;

  package.buffer[start..start + section.byte_length as usize]
    .as_chunks::<4>()
    .0
    .iter()
    .map(|bytes| f32::from_le_bytes(*bytes))
    .collect()
}

#[test]
fn test_packs_a_sector_into_one_buffer_of_parallel_arrays() {
  let run: LevelVisualsChunk = new_visuals(&[
    new_hierarchy(&[1, 2]),
    new_drawable(1, 0, 2, 0, 3),
    new_drawable(1, 2, 2, 3, 3),
  ]);
  let table: LevelShadersChunk = new_shaders(&["", "default/stone,lmap"]);
  let source = new_open_geometry(new_geometry());

  let package: SectorPackage =
    SectorPacker::new(&run, Some(&table), &source).pack(0, &new_composition(&run), SectorAttributes::all());
  let description: &SectorDescription = &package.description;

  assert_eq!(description.sector, 0);
  assert_eq!(
    description.geometry.vertex_count, 4,
    "each drawable brought its own two vertices"
  );
  assert_eq!(description.geometry.index_count, 6);
  assert_eq!(description.geometry.positions.byte_length, 4 * 3 * 4);
  assert_eq!(
    description
      .geometry
      .normals
      .expect("a lightmapped sector carries normals")
      .byte_length,
    4 * 4,
    "four bytes a vertex, the hemisphere term riding in the fourth"
  );
  assert_eq!(
    description.geometry.uv_components, 2,
    "a baked coordinate, two shorts a vertex"
  );
  assert!(description.skipped.is_empty());
  assert_eq!(description.buffer_length as usize, package.buffer.len());
}

#[test]
fn test_packs_a_range_two_drawables_share_only_once() {
  let run: LevelVisualsChunk = new_visuals(&[
    new_hierarchy(&[1, 2]),
    new_drawable(1, 0, 2, 0, 3),
    new_drawable(1, 0, 2, 0, 3),
  ]);
  let source = new_open_geometry(new_geometry());

  let package: SectorPackage =
    SectorPacker::new(&run, None, &source).pack(0, &new_composition(&run), SectorAttributes::all());

  assert_eq!(
    package.description.geometry.vertex_count, 2,
    "one range, packed once rather than once for each of the two drawables that name it"
  );
  assert_eq!(package.description.geometry.index_count, 6, "both drawables still draw");
}

// Stored indices count from their visual's vertex base.
#[test]
fn test_moves_indices_onto_the_vertices_a_range_was_packed_at() {
  let run: LevelVisualsChunk = new_visuals(&[
    new_hierarchy(&[1, 2]),
    new_drawable(1, 0, 2, 0, 3),
    new_drawable(1, 2, 2, 3, 3),
  ]);
  let source = new_open_geometry(new_geometry());

  let package: SectorPackage =
    SectorPacker::new(&run, None, &source).pack(0, &new_composition(&run), SectorAttributes::all());

  // The drawables store 0, 1, 0 and 1, 1, 0; each is moved to its packed vertices, and its winding is reversed.
  assert_eq!(new_read_indices(&package), vec![0, 0, 1, 3, 2, 3]);
}

#[test]
fn test_groups_drawables_by_the_shader_entry_that_dresses_them() {
  let run: LevelVisualsChunk = new_visuals(&[
    new_hierarchy(&[1, 2, 3]),
    new_drawable(1, 0, 2, 0, 3),
    new_drawable(2, 0, 2, 0, 3),
    new_drawable(1, 2, 2, 3, 3),
  ]);
  let table: LevelShadersChunk = new_shaders(&[
    "",
    "def_shaders\\def_vertex/wall,wall_lm",
    "def_shaders\\def_aref/glass",
  ]);
  let source = new_open_geometry(new_geometry());

  let package: SectorPackage =
    SectorPacker::new(&run, Some(&table), &source).pack(0, &new_composition(&run), SectorAttributes::all());
  let sections = &package.description.sections;

  assert_eq!(sections.len(), 2, "two surfaces, two draws");
  assert_eq!(sections[0].surface.shader_id, 1);
  assert_eq!(
    sections[0].drawables,
    vec![1, 3],
    "both visuals of one surface draw together"
  );
  assert_eq!(
    sections[0].surface.shader_name.as_deref(),
    Some("def_shaders\\def_vertex")
  );
  assert_eq!(sections[0].surface.texture_name.as_deref(), Some("wall"));
  assert_eq!(sections[0].draw.start, 0);
  assert_eq!(sections[0].draw.count, 6);
  assert_eq!(sections[1].surface.shader_id, 2);
  assert_eq!(
    sections[1].draw.start, 6,
    "one section begins where the one before it ended"
  );
  assert_eq!(sections[1].draw.count, 3);
}

#[test]
fn test_bounds_each_section_by_the_vertices_it_draws() {
  let run: LevelVisualsChunk = new_visuals(&[
    new_hierarchy(&[1, 2]),
    new_drawable(1, 0, 2, 0, 3),
    new_drawable(2, 2, 2, 3, 3),
  ]);
  let table: LevelShadersChunk = new_shaders(&["", "def_shaders\\def_vertex/wall", "def_shaders\\def_vertex/floor"]);
  let source = new_open_geometry(new_geometry());

  let package: SectorPackage =
    SectorPacker::new(&run, Some(&table), &source).pack(0, &new_composition(&run), SectorAttributes::all());
  let centers: Vec<(f32, f32, f32)> = package
    .description
    .sections
    .iter()
    .map(|section| {
      let center = &section
        .bounds
        .as_ref()
        .expect("a section drawing vertices is bounded")
        .bounding_sphere
        .center;

      (center.x, center.y, center.z)
    })
    .collect();

  assert_eq!(
    centers,
    vec![(0.5, 0.0, -1.5), (0.5, 1.0, -3.5)],
    "each around its own two vertices, not the sector's four"
  );
}

#[test]
fn test_leaves_out_a_drawable_whose_range_it_cannot_read() {
  let run: LevelVisualsChunk = new_visuals(&[
    new_hierarchy(&[1, 2]),
    new_drawable(1, 0, 2, 0, 3),
    new_drawable(1, 3, 9, 0, 3),
  ]);
  let source = new_open_geometry(new_geometry());

  let package: SectorPackage =
    SectorPacker::new(&run, None, &source).pack(0, &new_composition(&run), SectorAttributes::all());

  assert_eq!(package.description.skipped.len(), 1);
  assert_eq!(package.description.skipped[0].drawable, 2);
  assert_eq!(package.description.skipped[0].cause, VisualSkipCause::Malformed);
  assert_eq!(
    package.description.geometry.vertex_count, 2,
    "the rest of the sector still packs"
  );
  assert_eq!(package.description.geometry.index_count, 3);
}

#[test]
fn test_carries_an_attribute_any_range_of_the_sector_declares() {
  let bytes: Vec<u8> = new_geometry_fixture(
    &[
      GeomBuffer {
        declaration: new_lightmapped_declaration(),
        vertices: vec![
          new_lightmapped_vertex(0.0, 0.0, 0.0),
          new_lightmapped_vertex(1.0, 0.0, 0.0),
        ],
      },
      GeomBuffer {
        declaration: new_positions_declaration(),
        vertices: vec![new_position_vertex(0.0, 1.0, 0.0), new_position_vertex(1.0, 1.0, 0.0)],
      },
    ],
    &[0, 1, 0],
  );
  let run: LevelVisualsChunk = new_visuals(&[
    new_hierarchy(&[1, 2]),
    new_drawable(1, 0, 2, 0, 3),
    new_drawable_of_buffer(1, 1, 0, 2, 0, 3),
  ]);
  let source = new_open_geometry(bytes);

  let package: SectorPackage =
    SectorPacker::new(&run, None, &source).pack(0, &new_composition(&run), SectorAttributes::all());
  let lightmap = package
    .description
    .geometry
    .lightmap_uvs
    .expect("a sector one of whose ranges is lightmapped");

  assert_eq!(package.description.geometry.vertex_count, 4);
  assert_eq!(
    lightmap.byte_length,
    4 * 2 * 2,
    "every vertex of the sector, not only the lit ones"
  );

  let coordinates: Vec<i16> = new_read_shorts(&package, lightmap);

  assert_eq!(
    &coordinates[4..],
    &[0, 0, 0, 0],
    "the range that carries none packs zeroes rather than a gap"
  );
}

#[test]
fn test_mirrors_the_level_into_renderer_space() {
  let run: LevelVisualsChunk = new_visuals(&[new_hierarchy(&[1]), new_drawable(1, 0, 2, 0, 3)]);
  let source = new_open_geometry(new_geometry());

  let package: SectorPackage =
    SectorPacker::new(&run, None, &source).pack(0, &new_composition(&run), SectorAttributes::all());
  let positions: Vec<f32> = new_read_floats(&package, package.description.geometry.positions);

  assert_eq!(positions, vec![0.0, 0.0, -1.0, 1.0, 0.0, -2.0]);
}

#[test]
fn test_packs_a_sector_that_reaches_nothing_into_an_empty_package() {
  let run: LevelVisualsChunk = new_visuals(&[new_hierarchy(&[])]);
  let source = new_open_geometry(new_geometry());

  let package: SectorPackage =
    SectorPacker::new(&run, None, &source).pack(7, &new_composition(&run), SectorAttributes::all());

  assert_eq!(package.description.sector, 7);
  assert_eq!(package.description.geometry.vertex_count, 0);
  assert_eq!(package.description.geometry.index_count, 0);
  assert!(package.description.sections.is_empty());
  assert!(package.description.bounds.is_none(), "nothing packed spans nothing");
}

#[test]
fn test_packs_a_visual_stored_in_its_own_space_as_an_instance() {
  let run: LevelVisualsChunk = new_visuals(&[new_hierarchy(&[1]), new_tree(1, 0, 2, 3, 100.0)]);
  let source = new_open_geometry(new_geometry());

  let package: SectorPackage =
    SectorPacker::new(&run, None, &source).pack(0, &new_composition(&run), SectorAttributes::all());

  assert_eq!(
    package.description.geometry.vertex_count, 0,
    "a placed visual is not baked into the sector"
  );
  assert_eq!(package.description.instances.len(), 1);

  let group: &SectorInstanceGroup = &package.description.instances[0];

  assert_eq!(group.instance_count, 1);
  assert_eq!(group.geometry.vertex_count, 2, "the mesh itself, in its own space");
  assert_eq!(group.drawables, vec![1]);

  // Row major, with the translation in the fourth row and mirrored into renderer space.
  let transforms: Vec<f32> = new_read_floats(&package, group.transforms);

  assert_eq!(transforms.len(), SectorInstanceGroup::FLOATS_PER_INSTANCE);
  assert_eq!(transforms[12], 100.0);
}

#[test]
fn test_packs_one_mesh_for_every_place_it_stands() {
  let run: LevelVisualsChunk = new_visuals(&[
    new_hierarchy(&[1, 2]),
    new_tree(1, 0, 2, 3, 100.0),
    new_tree(1, 0, 2, 3, -100.0),
  ]);
  let source = new_open_geometry(new_geometry());

  let package: SectorPackage =
    SectorPacker::new(&run, None, &source).pack(0, &new_composition(&run), SectorAttributes::all());

  assert_eq!(package.description.instances.len(), 1, "one mesh");

  let group: &SectorInstanceGroup = &package.description.instances[0];

  assert_eq!(group.instance_count, 2, "two places");
  assert_eq!(group.geometry.vertex_count, 2, "packed once, not once for each place");
  assert_eq!(group.drawables, vec![1, 2]);

  let transforms: Vec<f32> = new_read_floats(&package, group.transforms);

  assert_eq!(transforms.len(), 2 * SectorInstanceGroup::FLOATS_PER_INSTANCE);
  assert_eq!(transforms[12], 100.0);
  assert_eq!(transforms[12 + SectorInstanceGroup::FLOATS_PER_INSTANCE], -100.0);
}

#[test]
fn test_names_the_lightmaps_of_a_surface_by_their_slots_and_prefixes() {
  let run: LevelVisualsChunk = new_visuals(&[new_hierarchy(&[1]), new_drawable(1, 0, 2, 0, 3)]);
  let source = new_open_geometry(new_geometry());

  for (entry, lightmap, hemi) in [
    ("default/stone,lmap#1_1,lmap#1_2", Some("lmap#1_1"), Some("lmap#1_2")),
    ("default/stone,detail", None, None),
    ("default/stone", None, None),
  ] {
    let table: LevelShadersChunk = new_shaders(&["", entry]);
    let package: SectorPackage =
      SectorPacker::new(&run, Some(&table), &source).pack(0, &new_composition(&run), SectorAttributes::all());
    let surface = &package.description.sections[0].surface;

    assert_eq!(surface.lightmap.as_deref(), lightmap, "{entry}");
    assert_eq!(surface.hemi.as_deref(), hemi, "{entry}");
  }
}

// `FTreeVisual` halves both terms when reading and multiplies them by `ps_r__Tree_SBC` and 1.3333 when binding.
#[test]
fn test_packs_each_places_hemisphere_terms_beside_its_transform() {
  let run: LevelVisualsChunk = new_visuals(&[
    new_hierarchy(&[1, 2]),
    new_lit_tree(1, 0, 2, 3, 100.0, [0.8, 0.2]),
    new_lit_tree(1, 0, 2, 3, -100.0, [0.4, 0.6]),
  ]);
  let source = new_open_geometry(new_geometry());

  let package: SectorPackage =
    SectorPacker::new(&run, None, &source).pack(0, &new_composition(&run), SectorAttributes::all());

  let group: &SectorInstanceGroup = &package.description.instances[0];
  let hemi: Vec<f32> = new_read_floats(&package, group.hemi);
  let correction: f32 = 0.5 * 1.5 * 1.3333;

  assert_eq!(hemi.len(), 2 * SectorInstanceGroup::HEMI_FLOATS_PER_INSTANCE);
  assert_eq!(
    hemi,
    vec![0.8 * correction, 0.2 * correction, 0.4 * correction, 0.6 * correction]
  );
}

#[test]
fn test_keeps_instances_of_different_surfaces_apart() {
  let run: LevelVisualsChunk = new_visuals(&[
    new_hierarchy(&[1, 2]),
    new_tree(1, 0, 2, 3, 100.0),
    new_tree(2, 0, 2, 3, -100.0),
  ]);
  let source = new_open_geometry(new_geometry());

  let package: SectorPackage =
    SectorPacker::new(&run, None, &source).pack(0, &new_composition(&run), SectorAttributes::all());

  assert_eq!(package.description.instances.len(), 2);
  assert_eq!(package.description.instances[0].surface.shader_id, 1);
  assert_eq!(package.description.instances[1].surface.shader_id, 2);
}

#[test]
fn test_still_shares_a_range_no_transform_places() {
  let run: LevelVisualsChunk = new_visuals(&[
    new_hierarchy(&[1, 2]),
    new_drawable(1, 0, 2, 0, 3),
    new_drawable(1, 0, 2, 0, 3),
  ]);
  let source = new_open_geometry(new_geometry());

  let package: SectorPackage =
    SectorPacker::new(&run, None, &source).pack(0, &new_composition(&run), SectorAttributes::all());

  assert_eq!(package.description.geometry.vertex_count, 2);
  assert!(package.description.instances.is_empty());
}

#[test]
fn test_packs_the_stored_vertex_byte_for_byte_but_each_direction_z() {
  let run: LevelVisualsChunk = new_visuals(&[new_hierarchy(&[1]), new_drawable(1, 0, 1, 0, 3)]);
  let source = new_open_geometry(new_geometry());

  let package: SectorPackage =
    SectorPacker::new(&run, None, &source).pack(0, &new_composition(&run), SectorAttributes::all());
  let geometry = &package.description.geometry;

  // Stored in blue, green, red, alpha order: normal [0, 128, 255, 77], tangent [0, 128, 255, 0], binormal [255, 128, 0,
  // 0].
  assert_eq!(
    new_read_bytes(&package, geometry.normals.expect("normals")),
    vec![255, 128, 255, 77]
  );
  assert_eq!(
    new_read_bytes(&package, geometry.tangents.expect("tangents")),
    vec![255, 128, 255, 0]
  );
  assert_eq!(
    new_read_bytes(&package, geometry.binormals.expect("binormals")),
    vec![0, 128, 0, 0]
  );
  assert_eq!(new_read_shorts(&package, geometry.uvs.expect("uvs")), vec![1024, 512]);
  assert_eq!(
    new_read_shorts(&package, geometry.lightmap_uvs.expect("lightmap uvs")),
    vec![16384, -16384]
  );
}

#[test]
fn test_packs_a_baked_colour_and_widens_a_missing_lightmap_coordinate_to_zero() {
  let bytes: Vec<u8> = new_geometry_fixture(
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
  let source = new_open_geometry(bytes);

  let package: SectorPackage =
    SectorPacker::new(&run, None, &source).pack(0, &new_composition(&run), SectorAttributes::all());
  let geometry = &package.description.geometry;

  assert_eq!(
    new_read_shorts(&package, geometry.uvs.expect("uvs")),
    vec![1024, 512, 1024, 512]
  );
  assert_eq!(
    new_read_shorts(
      &package,
      geometry
        .lightmap_uvs
        .expect("a sector one of whose ranges is lightmapped")
    ),
    vec![0, 0, 16384, -16384]
  );
  // The vertex-lit range has no tangents or binormals, so it packs neutral ones.
  assert_eq!(
    &new_read_bytes(&package, geometry.tangents.expect("tangents"))[..4],
    &[128, 128, 128, 0]
  );
  assert_eq!(
    new_read_bytes(&package, geometry.colors.expect("colors")),
    vec![16, 32, 64, 255, 0, 0, 0, 255]
  );
}

#[test]
fn test_packs_only_the_attributes_the_caller_draws_with() {
  let bytes: Vec<u8> = new_geometry();
  let run: LevelVisualsChunk = new_visuals(&[new_hierarchy(&[1]), new_drawable(0, 0, 4, 0, 6)]);
  let source = new_open_geometry(bytes);

  let wanted: SectorAttributes = SectorAttributes {
    normals: true,
    uvs: true,
    ..SectorAttributes::default()
  };

  let package: SectorPackage = SectorPacker::new(&run, None, &source).pack(0, &new_composition(&run), wanted);
  let geometry = &package.description.geometry;

  assert!(geometry.normals.is_some(), "what the caller asked for is packed");
  assert!(geometry.uvs.is_some());
  assert!(
    geometry.tangents.is_none() && geometry.binormals.is_none(),
    "a tangent basis the caller never samples is not written"
  );
  assert!(
    geometry.lightmap_uvs.is_none(),
    "the declaration carries a lightmap coordinate and the caller did not ask for it"
  );
}

#[test]
fn test_packs_everything_a_sector_declares_for_a_caller_that_wants_it_all() {
  let bytes: Vec<u8> = new_geometry();
  let run: LevelVisualsChunk = new_visuals(&[new_hierarchy(&[1]), new_drawable(0, 0, 4, 0, 6)]);
  let source = new_open_geometry(bytes);

  let package: SectorPackage =
    SectorPacker::new(&run, None, &source).pack(0, &new_composition(&run), SectorAttributes::all());
  let geometry = &package.description.geometry;

  assert!(geometry.normals.is_some() && geometry.tangents.is_some() && geometry.binormals.is_some());
  assert!(geometry.uvs.is_some() && geometry.lightmap_uvs.is_some());
}

fn new_tree_geometry() -> Vec<u8> {
  new_geometry_fixture(
    &[GeomBuffer {
      declaration: new_tree_declaration(),
      vertices: vec![new_tree_vertex(0.0, 0.0, 0.0), new_tree_vertex(1.0, 0.0, 0.0)],
    }],
    &[0, 1, 0],
  )
}

#[test]
fn test_packs_a_trees_mesh_in_its_own_declaration() {
  let run: LevelVisualsChunk = new_visuals(&[new_hierarchy(&[1]), new_tree(1, 0, 2, 3, 100.0)]);
  let source = new_open_geometry(new_tree_geometry());

  let package: SectorPackage =
    SectorPacker::new(&run, None, &source).pack(0, &new_composition(&run), SectorAttributes::all());
  let geometry = &package.description.instances[0].geometry;

  assert_eq!(geometry.uv_components, 4);
  assert_eq!(
    new_read_shorts(&package, geometry.uvs.expect("uvs")),
    vec![2048, 1024, 7, 9, 2048, 1024, 7, 9]
  );
  assert!(geometry.lightmap_uvs.is_none(), "a tree's declaration carries none");
}

// A tree's four shorts cannot share an array with a baked surface's two.
#[test]
fn test_leaves_out_a_tree_declaration_baked_into_a_sector() {
  let run: LevelVisualsChunk = new_visuals(&[new_hierarchy(&[1]), new_drawable(1, 0, 2, 0, 3)]);
  let source = new_open_geometry(new_tree_geometry());

  let package: SectorPackage =
    SectorPacker::new(&run, None, &source).pack(0, &new_composition(&run), SectorAttributes::all());

  assert_eq!(package.description.skipped.len(), 1);
  assert_eq!(package.description.skipped[0].cause, VisualSkipCause::Unsupported);
  assert_eq!(package.description.geometry.vertex_count, 0);
}

#[test]
fn test_packs_an_impostor_and_names_it_from_every_tree_of_its_clump() {
  let run: LevelVisualsChunk = new_visuals(&[
    new_hierarchy(&[1, 4]),
    new_lod(3, &[2, 3]),
    new_tree(1, 0, 2, 3, 100.0),
    new_tree(1, 0, 2, 3, -100.0),
    new_tree(1, 0, 2, 3, 50.0),
  ]);
  let table: LevelShadersChunk = new_shaders(&["", "trees\\trees/pine", "", "details\\lod/level_lods"]);
  let source = new_open_geometry(new_tree_geometry());

  let package: SectorPackage =
    SectorPacker::new(&run, Some(&table), &source).pack(0, &new_composition(&run), SectorAttributes::all());
  let impostors = package
    .description
    .impostors
    .as_ref()
    .expect("a sector composing an impostor");

  assert_eq!(new_read_floats(&package, impostors.factors).len(), 1);
  assert_eq!(impostors.groups.len(), 1);
  assert_eq!(impostors.groups[0].surface.texture_name.as_deref(), Some("level_lods"));
  assert_eq!(new_read_floats(&package, impostors.spheres), vec![1.0, 2.0, -3.0, 2.0]);

  let corners: Vec<f32> = new_read_floats(&package, impostors.corners);

  assert_eq!(corners.len(), 32 * 8);
  // Third corner of the second facet: (1, 1) in the mirrored plane z = 1, its atlas coordinate and its terms.
  assert_eq!(
    &corners[(4 + 2) * 8..(4 + 3) * 8],
    &[1.0, 1.0, -1.0, 1.0, 1.0, 77.0 / 255.0, 16.0 / 255.0, 0.0]
  );
  assert_eq!(new_read_floats(&package, impostors.normals).len(), 8 * 4);

  // Trees 2 and 3 belong to the clump, and tree 4 does not.
  let group = &package.description.instances[0];
  let names: Vec<i32> = new_read_bytes(&package, group.impostors.expect("places naming an impostor"))
    .as_chunks::<4>()
    .0
    .iter()
    .map(|bytes| i32::from_le_bytes(*bytes))
    .collect();

  assert_eq!(group.drawables, vec![2, 3, 4]);
  assert_eq!(names, vec![0, 0, -1]);
}

/// Two windows over four vertices: one triangle first, then the two triangles of the finest level.
const PROGRESSIVE_INDICES: [u16; 9] = [0, 1, 2, 0, 1, 2, 1, 3, 2];

const PROGRESSIVE_WINDOWS: [Window; 2] = [(3, 2, 4), (0, 1, 3)];

#[test]
fn test_bakes_a_progressive_static_at_its_whole_detail_alone() {
  let windowed: LevelVisualsChunk = new_visuals(&[
    new_hierarchy(&[1]),
    new_progressive_drawable(1, 4, 9, &PROGRESSIVE_WINDOWS),
  ]);
  let plain: LevelVisualsChunk = new_visuals(&[new_hierarchy(&[1]), new_drawable(1, 0, 4, 3, 6)]);
  let source = new_open_geometry(new_progressive_geometry(false, &[]));

  let package: SectorPackage =
    SectorPacker::new(&windowed, None, &source).pack(0, &new_composition(&windowed), SectorAttributes::all());
  let expected: SectorPackage =
    SectorPacker::new(&plain, None, &source).pack(0, &new_composition(&plain), SectorAttributes::all());

  assert_eq!(new_read_indices(&package).len(), 6, "the whole detail's two triangles");
  assert_eq!(new_read_indices(&package), new_read_indices(&expected));
}

#[test]
fn test_packs_a_progressive_tree_whole_with_a_band_for_each_window() {
  let run: LevelVisualsChunk = new_visuals(&[new_hierarchy(&[1]), new_progressive_tree(1, 4, 9, 0)]);
  let source = new_open_geometry(new_progressive_geometry(true, &[&PROGRESSIVE_WINDOWS]));

  let package: SectorPackage =
    SectorPacker::new(&run, None, &source).pack(0, &new_composition(&run), SectorAttributes::all());
  let group: &SectorInstanceGroup = &package.description.instances[0];

  assert_eq!(
    group.geometry.indices.byte_length,
    9 * 4,
    "every window's indices, once"
  );
  assert_eq!(
    group.progressive,
    Some(SectorProgressive {
      bands: vec![
        VisualDrawRange { count: 6, start: 3 },
        VisualDrawRange { count: 3, start: 0 },
      ],
      windows: 2,
    })
  );
  // One cluster per band, cut from the band's own window.
  assert_eq!(
    new_read_bytes(&package, group.geometry.clusters.ranges)
      .as_chunks::<4>()
      .0
      .iter()
      .map(|bytes| u32::from_le_bytes(*bytes))
      .collect::<Vec<u32>>(),
    vec![
      3,
      2,
      VisualClusters::NO_DRAWABLE,
      0,
      0,
      1,
      VisualClusters::NO_DRAWABLE,
      0
    ]
  );
}

#[test]
fn test_cuts_a_table_of_many_windows_into_a_few_bands() {
  let windows: Vec<Window> = (0..10u32).map(|window| ((9 - window) * 3, 1, 3)).collect();
  let run: LevelVisualsChunk = new_visuals(&[new_hierarchy(&[1]), new_progressive_tree(1, 4, 30, 0)]);
  let source = new_open_geometry(new_progressive_geometry(true, &[&windows]));

  let package: SectorPackage =
    SectorPacker::new(&run, None, &source).pack(0, &new_composition(&run), SectorAttributes::all());
  let progressive: &SectorProgressive = package.description.instances[0].progressive.as_ref().expect("bands");

  assert_eq!(progressive.windows, 10);
  // Windows 0, 2, 5 and 7, at offsets 27, 21, 12 and 6.
  assert_eq!(
    progressive.bands.iter().map(|band| band.start).collect::<Vec<u32>>(),
    vec![27, 21, 12, 6]
  );
}

#[test]
fn test_leaves_out_a_tree_whose_window_reaches_past_its_indices() {
  let run: LevelVisualsChunk = new_visuals(&[new_hierarchy(&[1]), new_progressive_tree(1, 4, 9, 0)]);
  let source = new_open_geometry(new_progressive_geometry(true, &[&[(6, 2, 4), (0, 1, 3)]]));

  let package: SectorPackage =
    SectorPacker::new(&run, None, &source).pack(0, &new_composition(&run), SectorAttributes::all());

  assert!(package.description.instances.is_empty());
  assert_eq!(package.description.skipped[0].cause, VisualSkipCause::Malformed);
}

fn new_progressive_geometry(is_tree: bool, tables: &[&[Window]]) -> Vec<u8> {
  let vertices: Vec<Vec<u8>> = (0..4)
    .map(|index| {
      let at: f32 = index as f32;

      if is_tree {
        new_tree_vertex(at, 0.0, 0.0)
      } else {
        new_lightmapped_vertex(at, 0.0, 0.0)
      }
    })
    .collect();
  let declaration: Vec<u8> = if is_tree {
    new_tree_declaration()
  } else {
    new_lightmapped_declaration()
  };
  let indices: Vec<u16> = if tables.iter().any(|table| table.len() > 2) {
    [0u16, 1, 2].repeat(10)
  } else {
    PROGRESSIVE_INDICES.to_vec()
  };
  let mut bytes: Vec<u8> = new_geometry_fixture(&[GeomBuffer { declaration, vertices }], &indices);

  if !tables.is_empty() {
    bytes.extend(new_slide_windows(tables));
  }

  bytes
}

#[test]
fn test_cuts_each_drawable_of_a_section_into_clusters_of_its_own() {
  let run: LevelVisualsChunk = new_visuals(&[
    new_hierarchy(&[1, 2]),
    new_drawable(1, 0, 2, 0, 3),
    new_drawable(1, 2, 2, 3, 3),
  ]);
  let source = new_open_geometry(new_geometry());

  let package: SectorPackage =
    SectorPacker::new(&run, None, &source).pack(0, &new_composition(&run), SectorAttributes::all());
  let description: &SectorDescription = &package.description;
  let ranges: Vec<u32> = new_read_bytes(&package, description.geometry.clusters.ranges)
    .as_chunks::<4>()
    .0
    .iter()
    .map(|bytes| u32::from_le_bytes(*bytes))
    .collect();

  assert_eq!(description.sections.len(), 1, "one surface");
  assert_eq!(description.sections[0].draw, VisualDrawRange { count: 6, start: 0 });
  assert_eq!(
    ranges,
    vec![0, 1, 1, 0, 3, 1, 2, 0],
    "a triangle each, of drawables 1 and 2"
  );
}

#[test]
fn test_leaves_out_a_tree_whose_indices_name_a_vertex_past_its_mesh() {
  let run: LevelVisualsChunk = new_visuals(&[
    new_hierarchy(&[1, 2]),
    new_tree(1, 0, 1, 3, 0.0),
    new_tree(1, 0, 1, 3, 5.0),
  ]);
  let source = new_open_geometry(new_tree_geometry());

  let package: SectorPackage =
    SectorPacker::new(&run, None, &source).pack(0, &new_composition(&run), SectorAttributes::all());

  assert!(package.description.instances.is_empty());
  assert_eq!(
    package
      .description
      .skipped
      .iter()
      .map(|skip| skip.drawable)
      .collect::<Vec<u32>>(),
    vec![1, 2]
  );
  assert!(
    package.description.skipped[0]
      .reason
      .contains("references vertex 1, past the 1")
  );
}

// Added in 32 bits, the window's start would wrap back inside the buffer.
#[test]
fn test_leaves_out_a_drawable_whose_window_starts_past_what_a_buffer_addresses() {
  let run: LevelVisualsChunk = new_visuals(&[
    new_hierarchy(&[1]),
    new_progressive_drawable_from(1, 4, u32::MAX - 2, 9, &PROGRESSIVE_WINDOWS),
  ]);
  let source = new_open_geometry(new_progressive_geometry(false, &[]));

  let package: SectorPackage =
    SectorPacker::new(&run, None, &source).pack(0, &new_composition(&run), SectorAttributes::all());

  assert_eq!(package.description.geometry.index_count, 0);
  assert_eq!(package.description.skipped[0].cause, VisualSkipCause::Malformed);
  assert!(
    package.description.skipped[0]
      .reason
      .contains("past what a buffer addresses")
  );
}

// Added in 32 bits, the window's offset and length would wrap back inside the indices.
#[test]
fn test_leaves_out_a_tree_whose_window_wraps_past_what_32_bits_hold() {
  let run: LevelVisualsChunk = new_visuals(&[new_hierarchy(&[1]), new_progressive_tree(1, 4, 9, 0)]);
  let source = new_open_geometry(new_progressive_geometry(true, &[&[(u32::MAX, 2, 4), (0, 1, 3)]]));

  let package: SectorPackage =
    SectorPacker::new(&run, None, &source).pack(0, &new_composition(&run), SectorAttributes::all());

  assert!(package.description.instances.is_empty());
  assert!(
    package.description.skipped[0]
      .reason
      .contains("past the 9 the index chunk holds")
  );
}

#[test]
fn test_stands_a_clump_without_an_impostor_it_cannot_read() {
  let mut lod: Vec<u8> = new_lod(3, &[2]);
  let facets: usize = lod.len() - 8 - 896;

  // Cuts the impostor chunk short of its eight facets.
  lod.truncate(facets);
  lod.extend(new_chunk(xray_ogf::OgfLodDefinitionChunk::CHUNK_ID, &[0; 100]));

  let run: LevelVisualsChunk = new_visuals(&[new_hierarchy(&[1]), lod, new_tree(1, 0, 2, 3, 100.0)]);
  let source = new_open_geometry(new_tree_geometry());

  let package: SectorPackage =
    SectorPacker::new(&run, None, &source).pack(0, &new_composition(&run), SectorAttributes::all());

  assert!(package.description.impostors.is_none());
  assert_eq!(package.description.instances[0].drawables, vec![2]);
  assert!(package.description.instances[0].impostors.is_none());
  assert_eq!(package.description.skipped[0].drawable, 1);
  assert!(package.description.skipped[0].reason.contains("impostor"));
}

#[test]
fn test_leaves_out_a_progressive_static_whose_windows_it_cannot_read() {
  let mut broken: Vec<u8> = new_drawable(1, 0, 4, 0, 9);

  broken.extend(new_chunk(xray_ogf::OgfSwiDataChunk::CHUNK_ID, &[0; 3]));

  let run: LevelVisualsChunk = new_visuals(&[new_hierarchy(&[1, 2]), broken, new_drawable(1, 0, 4, 3, 6)]);
  let source = new_open_geometry(new_progressive_geometry(false, &[]));

  let package: SectorPackage =
    SectorPacker::new(&run, None, &source).pack(0, &new_composition(&run), SectorAttributes::all());

  assert_eq!(package.description.skipped.len(), 1);
  assert_eq!(package.description.skipped[0].drawable, 1);
  assert_eq!(
    package.description.geometry.index_count, 6,
    "the other drawable still packs"
  );
}

// Drawing all the indices instead would draw every window at once.
#[test]
fn test_leaves_out_a_progressive_tree_whose_window_table_the_level_lacks() {
  let run: LevelVisualsChunk = new_visuals(&[
    new_hierarchy(&[1, 2]),
    new_progressive_tree(1, 4, 9, 5),
    new_progressive_tree_without_table(2, 4, 9),
  ]);
  let source = new_open_geometry(new_progressive_geometry(true, &[&PROGRESSIVE_WINDOWS]));

  let package: SectorPackage =
    SectorPacker::new(&run, None, &source).pack(0, &new_composition(&run), SectorAttributes::all());
  let skipped: &[SectorSkip] = &package.description.skipped;

  assert!(package.description.instances.is_empty());
  assert_eq!(skipped.len(), 2);
  assert_eq!(skipped[0].cause, VisualSkipCause::Malformed);
  assert!(
    skipped[0].reason.contains("slide window table 5 of the 1"),
    "{}",
    skipped[0].reason
  );
  assert!(
    skipped[1].reason.contains("MT_TREE_PM and carries no slide window"),
    "{}",
    skipped[1].reason
  );
}

#[test]
fn test_leaves_out_a_progressive_static_carrying_no_window() {
  let run: LevelVisualsChunk = new_visuals(&[new_hierarchy(&[1]), new_progressive_drawable(1, 4, 9, &[])]);
  let source = new_open_geometry(new_progressive_geometry(false, &[]));

  let package: SectorPackage =
    SectorPacker::new(&run, None, &source).pack(0, &new_composition(&run), SectorAttributes::all());

  assert_eq!(package.description.geometry.index_count, 0);
  assert!(
    package.description.skipped[0]
      .reason
      .contains("MT_PROGRESSIVE and carries no slide window")
  );
}

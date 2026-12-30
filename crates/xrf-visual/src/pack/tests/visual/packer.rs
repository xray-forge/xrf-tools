//! Tests of packing OGF visuals.

use xray_ogf::{OgfFile, OgfGeometry, OgfVertex, OgfVertexData, OgfVertexLink, OgfVertexLinks};

use crate::data::visual::geometry::visual_draw_range::VisualDrawRange;
use crate::data::visual::geometry::visual_geometry::VisualGeometry;
use crate::data::visual::geometry::visual_skin::VisualSkin;
use crate::data::visual::geometry::visual_skip_cause::VisualSkipCause;
use crate::data::visual::geometry::visual_submesh::VisualSubmesh;
use crate::pack::tests::fixtures::{
  MODEL_TYPE_GEOMDEF_PM, MODEL_TYPE_GEOMDEF_ST, PROGRESSIVE_FINE_OFFSET, PROGRESSIVE_FINE_TRIANGLES,
  PROGRESSIVE_INDICES, bones, description, embedded_motions, geometry, geometry_of_unknown_format, kinematics,
  progressive_child, progressive_child_with_windows, skeleton, static_triangle_child, swi, textured, vector, vertex,
  visual, window,
};
use crate::pack::visual::visual_package::VisualPackage;
use crate::pack::visual::visual_packer::VisualPacker;

fn only_submesh(package: &VisualPackage) -> &VisualSubmesh {
  assert_eq!(package.description.submeshes.len(), 1, "expect exactly one submesh");

  &package.description.submeshes[0]
}

fn only_geometry(package: &VisualPackage) -> &VisualGeometry {
  only_submesh(package)
    .geometry()
    .expect("expect the only submesh to have packed")
}

fn skipped_reason(child: OgfFile) -> String {
  let package: VisualPackage = VisualPacker::pack(&skeleton(vec![child]));

  String::from(
    only_submesh(&package)
      .skipped_reason()
      .expect("expect the child to have been skipped"),
  )
}

#[test]
fn tells_a_visual_holding_skinned_vertices_from_one_of_static_vertices_alone() {
  let static_vertices = || OgfFile {
    geometry: Some(OgfGeometry {
      vertex_count: Some(0),
      indices: Some(Vec::new()),
      skin_bone_indices: Vec::new(),
      vertex_format: Some(0x112),
      vertices: Some(OgfVertexData::Static(Vec::new())),
    }),
    ..visual(MODEL_TYPE_GEOMDEF_ST)
  };

  assert!(VisualPacker::holds_skinned_vertices(&skeleton(vec![
    static_triangle_child()
  ])));
  assert!(VisualPacker::holds_skinned_vertices(&skeleton(vec![
    static_vertices(),
    static_triangle_child()
  ])));
  assert!(
    !VisualPacker::holds_skinned_vertices(&static_vertices()),
    "a visual that is its own piece"
  );
  assert!(!VisualPacker::holds_skinned_vertices(&skeleton(
    vec![static_vertices()]
  )));
  assert!(
    !VisualPacker::holds_skinned_vertices(&skeleton(vec![visual(MODEL_TYPE_GEOMDEF_ST)])),
    "no geometry"
  );
}

#[test]
fn draws_the_whole_index_buffer_of_a_static_submesh() {
  let package: VisualPackage = VisualPacker::pack(&skeleton(vec![static_triangle_child()]));
  let geometry: &VisualGeometry = only_geometry(&package);

  assert_eq!(geometry.vertex_count, 3);
  assert_eq!(geometry.index_count, 3);
  assert_eq!(
    geometry.detail_levels,
    vec![VisualDrawRange { start: 0, count: 3 }],
    "expect a static submesh to offer its whole buffer as its one level"
  );
}

#[test]
fn draws_only_detail_level_zero_of_a_progressive_submesh() {
  // Level 0 is at the end of the indices, as in shipped files, so drawing them all would give four triangles instead of
  // two.
  let package: VisualPackage = VisualPacker::pack(&skeleton(vec![progressive_child()]));
  let geometry: &VisualGeometry = only_geometry(&package);

  assert_eq!(geometry.index_count, PROGRESSIVE_INDICES.len() as u32);
  assert_eq!(
    geometry.get_default_level(),
    VisualDrawRange {
      start: PROGRESSIVE_FINE_OFFSET,
      count: u32::from(PROGRESSIVE_FINE_TRIANGLES) * 3,
    }
  );
  assert!(
    geometry.get_default_level().count < geometry.index_count,
    "expect the drawn range to be a slice of the buffer, not all of it"
  );
}

#[test]
fn ships_the_whole_index_buffer_and_every_usable_level_of_a_progressive_submesh() {
  let package: VisualPackage = VisualPacker::pack(&skeleton(vec![progressive_child()]));
  let geometry: &VisualGeometry = only_geometry(&package);

  assert_eq!(
    geometry.detail_levels,
    vec![
      VisualDrawRange {
        start: PROGRESSIVE_FINE_OFFSET,
        count: u32::from(PROGRESSIVE_FINE_TRIANGLES) * 3,
      },
      VisualDrawRange { start: 0, count: 12 },
    ]
  );
  assert_eq!(
    package.read_u16_section(geometry.indices).len(),
    PROGRESSIVE_INDICES.len()
  );
}

#[test]
fn drops_an_unusable_coarse_level_without_failing_the_submesh() {
  let package: VisualPackage = VisualPacker::pack(&skeleton(vec![progressive_child_with_windows(vec![
    window(PROGRESSIVE_FINE_OFFSET, PROGRESSIVE_FINE_TRIANGLES, 6),
    window(0, 64, 4),
  ])]));
  let geometry: &VisualGeometry = only_geometry(&package);

  assert_eq!(
    geometry.detail_levels,
    vec![VisualDrawRange {
      start: PROGRESSIVE_FINE_OFFSET,
      count: u32::from(PROGRESSIVE_FINE_TRIANGLES) * 3,
    }]
  );
}

#[test]
fn winds_each_triangle_in_place_so_detail_offsets_stay_valid() {
  // Read back from the buffer, because the range names the fine triangles only if winding never moved one.
  let package: VisualPackage = VisualPacker::pack(&skeleton(vec![progressive_child()]));
  let geometry: &VisualGeometry = only_geometry(&package);
  let indices: Vec<u16> = package.read_u16_section(geometry.indices);

  let start: usize = geometry.get_default_level().start as usize;
  let drawn: &[u16] = &indices[start..start + geometry.get_default_level().count as usize];

  assert_eq!(
    drawn,
    &[0, 4, 1, 1, 5, 2],
    "expect the fine triangles, wound the other way"
  );
  assert_eq!(
    &indices[0..6],
    &[0, 2, 1, 0, 3, 2],
    "expect the coarse level to keep its place at the head"
  );
}

#[test]
fn mirrors_z_on_positions_and_every_basis_vector() {
  // The fixture's tangent (1, 0, 0) lies in the mirror plane and stays; its binormal (0, 0, 1) flips.
  let child: OgfFile = OgfFile {
    geometry: Some(geometry(
      vec![vertex(vector(1.0, 2.0, 3.0), vector(0.0, 0.0, 1.0), 0.0, 0.0)],
      vec![0, 0, 0],
    )),
    ..visual(MODEL_TYPE_GEOMDEF_ST)
  };

  let package: VisualPackage = VisualPacker::pack(&skeleton(vec![child]));
  let geometry: &VisualGeometry = only_geometry(&package);

  assert_eq!(package.read_f32_section(geometry.positions), vec![1.0, 2.0, -3.0]);
  assert_eq!(package.read_f32_section(geometry.normals), vec![0.0, 0.0, -1.0]);
  assert_eq!(
    package.read_f32_section(geometry.tangents),
    vec![1.0, 0.0, 0.0],
    "the authored tangent ships, mirrored like the normal"
  );
  assert_eq!(
    package.read_f32_section(geometry.binormals),
    vec![0.0, 0.0, -1.0],
    "the authored binormal ships, mirrored like the normal"
  );
}

#[test]
fn keeps_the_uvs_of_every_vertex() {
  let child: OgfFile = OgfFile {
    geometry: Some(geometry(
      vec![
        vertex(vector(0.0, 0.0, 0.0), vector(0.0, 0.0, 1.0), 0.25, 0.75),
        vertex(vector(1.0, 0.0, 0.0), vector(0.0, 0.0, 1.0), 1.0, 0.0),
      ],
      vec![0, 1, 0],
    )),
    ..visual(MODEL_TYPE_GEOMDEF_ST)
  };

  let package: VisualPackage = VisualPacker::pack(&skeleton(vec![child]));
  let geometry: &VisualGeometry = only_geometry(&package);

  assert_eq!(package.read_f32_section(geometry.uvs), vec![0.25, 0.75, 1.0, 0.0]);
}

#[test]
fn measures_bounds_over_the_drawn_range_only() {
  // Only the coarse levels use vertex 3, the farthest out, so measuring the whole buffer would give a box a third
  // larger.
  let package: VisualPackage = VisualPacker::pack(&skeleton(vec![progressive_child()]));
  let geometry: &VisualGeometry = only_geometry(&package);

  assert_eq!(geometry.vertex_count, 6, "expect every vertex to still ship");
  assert_eq!(
    geometry.bounds.bounding_box.max,
    vector(5.0, 10.0, 0.0),
    "expect the box to reach vertex 5, which the drawn range uses"
  );
  assert_eq!(
    geometry.bounds.bounding_box.min,
    vector(0.0, 0.0, -15.0),
    "expect the near face to come from vertex 5 rather than from unused vertex 3"
  );
}

#[test]
fn measures_bounds_from_converted_geometry() {
  let package: VisualPackage = VisualPacker::pack(&skeleton(vec![static_triangle_child()]));
  let geometry: &VisualGeometry = only_geometry(&package);

  assert_eq!(geometry.bounds.bounding_box.min, vector(0.0, 0.0, 0.0));
  assert_eq!(geometry.bounds.bounding_box.max, vector(1.0, 1.0, 0.0));
  assert_eq!(geometry.bounds.bounding_sphere.center, vector(0.5, 0.5, 0.0));
}

#[test]
fn keeps_declared_and_computed_bounds_apart() {
  let package: VisualPackage = VisualPacker::pack(&skeleton(vec![static_triangle_child()]));

  assert_eq!(
    package.description.declared_bounds.bounding_box.min,
    vector(-1.0, -2.0, -6.0)
  );
  assert_eq!(
    package
      .description
      .computed_bounds
      .as_ref()
      .expect("expect measured bounds")
      .bounding_box
      .max,
    vector(1.0, 1.0, 0.0)
  );
}

#[test]
fn merges_computed_bounds_across_packed_submeshes_only() {
  let far_child: OgfFile = OgfFile {
    geometry: Some(geometry(
      vec![
        vertex(vector(10.0, 0.0, 0.0), vector(0.0, 0.0, 1.0), 0.0, 0.0),
        vertex(vector(10.0, 4.0, 0.0), vector(0.0, 0.0, 1.0), 0.0, 0.0),
        vertex(vector(10.0, 0.0, 4.0), vector(0.0, 0.0, 1.0), 0.0, 0.0),
      ],
      vec![0, 1, 2],
    )),
    ..visual(MODEL_TYPE_GEOMDEF_ST)
  };

  let package: VisualPackage = VisualPacker::pack(&skeleton(vec![
    static_triangle_child(),
    visual(MODEL_TYPE_GEOMDEF_ST),
    far_child,
  ]));

  let bounds = package.description.computed_bounds.expect("expect measured bounds");

  assert_eq!(bounds.bounding_box.min, vector(0.0, 0.0, -4.0));
  assert_eq!(bounds.bounding_box.max, vector(10.0, 4.0, 0.0));
}

#[test]
fn has_no_computed_bounds_when_nothing_packed() {
  let package: VisualPackage = VisualPacker::pack(&skeleton(vec![visual(MODEL_TYPE_GEOMDEF_ST)]));

  assert!(package.description.computed_bounds.is_none());
  assert_eq!(package.description.buffer_length, 0);
  assert!(package.buffer.is_empty());
}

#[test]
fn keeps_packing_after_a_skipped_child() {
  let package: VisualPackage =
    VisualPacker::pack(&skeleton(vec![visual(MODEL_TYPE_GEOMDEF_ST), static_triangle_child()]));

  assert_eq!(package.description.submeshes.len(), 2);
  assert!(package.description.submeshes[0].skipped_reason().is_some());
  assert!(package.description.submeshes[1].geometry().is_some());
  assert_eq!(package.description.submeshes[1].index, 1);
}

#[test]
fn reports_the_buffer_length_the_description_covers() {
  let package: VisualPackage = VisualPacker::pack(&skeleton(vec![progressive_child(), static_triangle_child()]));

  assert_eq!(package.description.buffer_length as usize, package.buffer.len());
}

#[test]
fn packs_a_single_level_visual_as_its_own_submesh() {
  let package: VisualPackage = VisualPacker::pack(&static_triangle_child());

  assert_eq!(only_geometry(&package).index_count, 3);
}

#[test]
fn carries_texture_and_shader_references_of_each_child() {
  let package: VisualPackage = VisualPacker::pack(&skeleton(vec![textured(
    "wpn\\wpn_ak74",
    "models\\weapons",
    static_triangle_child(),
  )]));

  let submesh: &VisualSubmesh = only_submesh(&package);

  assert_eq!(submesh.texture_name.as_deref(), Some("wpn\\wpn_ak74"));
  assert_eq!(submesh.shader_name.as_deref(), Some("models\\weapons"));
  assert_eq!(submesh.model_type_label, "MT_SKELETON_GEOMDEF_ST");
}

#[test]
fn labels_a_model_type_the_engine_has_no_name_for() {
  let package: VisualPackage = VisualPacker::pack(&visual(37));

  assert_eq!(package.description.model_type_label, "MT_UNKNOWN(37)");
}

#[test]
fn reports_bones_motion_refs_and_embedded_motions() {
  let file: OgfFile = OgfFile {
    // The engine finds a parent whatever its case.
    bones: Some(bones(&[("wpn_body", ""), ("magazin", "Wpn_Body")])),
    kinematics: Some(kinematics(&["dynamics\\weapons\\wpn_ak74\\wpn_ak74_hud_animation"])),
    motions: Some(embedded_motions(&["idle", "reload"])),
    description: Some(Ok(description("x:\\rawdata\\objects\\wpn_ak74.object"))),
    ..skeleton(vec![static_triangle_child()])
  };

  let package: VisualPackage = VisualPacker::pack(&file);

  assert_eq!(
    package.description.bones,
    vec![
      crate::data::visual::skeleton::visual_bone::VisualBone {
        name: String::from("wpn_body"),
        parent: String::new(),
        parent_index: None,
        bind_transform: None,
      },
      crate::data::visual::skeleton::visual_bone::VisualBone {
        name: String::from("magazin"),
        parent: String::from("Wpn_Body"),
        parent_index: Some(0),
        bind_transform: None,
      },
    ],
    "expect the hierarchy without positions, since this fixture carries no ik chunk"
  );
  assert_eq!(
    package.description.motion_refs,
    vec![String::from("dynamics\\weapons\\wpn_ak74\\wpn_ak74_hud_animation")]
  );
  assert_eq!(
    package.description.embedded_motions,
    vec![String::from("idle"), String::from("reload")],
    "expect the definition names, not the labels the payloads happen to carry"
  );
  assert_eq!(
    package.description.source_file.as_deref(),
    Some("x:\\rawdata\\objects\\wpn_ak74.object")
  );
}

#[test]
fn treats_an_empty_source_file_as_absent() {
  let file: OgfFile = OgfFile {
    description: Some(Ok(description(""))),
    ..skeleton(vec![static_triangle_child()])
  };

  assert!(VisualPacker::pack(&file).description.source_file.is_none());
}

#[test]
fn grades_a_coverage_gap_apart_from_a_broken_file() {
  let unsupported: OgfFile = OgfFile {
    geometry: Some(geometry_of_unknown_format(0xdead_beef, vec![0, 1, 2])),
    ..visual(MODEL_TYPE_GEOMDEF_ST)
  };
  let malformed: OgfFile = OgfFile {
    swi_data: Some(swi(vec![window(10, 2, 6)])),
    ..progressive_child()
  };

  let package: VisualPackage = VisualPacker::pack(&skeleton(vec![unsupported, malformed]));

  assert_eq!(
    package.description.submeshes[0].skipped().map(|(cause, _)| cause),
    Some(VisualSkipCause::Unsupported)
  );
  assert_eq!(
    package.description.submeshes[1].skipped().map(|(cause, _)| cause),
    Some(VisualSkipCause::Malformed)
  );
}

#[test]
fn skips_a_child_with_no_geometry_chunk() {
  assert_eq!(
    skipped_reason(visual(MODEL_TYPE_GEOMDEF_ST)),
    "Carries no geometry chunk"
  );
}

#[test]
fn skips_a_child_whose_vertex_format_has_no_known_layout() {
  let child: OgfFile = OgfFile {
    geometry: Some(geometry_of_unknown_format(0xdead_beef, vec![0, 1, 2])),
    ..visual(MODEL_TYPE_GEOMDEF_ST)
  };

  assert_eq!(skipped_reason(child), "Vertex format 0xdeadbeef has no known layout");
}

#[test]
fn skips_a_child_with_no_index_chunk() {
  let child: OgfFile = OgfFile {
    geometry: Some(OgfGeometry {
      indices: None,
      ..geometry(
        vec![vertex(vector(0.0, 0.0, 0.0), vector(0.0, 0.0, 1.0), 0.0, 0.0)],
        vec![],
      )
    }),
    ..visual(MODEL_TYPE_GEOMDEF_ST)
  };

  assert_eq!(skipped_reason(child), "Carries no index chunk");
}

#[test]
fn skips_a_child_with_an_empty_index_chunk() {
  let child: OgfFile = OgfFile {
    geometry: Some(geometry(
      vec![vertex(vector(0.0, 0.0, 0.0), vector(0.0, 0.0, 1.0), 0.0, 0.0)],
      vec![],
    )),
    ..visual(MODEL_TYPE_GEOMDEF_ST)
  };

  assert_eq!(skipped_reason(child), "Index chunk is empty");
}

#[test]
fn skips_a_child_whose_index_count_is_not_whole_triangles() {
  let child: OgfFile = OgfFile {
    geometry: Some(geometry(
      vec![vertex(vector(0.0, 0.0, 0.0), vector(0.0, 0.0, 1.0), 0.0, 0.0)],
      vec![0, 0, 0, 0],
    )),
    ..visual(MODEL_TYPE_GEOMDEF_ST)
  };

  assert_eq!(
    skipped_reason(child),
    "Index count 4 is not a whole number of triangles"
  );
}

#[test]
fn skips_a_progressive_child_with_no_detail_table() {
  // Drawing the whole buffer instead would draw every detail level at once.
  let child: OgfFile = OgfFile {
    swi_data: None,
    ..progressive_child()
  };

  assert_eq!(
    skipped_reason(child),
    "Progressive geometry carries no detail table, so its full detail range is unknown"
  );
}

#[test]
fn skips_a_progressive_child_whose_detail_level_leaves_the_index_buffer() {
  let child: OgfFile = OgfFile {
    swi_data: Some(swi(vec![window(9, 2, 6)])),
    ..progressive_child()
  };

  assert_eq!(
    skipped_reason(child),
    "Detail level 0 draws 6 indices from offset 9, past the 12 the index chunk holds"
  );
}

#[test]
fn skips_a_progressive_child_whose_detail_level_starts_inside_a_triangle() {
  let child: OgfFile = OgfFile {
    swi_data: Some(swi(vec![window(1, 2, 6)])),
    ..progressive_child()
  };

  assert_eq!(
    skipped_reason(child),
    "Detail level 0 draws from offset 1, which starts no triangle"
  );
}

#[test]
fn skips_a_progressive_child_whose_detail_level_wraps_past_what_32_bits_hold() {
  // Added in 32 bits, the offset would wrap back inside the buffer.
  let child: OgfFile = OgfFile {
    swi_data: Some(swi(vec![window(u32::MAX, 2, 6)])),
    ..progressive_child()
  };

  assert_eq!(
    skipped_reason(child),
    format!(
      "Detail level 0 draws 6 indices from offset {}, past the 12 the index chunk holds",
      u32::MAX
    )
  );
}

#[test]
fn skips_a_child_whose_drawn_range_addresses_a_missing_vertex() {
  let child: OgfFile = OgfFile {
    geometry: Some(geometry(
      vec![
        vertex(vector(0.0, 0.0, 0.0), vector(0.0, 0.0, 1.0), 0.0, 0.0),
        vertex(vector(1.0, 0.0, 0.0), vector(0.0, 0.0, 1.0), 0.0, 0.0),
        vertex(vector(0.0, 1.0, 0.0), vector(0.0, 0.0, 1.0), 0.0, 0.0),
      ],
      vec![0, 1, 9],
    )),
    ..visual(MODEL_TYPE_GEOMDEF_ST)
  };

  assert_eq!(
    skipped_reason(child),
    "Drawn range references vertex 9, past the 3 the vertex chunk holds"
  );
}

#[test]
fn ignores_an_out_of_range_index_outside_the_drawn_range() {
  let child: OgfFile = OgfFile {
    geometry: Some(geometry(
      (0..6)
        .map(|index| vertex(vector(index as f32, 0.0, 0.0), vector(0.0, 0.0, 1.0), 0.0, 0.0))
        .collect(),
      vec![99, 98, 97, 0, 2, 3, 0, 1, 4, 1, 2, 5],
    )),
    swi_data: Some(swi(vec![window(
      PROGRESSIVE_FINE_OFFSET,
      PROGRESSIVE_FINE_TRIANGLES,
      6,
    )])),
    ..visual(MODEL_TYPE_GEOMDEF_PM)
  };

  let package: VisualPackage = VisualPacker::pack(&skeleton(vec![child]));

  assert!(only_submesh(&package).geometry().is_some());
}

#[test]
fn drops_a_coarse_level_addressing_a_missing_vertex() {
  // The run names a missing vertex, so each window is checked on its own.
  let child: OgfFile = OgfFile {
    geometry: Some(geometry(
      (0..6)
        .map(|index| vertex(vector(index as f32, 0.0, 0.0), vector(0.0, 0.0, 1.0), 0.0, 0.0))
        .collect(),
      vec![0, 2, 3, 0, 1, 4, 1, 2, 5, 99, 98, 97],
    )),
    swi_data: Some(swi(vec![window(0, 3, 6), window(9, 1, 3)])),
    ..visual(MODEL_TYPE_GEOMDEF_PM)
  };

  let package: VisualPackage = VisualPacker::pack(&skeleton(vec![child]));

  assert_eq!(
    only_geometry(&package).detail_levels,
    vec![VisualDrawRange { start: 0, count: 9 }]
  );
}

#[test]
fn packs_four_skinning_links_per_vertex_whatever_the_vertex_carries() {
  // One vertex links two bones and the other one; both are padded to four links with zero weights.
  let mut two_link: OgfVertex = vertex(vector(0.0, 0.0, 0.0), vector(0.0, 0.0, 1.0), 0.0, 0.0);

  two_link.links = OgfVertexLinks::from([
    OgfVertexLink { bone: 1, weight: 0.75 },
    OgfVertexLink { bone: 0, weight: 0.25 },
  ]);

  let file: OgfFile = OgfFile {
    bones: Some(bones(&[("root", ""), ("child", "root")])),
    ..skeleton(vec![OgfFile {
      geometry: Some(geometry(
        vec![
          two_link,
          vertex(vector(1.0, 0.0, 0.0), vector(0.0, 1.0, 0.0), 1.0, 0.0),
          vertex(vector(0.0, 1.0, 0.0), vector(1.0, 0.0, 0.0), 0.0, 1.0),
        ],
        vec![0, 1, 2],
      )),
      ..visual(MODEL_TYPE_GEOMDEF_ST)
    }])
  };

  let package: VisualPackage = VisualPacker::pack(&file);
  let geometry: &VisualGeometry = only_geometry(&package);
  let skin: &VisualSkin = geometry
    .skin
    .as_ref()
    .expect("expect skinned geometry to carry skin sections");

  assert_eq!(
    package.read_u16_section(skin.indices),
    vec![1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    "expect four bone indices per vertex, padded with bone zero"
  );
  assert_eq!(
    package.read_f32_section(skin.weights),
    vec![0.75, 0.25, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0],
    "expect the padding links to be weighted to nothing"
  );
}

#[test]
fn leaves_a_visual_with_no_bones_unskinned() {
  let package: VisualPackage = VisualPacker::pack(&skeleton(vec![static_triangle_child()]));

  assert_eq!(only_geometry(&package).skin, None);
}

#[test]
fn skips_a_submesh_skinned_to_a_bone_the_skeleton_does_not_have() {
  let mut stray: OgfVertex = vertex(vector(0.0, 0.0, 0.0), vector(0.0, 0.0, 1.0), 0.0, 0.0);

  stray.links = OgfVertexLinks::from([OgfVertexLink { bone: 4, weight: 1.0 }]);

  let file: OgfFile = OgfFile {
    bones: Some(bones(&[("root", "")])),
    ..skeleton(vec![OgfFile {
      geometry: Some(geometry(
        vec![
          stray,
          vertex(vector(1.0, 0.0, 0.0), vector(0.0, 1.0, 0.0), 1.0, 0.0),
          vertex(vector(0.0, 1.0, 0.0), vector(1.0, 0.0, 0.0), 0.0, 1.0),
        ],
        vec![0, 1, 2],
      )),
      ..visual(MODEL_TYPE_GEOMDEF_ST)
    }])
  };

  let package: VisualPackage = VisualPacker::pack(&file);
  let submesh: &VisualSubmesh = only_submesh(&package);

  assert_eq!(
    submesh.skipped(),
    Some((
      VisualSkipCause::Malformed,
      "A vertex is skinned to bone 4, and the skeleton has 1"
    ))
  );
}

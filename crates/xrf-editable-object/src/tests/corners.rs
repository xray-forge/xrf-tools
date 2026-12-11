use xrf_chunk::ChunkLayout;
use xrf_error::XrfResult;
use xrf_math::{Aabb, Vector2d, Vector3d};

use crate::mesh::editable_face::EditableFace;
use crate::mesh::editable_face_corner::EditableFaceCorner;
use crate::mesh::editable_mesh::EditableMesh;
use crate::mesh::editable_mesh_corners::EditableMeshCorners;
use crate::mesh::vmap::editable_vmap::EditableVMap;
use crate::mesh::vmap::editable_vmap_kind::EditableVMapKind;
use crate::mesh::vmap::editable_vmap_point::EditableVMapPoint;
use crate::mesh::vmap::editable_vmap_reference::EditableVMapReference;

// A map of one entry, at the mesh's first point.
fn vmap(name: &str, kind: EditableVMapKind, values: &[f32]) -> EditableVMap {
  EditableVMap {
    name: String::from(name),
    dimension: values.len() as u8,
    kind,
    values: values.to_vec(),
    vertex_indices: vec![0],
    polygon_indices: None,
  }
}

// One triangle whose corner `n` takes reference `n`, each reference naming the first entry of the maps listed.
fn triangle(vmaps: Vec<EditableVMap>, references: [&[u32]; 3]) -> EditableMesh {
  EditableMesh {
    name: String::from("triangle"),
    bounds: Aabb::of_point(&Vector3d::ZERO),
    flags: 0,
    options: None,
    points: vec![Vector3d::ZERO, Vector3d::X, Vector3d::Z],
    has_point_faces: false,
    faces: vec![EditableFace {
      corners: [0, 1, 2].map(|index| EditableFaceCorner {
        point: index,
        vmap_reference: index,
      }),
    }],
    smoothing_groups: None,
    corner_normals: None,
    vmap_references: references
      .iter()
      .map(|maps| EditableVMapReference {
        points: maps
          .iter()
          .map(|vmap| EditableVMapPoint { vmap: *vmap, index: 0 })
          .collect(),
      })
      .collect(),
    surface_faces: Vec::new(),
    vmaps: Some(vmaps),
    layout: ChunkLayout::default(),
  }
}

#[test]
fn takes_the_first_uv_map_a_corner_names_and_zero_where_it_names_none() -> XrfResult {
  let mesh: EditableMesh = triangle(
    vec![
      vmap("bone", EditableVMapKind::Weight, &[1.0]),
      vmap("first", EditableVMapKind::Uv, &[0.25, 0.5]),
      vmap("second", EditableVMapKind::Uv, &[0.75, 1.0]),
      vmap("short", EditableVMapKind::Uv, &[0.5]),
    ],
    [&[0, 1, 2], &[0], &[3, 1]],
  );

  assert_eq!(
    mesh.get_first_texture_coordinates()?,
    [[Vector2d::new(0.25, 0.5), Vector2d::ZERO, Vector2d::ZERO]]
  );

  Ok(())
}

#[test]
fn refuses_a_corner_naming_what_its_mesh_lacks() {
  let sound = || triangle(vec![vmap("map", EditableVMapKind::Uv, &[0.0, 0.0])], [&[0]; 3]);
  let refusal = |spoil: fn(&mut EditableMesh)| -> String {
    let mut mesh: EditableMesh = sound();

    spoil(&mut mesh);

    EditableMeshCorners::without_normals(&mesh)
      .read_faces(|_| Ok(()))
      .expect_err("Expect the broken mesh refused")
      .to_string()
  };

  assert!(
    EditableMeshCorners::without_normals(&sound())
      .read_faces(|_| Ok(()))
      .is_ok()
  );

  for (error, named) in [
    (refusal(|mesh| mesh.faces[0].corners[1].point = 9), "names point 9"),
    (
      refusal(|mesh| mesh.faces[0].corners[1].vmap_reference = 9),
      "names vertex map reference 9",
    ),
    (
      refusal(|mesh| mesh.vmap_references[1].points[0].vmap = 9),
      "names vertex map 9",
    ),
    (
      refusal(|mesh| mesh.vmap_references[1].points[0].index = 9),
      "names entry 9 of vertex map 'map'",
    ),
  ] {
    assert!(error.contains(named), "{error}");
  }
}

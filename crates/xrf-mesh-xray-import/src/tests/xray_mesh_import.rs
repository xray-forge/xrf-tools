use xray_ogf::{OgfFile, OgfModelType, OgfSlideWindow, OgfSwiDataChunk, OgfVertexData, OgfVertexLink};
use xrf_mesh::{Mesh, MeshDetailLevel, MeshSkin, MeshTangents};

use crate::tests::fixtures::{geometry, model, part, skinned_vertex, static_vertex};
use crate::xray_mesh_error::XrayMeshError;
use crate::xray_mesh_import::XrayMeshImport;

const LINKS: [OgfVertexLink; 2] = [
  OgfVertexLink { bone: 3, weight: 0.75 },
  OgfVertexLink { bone: 1, weight: 0.25 },
];

fn skinned_part(model_type: OgfModelType) -> OgfFile {
  part(
    model_type,
    Some(geometry(OgfVertexData::Skinned(vec![skinned_vertex(&LINKS); 3]))),
  )
}

fn static_part() -> OgfFile {
  part(
    OgfModelType::Normal,
    Some(geometry(OgfVertexData::Static(vec![static_vertex(); 3]))),
  )
}

#[test]
fn reads_a_skinned_part_as_stored() {
  assert_eq!(
    XrayMeshImport::read_skinned(&skinned_part(OgfModelType::SkeletonGeomdefSt), 4),
    Ok(Mesh {
      material: Some("act\\act_coat\\models.model".into()),
      positions: vec![[1.0, 2.0, 3.0]; 3],
      normals: vec![[0.0, 0.0, 1.0]; 3],
      tangents: Some(MeshTangents {
        tangents: vec![[1.0, 0.0, 0.0]; 3],
        binormals: vec![[0.0, 1.0, 0.0]; 3],
      }),
      uvs: vec![[0.25, 0.75]; 3],
      skin: Some(MeshSkin {
        bones: vec![[3, 1, 0, 0]; 3],
        weights: vec![[0.75, 0.25, 0.0, 0.0]; 3],
      }),
      indices: vec![0, 1, 2],
      detail_levels: Vec::new(),
    })
  );
}

#[test]
fn reads_a_static_part_with_its_first_uvs_and_no_tangents() {
  assert_eq!(
    XrayMeshImport::read_static(&static_part()),
    Ok(Mesh {
      material: Some("act\\act_coat\\models.model".into()),
      positions: vec![[1.0, 2.0, 3.0]; 3],
      normals: vec![[0.0, 0.0, 1.0]; 3],
      uvs: vec![[0.25, 0.75]; 3],
      indices: vec![0, 1, 2],
      ..Mesh::default()
    })
  );
}

#[test]
fn leaves_the_vertices_of_a_model_without_bones_rigid() {
  let mesh: Mesh = XrayMeshImport::read_skinned(&skinned_part(OgfModelType::SkeletonGeomdefSt), 0).expect("a mesh");

  assert_eq!(mesh.skin, None);
}

#[test]
fn refuses_a_bone_the_model_does_not_have() {
  assert_eq!(
    XrayMeshImport::read_skinned(&skinned_part(OgfModelType::SkeletonGeomdefSt), 3),
    Err(XrayMeshError::Malformed(
      "A vertex is skinned to bone 3, and the skeleton has 3".into()
    ))
  );
}

#[test]
fn reads_the_detail_table_of_a_progressive_part_and_refuses_one_without() {
  let mut progressive: OgfFile = skinned_part(OgfModelType::SkeletonGeomdefPm);

  assert!(matches!(
    XrayMeshImport::read_skinned(&progressive, 4),
    Err(XrayMeshError::Malformed(_))
  ));

  progressive.swi_data = Some(OgfSwiDataChunk {
    reserved: [0; 4],
    windows: vec![OgfSlideWindow {
      offset: 6,
      num_tris: 2,
      num_verts: 3,
    }],
  });

  assert_eq!(
    XrayMeshImport::read_skinned(&progressive, 4)
      .expect("a mesh")
      .detail_levels,
    [MeshDetailLevel { start: 6, count: 6 }]
  );
}

#[test]
fn refuses_vertices_of_the_other_kind() {
  assert!(matches!(
    XrayMeshImport::read_static(&skinned_part(OgfModelType::SkeletonGeomdefSt)),
    Err(XrayMeshError::Unsupported(_))
  ));
  assert!(matches!(
    XrayMeshImport::read_skinned(&static_part(), 4),
    Err(XrayMeshError::Unsupported(_))
  ));
}

#[test]
fn lists_the_children_of_a_model_or_the_file_itself() {
  let whole: OgfFile = static_part();
  let split: OgfFile = model(vec![static_part(), static_part()]);

  assert_eq!(XrayMeshImport::list_parts(&whole).len(), 1);
  assert_eq!(XrayMeshImport::list_parts(&split).len(), 2);
}

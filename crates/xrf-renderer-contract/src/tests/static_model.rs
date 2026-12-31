use std::sync::Arc;

use xrf_math::glam::Vec4;
use xrf_math::{Aabb, Sphere, Vector3d};
use xrf_mesh::MeshSkin;
use xrf_visual::{
  VisualBounds, VisualDescription, VisualDrawRange, VisualGeometry, VisualMesh, VisualPackage, VisualSubmesh,
};

use crate::model::static_mesh_cluster::StaticMeshCluster;
use crate::model::static_model::StaticModel;

fn bounds() -> VisualBounds {
  VisualBounds {
    bounding_box: Aabb {
      min: Vector3d::ZERO,
      max: Vector3d::ZERO,
    },
    bounding_sphere: Sphere {
      center: Vector3d::ZERO,
      radius: 0.0,
    },
  }
}

fn row(triangles: u16, detail_levels: Vec<VisualDrawRange>) -> (VisualGeometry, VisualMesh) {
  let positions: Vec<[f32; 3]> = (0..triangles)
    .flat_map(|at| {
      let x: f32 = f32::from(at);

      [[x, -1.0, 0.0], [x, 1.0, 0.0], [x, 0.0, 0.0]]
    })
    .collect();
  let count: usize = positions.len();

  (
    VisualGeometry {
      vertex_count: count as u32,
      index_count: count as u32,
      is_skinned: false,
      detail_levels,
      bounds: bounds(),
    },
    VisualMesh {
      positions,
      normals: vec![[1.0; 3]; count],
      tangents: vec![[1.0; 3]; count],
      binormals: vec![[1.0; 3]; count],
      uvs: vec![[0.0; 2]; count],
      skin: None,
      indices: (0..count as u32).collect(),
    },
  )
}

/// Creates a visual of one triangle, then of `second`.
fn visual_with(second: (VisualGeometry, VisualMesh)) -> VisualPackage {
  let (geometries, meshes): (Vec<VisualGeometry>, Vec<VisualMesh>) =
    [row(1, vec![VisualDrawRange { start: 0, count: 3 }]), second]
      .into_iter()
      .unzip();

  VisualPackage {
    description: VisualDescription {
      version: 4,
      model_type: 0,
      model_type_label: String::new(),
      shader_id: 0,
      source_file: None,
      declared_bounds: bounds(),
      computed_bounds: None,
      submeshes: geometries
        .into_iter()
        .zip(0..)
        .map(|(geometry, index)| VisualSubmesh {
          index,
          model_type: 0,
          model_type_label: String::new(),
          texture_name: None,
          shader_name: None,
          content: geometry.into(),
        })
        .collect(),
      bones: Vec::new(),
      motion_refs: Vec::new(),
      embedded_motions: Vec::new(),
    },
    meshes: meshes.into_iter().map(|it| Some(Arc::new(it))).collect(),
  }
}

fn visual() -> VisualPackage {
  visual_with(row(
    200,
    vec![
      VisualDrawRange { start: 0, count: 600 },
      VisualDrawRange { start: 210, count: 390 },
    ],
  ))
}

fn cluster(first_index: u32, first: u32, end: u32) -> StaticMeshCluster {
  let (from, to): (f32, f32) = (first as f32, (end - 1) as f32);

  StaticMeshCluster {
    first_index,
    triangles: end - first,
    sphere: Vec4::new(f32::midpoint(from, to), 0.0, 0.0, ((to - from) / 2.0).hypot(1.0)),
  }
}

fn assert_clusters(found: &[StaticMeshCluster], expected: &[StaticMeshCluster]) {
  assert_eq!(found.len(), expected.len());

  for (found, expected) in found.iter().zip(expected) {
    assert_eq!(found.first_index, expected.first_index);
    assert_eq!(found.triangles, expected.triangles);
    assert!(
      found.sphere.abs_diff_eq(expected.sphere, 1e-3),
      "{found:?} is not {expected:?}"
    );
  }
}

#[test]
fn cuts_only_the_level_drawn_into_clusters() {
  let finest: StaticModel = StaticModel::pack_at(&visual(), &[], 0, 0.0);
  let coarsest: StaticModel = StaticModel::pack_at(&visual(), &[], 0, 1.0);

  assert_eq!(finest.parts[1].indices, 3..603);
  assert_clusters(
    &finest.parts[1].clusters,
    &[cluster(3, 0, 128), cluster(3 + 128 * 3, 128, 200)],
  );
  assert_eq!(coarsest.parts[1].indices, 3..393);
  assert_clusters(
    &coarsest.parts[1].clusters,
    &[cluster(3, 70, 198), cluster(3 + 128 * 3, 198, 200)],
  );
}

#[test]
fn draws_a_part_of_more_vertices_than_16_bits_count_after_another() {
  const TRIANGLES: u16 = 22_000;

  let count: u32 = u32::from(TRIANGLES) * 3;
  let package: VisualPackage = visual_with(row(TRIANGLES, vec![VisualDrawRange { start: 0, count }]));
  let model: StaticModel = StaticModel::pack_at(&package, &[], 0, 0.0);
  let drawn: u32 = model.parts[1].clusters.iter().map(|it| it.triangles).sum();

  assert_eq!(model.parts[1].indices, 3..3 + count);
  assert_eq!(model.indices, (0..3 + count).collect::<Vec<u32>>());
  assert_eq!(drawn, u32::from(TRIANGLES));
}

#[test]
fn packs_a_vertex_and_its_bones_into_words() {
  let (geometry, mesh): (VisualGeometry, VisualMesh) = row(1, vec![VisualDrawRange { start: 0, count: 3 }]);
  let mut package: VisualPackage = visual();

  package.description.submeshes.truncate(1);
  package.description.submeshes[0].content = VisualGeometry {
    is_skinned: true,
    ..geometry
  }
  .into();
  package.meshes = vec![Some(Arc::new(VisualMesh {
    positions: vec![[1.0, 2.0, 3.0]; 3],
    normals: vec![[0.0, 0.0, 1.0]; 3],
    tangents: vec![[1.0, 0.0, 0.0]; 3],
    binormals: vec![[0.0, -1.0, 0.0]; 3],
    uvs: vec![[0.25, 0.75]; 3],
    skin: Some(MeshSkin {
      bones: vec![[1, 2, 300, 0]; 3],
      weights: vec![[1.0, 0.5, 2.0, 0.0]; 3],
    }),
    ..mesh
  }))];

  let model: StaticModel = StaticModel::pack_at(&package, &[], 0, 0.0);

  assert_eq!(model.words.len(), 24);
  assert_eq!(model.words[..3], [1.0, 2.0, 3.0].map(f32::to_bits));
  assert_eq!(model.words[3..6], [0x0080_0080, 0x0080_80FF, 0x00FF_8080]);
  assert_eq!(model.words[6..8], [0.25, 0.75].map(f32::to_bits));
  assert_eq!(
    model.skin.expect("the part is skinned").links[..2],
    [0x00FF_0201, 0x00FF_80FF],
    "a bone and a weight past a byte are its greatest"
  );
}

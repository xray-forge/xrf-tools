use std::ops::Range;

use xrf_math::glam::{Vec3, Vec4};
use xrf_mesh::MeshSkin;

use crate::model::static_mesh_cluster::StaticMeshCluster;
use crate::model::static_mesh_description::StaticMeshDescription;
use crate::model::static_model::StaticModel;
use crate::model::static_model_description::StaticModelDescription;

struct Row {
  positions: Vec<[f32; 3]>,
  directions: Vec<[f32; 3]>,
  uvs: Vec<[f32; 2]>,
  indices: Vec<u32>,
}

impl Row {
  fn new(triangles: u16) -> Self {
    let positions: Vec<[f32; 3]> = (0..triangles)
      .flat_map(|at| {
        let x: f32 = f32::from(at);

        [[x, -1.0, 0.0], [x, 1.0, 0.0], [x, 0.0, 0.0]]
      })
      .collect();
    let count: usize = positions.len();

    Self {
      positions,
      directions: vec![[1.0; 3]; count],
      uvs: vec![[0.0; 2]; count],
      indices: (0..count as u32).collect(),
    }
  }

  fn describe(&self, drawn: Range<usize>) -> StaticMeshDescription<'_> {
    StaticMeshDescription {
      positions: &self.positions,
      normals: &self.directions,
      tangents: &self.directions,
      binormals: &self.directions,
      uvs: &self.uvs,
      skin: None,
      indices: &self.indices,
      drawn,
      material: Default::default(),
    }
  }
}

fn pack(meshes: Vec<StaticMeshDescription<'_>>, bones: Option<u32>) -> StaticModel {
  StaticModel::pack(
    StaticModelDescription {
      meshes,
      sphere: Vec4::ZERO,
      bounds: [Vec3::ZERO; 2],
      bones,
    },
    0,
  )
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
fn cuts_only_the_indices_drawn_into_clusters() {
  let (first, second): (Row, Row) = (Row::new(1), Row::new(200));
  let whole: StaticModel = pack(vec![first.describe(0..3), second.describe(0..600)], None);
  let partial: StaticModel = pack(vec![first.describe(0..3), second.describe(210..600)], None);

  assert_eq!(whole.parts[1].indices, 3..603);
  assert_clusters(
    &whole.parts[1].clusters,
    &[cluster(3, 0, 128), cluster(3 + 128 * 3, 128, 200)],
  );
  assert_eq!(partial.parts[1].indices, 3..393);
  assert_clusters(
    &partial.parts[1].clusters,
    &[cluster(3, 70, 198), cluster(3 + 128 * 3, 198, 200)],
  );
}

#[test]
fn draws_a_mesh_of_more_vertices_than_16_bits_count_after_another() {
  const TRIANGLES: u16 = 22_000;

  let count: u32 = u32::from(TRIANGLES) * 3;
  let (first, second): (Row, Row) = (Row::new(1), Row::new(TRIANGLES));
  let model: StaticModel = pack(vec![first.describe(0..3), second.describe(0..count as usize)], None);
  let drawn: u32 = model.parts[1].clusters.iter().map(|it| it.triangles).sum();

  assert_eq!(model.parts[1].indices, 3..3 + count);
  assert_eq!(model.indices, (0..3 + count).collect::<Vec<u32>>());
  assert_eq!(drawn, u32::from(TRIANGLES));
}

#[test]
fn leaves_out_a_mesh_that_indexes_past_its_vertices_and_draws_the_next() {
  let (broken, whole): (Row, Row) = (
    Row {
      indices: vec![0, 1, 3],
      ..Row::new(1)
    },
    Row::new(1),
  );
  let model: StaticModel = pack(
    vec![broken.describe(0..3), broken.describe(0..6), whole.describe(0..3)],
    None,
  );

  assert_eq!(model.parts.len(), 1);
  assert_eq!(model.parts[0].indices, 0..3);
  assert_eq!(model.indices, [0, 1, 2]);
}

#[test]
fn packs_a_vertex_and_its_bones_into_words() {
  let row: Row = Row::new(1);
  let skin: MeshSkin = MeshSkin {
    bones: vec![[1, 2, 300, 0]; 3],
    weights: vec![[1.0, 0.5, 2.0, 0.0]; 3],
  };
  let model: StaticModel = pack(
    vec![StaticMeshDescription {
      positions: &[[1.0, 2.0, 3.0]; 3],
      normals: &[[0.0, 0.0, 1.0]; 3],
      tangents: &[[1.0, 0.0, 0.0]; 3],
      binormals: &[[0.0, -1.0, 0.0]; 3],
      uvs: &[[0.25, 0.75]; 3],
      skin: Some(&skin),
      ..row.describe(0..3)
    }],
    Some(3),
  );

  assert_eq!(model.words.len(), 24);
  assert_eq!(model.words[..3], [1.0, 2.0, 3.0].map(f32::to_bits));
  assert_eq!(model.words[3..6], [0x0080_0080, 0x0080_80FF, 0x00FF_8080]);
  assert_eq!(model.words[6..8], [0.25, 0.75].map(f32::to_bits));
  assert_eq!(
    model.skin.expect("the model is skinned").links[..2],
    [0x00FF_0201, 0x00FF_80FF],
    "a bone and a weight past a byte are its greatest"
  );
}

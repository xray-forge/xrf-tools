use xrf_math::glam::{Vec3, Vec4Swizzles};

use crate::{StaticMeshCluster, VertexLayout};

fn pack_positions(positions: &[Vec3]) -> Vec<u32> {
  positions
    .iter()
    .flat_map(|position| {
      let mut words: Vec<u32> = position.to_array().map(f32::to_bits).to_vec();

      words.resize(VertexLayout::STRIDE as usize, 0);

      words
    })
    .collect()
}

#[test]
fn a_range_is_cut_into_runs_bounded_by_their_own_vertices() {
  // A strip of 150 quads, each one metre wide, along X.
  let positions: Vec<Vec3> = (0..=150u16)
    .flat_map(|column| [0.0, 1.0].map(|y| Vec3::new(f32::from(column), y, 0.0)))
    .collect();
  let indices: Vec<u32> = (0..150u32)
    .flat_map(|quad| [0, 1, 2, 2, 1, 3].map(|corner| quad * 2 + corner))
    .collect();

  let clusters: Vec<StaticMeshCluster> = StaticMeshCluster::cut(&pack_positions(&positions), &indices, 0..900);

  assert_eq!(
    clusters
      .iter()
      .map(|cluster| (cluster.first_index, cluster.triangles))
      .collect::<Vec<(u32, u32)>>(),
    [(0, 128), (384, 128), (768, 44)]
  );
  assert!(clusters[0].sphere.xyz().abs_diff_eq(Vec3::new(32.0, 0.5, 0.0), 1e-3));
  assert!(clusters[2].sphere.xyz().abs_diff_eq(Vec3::new(139.0, 0.5, 0.0), 1e-3));

  for cluster in &clusters {
    let start: usize = cluster.first_index as usize;

    assert!(
      indices[start..start + cluster.triangles as usize * 3]
        .iter()
        .all(|index| positions[*index as usize].distance(cluster.sphere.xyz()) <= cluster.sphere.w + 1e-3)
    );
  }
}

// A damaged mesh may end in one or two stray indices; an empty cluster would make the cull and draw count back from
// zero.
#[test]
fn a_range_is_cut_into_its_whole_triangles_alone() {
  let words: Vec<u32> = pack_positions(&[Vec3::ZERO, Vec3::X, Vec3::Y]);
  let indices: [u32; 5] = [0, 1, 2, 0, 1];

  let clusters: Vec<StaticMeshCluster> = StaticMeshCluster::cut(&words, &indices, 0..5);

  assert_eq!(clusters.len(), 1);
  assert_eq!((clusters[0].first_index, clusters[0].triangles), (0, 1));
  assert!(StaticMeshCluster::cut(&words, &indices, 0..2).is_empty());
  assert!(
    StaticMeshCluster::cut(&words, &indices, 3..9).is_empty(),
    "a range past the indices"
  );
}

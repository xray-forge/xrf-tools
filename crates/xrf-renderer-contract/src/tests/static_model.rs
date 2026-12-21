use xrf_math::glam::Vec4;
use xrf_math::{Aabb, Sphere, Vector3d};
use xrf_visual::{
  VisualBounds, VisualBufferBuilder, VisualDescription, VisualDrawRange, VisualGeometry, VisualPackage, VisualSubmesh,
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

/// A row of `triangles` triangles two metres wide, one unit apart along x, drawn at each of `levels`.
fn row(builder: &mut VisualBufferBuilder, triangles: u16, levels: Vec<VisualDrawRange>) -> VisualGeometry {
  let positions: Vec<f32> = (0..triangles)
    .flat_map(|at| {
      let x: f32 = f32::from(at);

      [x, -1.0, 0.0, x, 1.0, 0.0, x, 0.0, 0.0]
    })
    .collect();
  let directions: Vec<f32> = positions.iter().map(|_| 1.0).collect();
  let indices: Vec<u16> = (0..triangles * 3).collect();

  VisualGeometry {
    vertex_count: indices.len() as u32,
    index_count: indices.len() as u32,
    positions: builder.push_f32_section(&positions),
    normals: builder.push_f32_section(&directions),
    tangents: builder.push_f32_section(&directions),
    binormals: builder.push_f32_section(&directions),
    uvs: builder.push_f32_section(&vec![0.0; indices.len() * 2]),
    indices: builder.push_u16_section(&indices),
    skin: None,
    detail_levels: levels,
    bounds: bounds(),
  }
}

/// A visual of one triangle, then a progressive row of 200 whose coarser level is its last 130.
fn visual() -> VisualPackage {
  let mut builder: VisualBufferBuilder = VisualBufferBuilder::new();
  let geometries: [VisualGeometry; 2] = [
    row(&mut builder, 1, vec![VisualDrawRange { start: 0, count: 3 }]),
    row(
      &mut builder,
      200,
      vec![
        VisualDrawRange { start: 0, count: 600 },
        VisualDrawRange { start: 210, count: 390 },
      ],
    ),
  ];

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
      buffer_length: builder.length(),
    },
    buffer: builder.into_buffer(),
  }
}

/// A cluster of a row's triangles from `first` to before `end`: the sphere about their box.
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

// Its first indices count in the whole model's, past the part before it.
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

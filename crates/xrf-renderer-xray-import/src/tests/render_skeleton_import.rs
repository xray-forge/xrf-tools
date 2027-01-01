use xrf_math::{Aabb, Sphere, Vector3d};
use xrf_renderer_contract::RenderModelSkeleton;
use xrf_visual::{
  VisualBone, VisualBounds, VisualDescription, VisualDrawRange, VisualGeometry, VisualSubmesh, VisualSubmeshContent,
  VisualTransform,
};

use crate::RenderSkeletonImport;

/// Creates the description of a visual of one submesh, whose first bone is the parent of the second.
fn create_description(is_skinned: bool, binds: [Option<VisualTransform>; 2]) -> VisualDescription {
  let bounds: VisualBounds = VisualBounds {
    bounding_box: Aabb {
      min: Vector3d::ZERO,
      max: Vector3d::ZERO,
    },
    bounding_sphere: Sphere {
      center: Vector3d::ZERO,
      radius: 0.0,
    },
  };

  VisualDescription {
    version: 4,
    model_type: 0,
    model_type_label: String::new(),
    shader_id: 0,
    source_file: None,
    declared_bounds: bounds.clone(),
    computed_bounds: None,
    submeshes: vec![VisualSubmesh {
      index: 0,
      model_type: 0,
      model_type_label: String::new(),
      texture_name: None,
      shader_name: None,
      content: VisualSubmeshContent::Packed {
        geometry: VisualGeometry {
          vertex_count: 0,
          index_count: 0,
          is_skinned,
          detail_levels: vec![VisualDrawRange { start: 0, count: 0 }],
          bounds,
        },
      },
    }],
    bones: binds
      .into_iter()
      .enumerate()
      .map(|(index, bind_transform)| VisualBone {
        name: index.to_string(),
        parent: String::new(),
        parent_index: (index > 0).then_some(0),
        bind_transform,
      })
      .collect(),
    motion_refs: Vec::new(),
    embedded_motions: Vec::new(),
  }
}

fn create_bind(x: f32) -> Option<VisualTransform> {
  Some(VisualTransform::of_motion(&Vector3d::new(x, 0.0, 0.0), &Vector3d::ZERO))
}

#[test]
fn test_reads_the_bind_of_each_bone_and_its_parent() {
  let binds: [Option<VisualTransform>; 2] = [create_bind(1.0), create_bind(2.0)];
  let floats: Vec<f32> = binds.iter().flatten().flat_map(VisualTransform::to_floats).collect();

  let skeleton: RenderModelSkeleton =
    RenderSkeletonImport::import(&create_description(true, binds)).expect("a posed visual");

  assert_eq!(skeleton.binds, floats);
  assert_eq!(skeleton.pairs, [(1, 0)]);
}

#[test]
fn test_gives_no_skeleton_to_a_visual_it_cannot_pose() {
  let rigid: VisualDescription = create_description(false, [create_bind(1.0), create_bind(2.0)]);
  let unbound: VisualDescription = create_description(true, [create_bind(1.0), None]);

  assert!(RenderSkeletonImport::import(&rigid).is_none());
  assert!(RenderSkeletonImport::import(&unbound).is_none());
}

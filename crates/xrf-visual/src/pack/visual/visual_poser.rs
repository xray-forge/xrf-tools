use std::sync::Arc;

use xrf_math::Vector3d;
use xrf_mesh::MeshSkin;

use crate::data::visual::geometry::visual_mesh::VisualMesh;
use crate::data::visual::geometry::visual_submesh_content::VisualSubmeshContent;
use crate::data::visual::skeleton::visual_rest_pose::VisualRestPose;
use crate::data::visual::skeleton::visual_transform::VisualTransform;
use crate::data::visual::visual_description::VisualDescription;
use crate::pack::visual::visual_package::VisualPackage;

/// Freezes a packed visual in a pose as static geometry, applying its skinning weights.
pub struct VisualPoser;

impl VisualPoser {
  /// Returns the visual frozen in `pose`.
  ///
  /// A submesh without skin stays as stored, and so does the whole visual when the pose does not match its bones or a
  /// bone has no bind.
  pub fn pose(package: &VisualPackage, pose: Option<&VisualRestPose>) -> VisualPackage {
    let skins: Option<Vec<VisualTransform>> = pose.and_then(|pose| Self::get_skins(&package.description, pose));
    let mut description: VisualDescription = package.description.clone();

    for submesh in &mut description.submeshes {
      if let VisualSubmeshContent::Packed { geometry } = &mut submesh.content {
        geometry.is_skinned = false;
      }
    }

    VisualPackage {
      description,
      meshes: package
        .meshes
        .iter()
        .map(|mesh| {
          mesh.as_ref().map(|mesh| match &mesh.skin {
            Some(skin) => Arc::new(Self::pose_mesh(mesh, skin, skins.as_deref())),
            None => Arc::clone(mesh),
          })
        })
        .collect(),
    }
  }

  /// Returns the skinning transform of each bone: the inverse of its bind, then its pose.
  ///
  /// Returns `None` when a bone has no bind or the pose has another number of bones.
  fn get_skins(description: &VisualDescription, pose: &VisualRestPose) -> Option<Vec<VisualTransform>> {
    if pose.transforms.len() != description.bones.len() {
      return None;
    }

    description
      .bones
      .iter()
      .zip(&pose.transforms)
      .map(|(bone, posed)| bone.bind_transform.as_ref().map(|bind| bind.inverse().then(posed)))
      .collect()
  }

  /// Returns a mesh without its skin, moved by the `skins` of the bones, or as stored without them.
  fn pose_mesh(mesh: &VisualMesh, skin: &MeshSkin, skins: Option<&[VisualTransform]>) -> VisualMesh {
    let mut posed: VisualMesh = VisualMesh {
      positions: mesh.positions.clone(),
      normals: mesh.normals.clone(),
      tangents: mesh.tangents.clone(),
      binormals: mesh.binormals.clone(),
      uvs: mesh.uvs.clone(),
      skin: None,
      indices: mesh.indices.clone(),
    };
    let Some(skins) = skins else {
      return posed;
    };

    for (vertex, (bones, weights)) in skin.bones.iter().zip(&skin.weights).enumerate() {
      let linked = bones
        .iter()
        .zip(weights)
        .filter(|(_, weight)| **weight != 0.0)
        .filter_map(|(bone, weight)| Some((skins.get(usize::from(*bone))?, *weight)));

      Self::move_point(&mut posed.positions[vertex], linked.clone());

      for directions in [&mut posed.normals, &mut posed.tangents, &mut posed.binormals] {
        Self::turn_direction(&mut directions[vertex], linked.clone());
      }
    }

    posed
  }

  /// Moves a point in place by its weighted bones; a point without any weight stays where it is stored.
  fn move_point<'a>(point: &mut [f32; 3], linked: impl Iterator<Item = (&'a VisualTransform, f32)>) {
    let stored: Vector3d = Vector3d::from(*point);
    let mut linked = linked.peekable();

    if linked.peek().is_none() {
      return;
    }

    let mut moved: Vector3d = Vector3d::ZERO;

    for (skin, weight) in linked {
      moved += &(&(&skin.rotate(&stored) + &skin.c) * weight);
    }

    *point = moved.to_array();
  }

  /// Rotates a direction in place by its weighted bones and normalises it; one that sums to zero stays unchanged.
  fn turn_direction<'a>(direction: &mut [f32; 3], linked: impl Iterator<Item = (&'a VisualTransform, f32)>) {
    let stored: Vector3d = Vector3d::from(*direction);
    let mut turned: Vector3d = Vector3d::ZERO;

    for (skin, weight) in linked {
      turned += &(&skin.rotate(&stored) * weight);
    }

    let length: f32 = turned.length();

    if length > 0.0 {
      *direction = (&turned / length).to_array();
    }
  }
}

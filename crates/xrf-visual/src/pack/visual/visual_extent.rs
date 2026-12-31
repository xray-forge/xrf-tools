use xrf_math::{Aabb, Sphere, Vector3d};

use crate::data::visual::geometry::visual_draw_range::VisualDrawRange;
use crate::data::visual::geometry::visual_mesh::VisualMesh;
use crate::data::visual::skeleton::visual_rest_pose::VisualRestPose;
use crate::pack::visual::visual_package::VisualPackage;
use crate::pack::visual::visual_part::VisualPart;
use crate::pack::visual::visual_poser::VisualPoser;

/// Measures the extent of a packed visual as drawn, not as its file declares.
pub struct VisualExtent;

impl VisualExtent {
  /// Skin weight on hidden bones above which a vertex is hidden.
  const HIDDEN_SHARE: f32 = 0.5;

  /// Returns the sphere around the visual's finest detail level in `pose`, or as stored without a pose; `None` when
  /// nothing is drawn.
  ///
  /// Geometry on `hidden_bones` is left out. The list must include the descendants of each hidden bone.
  pub fn measure(package: &VisualPackage, pose: Option<&VisualRestPose>, hidden_bones: &[u32]) -> Option<Sphere> {
    let posed: Option<VisualPackage> = pose.map(|pose| VisualPoser::pose(package, Some(pose)));
    let stood: &VisualPackage = posed.as_ref().unwrap_or(package);
    let points: Vec<Vector3d> = package
      .list_drawn()
      .zip(stood.list_drawn())
      .flat_map(|(stored, posed)| Self::list_drawn_points(&stored, &posed.mesh.positions, hidden_bones))
      .collect();
    let center: Vector3d = Aabb::from_points(&points)?.get_center();

    Some(Sphere {
      center,
      radius: points
        .iter()
        .map(|point| (point - &center).length())
        .fold(0.0, f32::max),
    })
  }

  /// Returns the corners of the triangles a part draws, at its vertices' posed `positions`, without triangles that have
  /// a hidden corner.
  fn list_drawn_points(part: &VisualPart<'_>, positions: &[[f32; 3]], hidden_bones: &[u32]) -> Vec<Vector3d> {
    let VisualDrawRange { start, count } = part.geometry.get_default_level();
    let hidden: Vec<bool> = Self::list_hidden_vertices(part.mesh, hidden_bones);

    part.mesh.indices[start as usize..(start + count) as usize]
      .as_chunks::<3>()
      .0
      .iter()
      .filter(|corners| {
        !corners
          .iter()
          .any(|vertex| hidden.get(*vertex as usize).copied().unwrap_or(false))
      })
      .flatten()
      .map(|vertex| Vector3d::from(positions[*vertex as usize]))
      .collect()
  }

  /// Returns whether each vertex of a mesh is hidden, or an empty list when none can be.
  fn list_hidden_vertices(mesh: &VisualMesh, hidden_bones: &[u32]) -> Vec<bool> {
    let Some(skin) = mesh.skin.as_ref().filter(|_| !hidden_bones.is_empty()) else {
      return Vec::new();
    };

    skin
      .bones
      .iter()
      .zip(&skin.weights)
      .map(|(bones, weights)| {
        bones
          .iter()
          .zip(weights)
          .filter(|(bone, _)| hidden_bones.contains(&u32::from(**bone)))
          .map(|(_, weight)| weight)
          .sum::<f32>()
          > Self::HIDDEN_SHARE
      })
      .collect()
  }
}

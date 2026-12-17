use xrf_math::{Aabb, Sphere, Vector3d};

use crate::data::visual::geometry::visual_draw_range::VisualDrawRange;
use crate::data::visual::geometry::visual_geometry::VisualGeometry;
use crate::data::visual::geometry::visual_skin::VisualSkin;
use crate::data::visual::skeleton::visual_rest_pose::VisualRestPose;
use crate::pack::visual::visual_package::VisualPackage;
use crate::pack::visual::visual_poser::VisualPoser;

/// How far a packed visual reaches as it is drawn, rather than as its file declares.
pub struct VisualExtent;

impl VisualExtent {
  /// The share of a vertex's skin a hidden bone must hold for the vertex to go with it.
  const HIDDEN_SHARE: f32 = 0.5;

  /// The sphere around what the visual draws at its finest level standing in `pose`, or as stored without one; what
  /// hangs from a bone of `hidden_bones`, each bone's descendants listed among them, is left out. None where nothing is
  /// drawn.
  pub fn measure(package: &VisualPackage, pose: Option<&VisualRestPose>, hidden_bones: &[u32]) -> Option<Sphere> {
    let posed: Option<VisualPackage> = pose.map(|pose| VisualPoser::pose(package, Some(pose)));
    let stood: &VisualPackage = posed.as_ref().unwrap_or(package);
    let points: Vec<Vector3d> = package
      .description
      .submeshes
      .iter()
      .zip(&stood.description.submeshes)
      .filter_map(|(stored, stood)| Some((stored.geometry()?, stood.geometry()?)))
      .flat_map(|(stored, posed)| Self::list_drawn_points(package, stored, stood, posed, hidden_bones))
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

  /// The corners of the triangles a submesh draws, where `stood` holds them as `posed`; a triangle any corner of which
  /// is hidden is none, since it collapses with it.
  fn list_drawn_points(
    package: &VisualPackage,
    stored: &VisualGeometry,
    stood: &VisualPackage,
    posed: &VisualGeometry,
    hidden_bones: &[u32],
  ) -> Vec<Vector3d> {
    let hidden: Vec<bool> = Self::list_hidden_vertices(package, stored, hidden_bones);
    let positions: Vec<f32> = stood.read_f32_section(posed.positions);
    let positions: &[[f32; 3]] = positions.as_chunks().0;
    let VisualDrawRange { start, count, .. } = stored.get_default_level();

    package
      .read_u16_section(stored.indices)
      .iter()
      .skip(start as usize)
      .take(count as usize)
      .copied()
      .collect::<Vec<u16>>()
      .as_chunks::<3>()
      .0
      .iter()
      .filter(|corners| {
        !corners
          .iter()
          .any(|vertex| hidden.get(*vertex as usize).copied().unwrap_or(false))
      })
      .flatten()
      .filter_map(|vertex| positions.get(*vertex as usize))
      .map(|[x, y, z]| Vector3d::new(*x, *y, *z))
      .collect()
  }

  /// Whether each vertex of a submesh hangs from a hidden bone; empty where none can.
  fn list_hidden_vertices(package: &VisualPackage, geometry: &VisualGeometry, hidden_bones: &[u32]) -> Vec<bool> {
    let Some(skin) = geometry.skin.as_ref().filter(|_| !hidden_bones.is_empty()) else {
      return Vec::new();
    };

    package
      .read_u16_section(skin.indices)
      .as_chunks::<{ VisualSkin::LINKS }>()
      .0
      .iter()
      .zip(
        package
          .read_f32_section(skin.weights)
          .as_chunks::<{ VisualSkin::LINKS }>()
          .0,
      )
      .map(|(links, weights)| {
        links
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

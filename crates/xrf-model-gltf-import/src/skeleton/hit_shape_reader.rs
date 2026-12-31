use xrf_gltf::GltfFile;
use xrf_gltf::json::mesh::Semantic;
use xrf_math::glam::{DAffine3, DVec3};
use xrf_math::{Affine3d, Cylinder, Obb, Sphere, Vector3d};
use xrf_model_definition::HitShapeKind;
use xrf_skeleton::HitShape;

use crate::game_space::GameSpace;
use crate::mesh::part_arrays::PartArrays;
use crate::placed_node::PlacedNode;

/// Reads hit shapes from the meshes that show them. An error is phrased with the shape's node as the subject.
pub(crate) struct HitShapeReader;

impl HitShapeReader {
  /// Reads the shape that a node shows, in the space of the bone whose place at rest is `bone`.
  ///
  /// Its kind is what the name says, and its size that of the mesh with the scale of the node.
  pub(crate) fn read(file: &GltfFile, placed: &PlacedNode<'_>, bone: &DAffine3) -> Result<HitShape, String> {
    let kind: HitShapeKind = HitShapeKind::find_by_name(placed.get_name()).ok_or_else(|| {
      String::from("is no known hit shape: a name starts with hit_box_, hit_sphere_ or hit_cylinder_")
    })?;
    let (low, high): (DVec3, DVec3) = Self::read_bounds(file, placed)?;
    let place: DAffine3 = bone.inverse() * placed.place;
    let center: Vector3d = GameSpace::mirror_vector(place.transform_point3(low.midpoint(high))).into();
    let axes: [DVec3; 3] = [place.matrix3.x_axis, place.matrix3.y_axis, place.matrix3.z_axis];
    let half: DVec3 = (high - low) / 2.0 * DVec3::from_array(axes.map(DVec3::length));
    let turn: Affine3d = GameSpace::mirror_transform(&DAffine3::from_cols(
      axes[0].normalize_or_zero(),
      axes[1].normalize_or_zero(),
      axes[2].normalize_or_zero(),
      DVec3::ZERO,
    ));

    if !half.is_finite() || half.max_element() as f32 <= 0.0 || !place.matrix3.determinant().is_normal() {
      return Err(String::from("has no size"));
    }

    Ok(match kind {
      HitShapeKind::Box => HitShape::Box(Obb {
        rotation: [turn.x_axis, turn.y_axis, turn.z_axis],
        center,
        half_extents: half.as_vec3().to_array().into(),
      }),
      HitShapeKind::Sphere => HitShape::Sphere(Sphere {
        center,
        radius: half.max_element() as f32,
      }),
      HitShapeKind::Cylinder => HitShape::Cylinder(Cylinder {
        center,
        direction: turn.y_axis,
        height: (half.y * 2.0) as f32,
        radius: half.x.max(half.z) as f32,
      }),
    })
  }

  /// Returns the least and the greatest corner of a node's mesh, in the node's own space.
  fn read_bounds(file: &GltfFile, placed: &PlacedNode<'_>) -> Result<(DVec3, DVec3), String> {
    let mut low: DVec3 = DVec3::INFINITY;
    let mut high: DVec3 = DVec3::NEG_INFINITY;

    for part in placed.node.mesh().iter().flat_map(|it| it.primitives()) {
      for point in (PartArrays { file, part }).read_vectors::<3>(&Semantic::Positions, "positions")? {
        let point: DVec3 = DVec3::from_array(point.map(f64::from));

        low = low.min(point);
        high = high.max(point);
      }
    }

    Ok((low, high))
  }
}

use xrf_gltf::GltfFile;
use xrf_gltf::json::mesh::Semantic;
use xrf_math::glam::{DAffine3, DMat3, DVec3, Vec3};
use xrf_math::{Affine3d, Cylinder, Obb, Sphere};
use xrf_model_definition::HitShapeKind;
use xrf_skeleton::HitShape;

use crate::game_space::GameSpace;
use crate::mesh::part_arrays::PartArrays;
use crate::placed_node::PlacedNode;
use crate::skeleton::hit_shape_form::HitShapeForm;
use crate::skeleton::model_bones::ModelBones;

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
    let points: Vec<DVec3> = Self::read_points(file, placed)?;
    let low: DVec3 = points.iter().copied().fold(DVec3::INFINITY, DVec3::min);
    let high: DVec3 = points.iter().copied().fold(DVec3::NEG_INFINITY, DVec3::max);
    let middle: DVec3 = low.midpoint(high);
    let place: DAffine3 = bone.inverse() * placed.place;

    if !place.matrix3.determinant().is_normal() {
      return Err(String::from("has no size"));
    }

    let axes: [DVec3; 3] = [place.matrix3.x_axis, place.matrix3.y_axis, place.matrix3.z_axis];
    let turn: DMat3 = DMat3::from_cols(
      axes[0].normalize_or_zero(),
      axes[1].normalize_or_zero(),
      axes[2].normalize_or_zero(),
    );

    if !ModelBones::is_square(&turn) {
      return Err(String::from("is sheared, as by a scale of its bone that is not even"));
    }

    let size: DVec3 = DVec3::from_array(axes.map(DVec3::length));
    let points: Vec<DVec3> = points.into_iter().map(|it| (it - middle) * size).collect();
    let form: HitShapeForm = HitShapeForm::measure(kind, &points);
    let center: Vec3 = GameSpace::mirror_vector(place.transform_point3(middle)).into();

    // Checked as the game holds them, in fewer digits.
    if !center.is_finite() || !(form.half * 2.0).as_vec3().is_finite() {
      return Err(String::from("is placed too far away or is too large"));
    }

    if !form.has_size() {
      return Err(String::from("has no size"));
    }

    form.check(&points)?;

    let turn: Affine3d = GameSpace::mirror_transform(&DAffine3::from_mat3(turn));

    Ok(match kind {
      HitShapeKind::Box => HitShape::Box(Obb {
        rotation: [turn.x_axis, turn.y_axis, turn.z_axis],
        center: center.into(),
        half_extents: form.half.as_vec3().into(),
      }),
      HitShapeKind::Sphere => HitShape::Sphere(Sphere {
        center: center.into(),
        radius: form.radius as f32,
      }),
      HitShapeKind::Cylinder => HitShape::Cylinder(Cylinder {
        center: center.into(),
        direction: turn.y_axis,
        height: (form.half.y * 2.0) as f32,
        radius: form.radius as f32,
      }),
    })
  }

  /// Reads the points of a node's mesh, in the node's own space.
  fn read_points(file: &GltfFile, placed: &PlacedNode<'_>) -> Result<Vec<DVec3>, String> {
    let mut points: Vec<DVec3> = Vec::new();

    for part in placed.node.mesh().iter().flat_map(|it| it.primitives()) {
      points.extend(
        (PartArrays { file, part })
          .read_vectors::<3>(&Semantic::Positions, "positions")?
          .into_iter()
          .map(|it| DVec3::from_array(it.map(f64::from))),
      );
    }

    if points.is_empty() {
      return Err(String::from("has no mesh"));
    }

    Ok(points)
  }
}

use xray_skeleton::{SkeletonBoneShape, SkeletonBoneShapeKind};
use xrf_math::glam::{DQuat, DVec3, Mat3, Quat, Vec3};
use xrf_math::{Cylinder, Obb, Sphere};

use crate::hit_shape::shape_mesh::ShapeMesh;
use crate::model_space::ModelSpace;

/// Hit shape of a bone, placed in the bone's own space.
#[derive(Debug)]
pub(crate) struct HitShape {
  /// Start of the name that tells the kind.
  pub(crate) prefix: &'static str,
  pub(crate) rotation: Quat,
  pub(crate) translation: Vec3,
  pub(crate) mesh: ShapeMesh,
}

impl HitShape {
  const BOX_PREFIX: &'static str = "hit_box_";
  const SPHERE_PREFIX: &'static str = "hit_sphere_";
  const CYLINDER_PREFIX: &'static str = "hit_cylinder_";

  /// Largest difference of the product of two axes of a box from that of unit axes at right angles. It lets an axis be
  /// a thousandth too long, as physics does.
  const AXIS_TOLERANCE: f32 = 2.1e-3;

  /// Reads the shape X-Ray gives a bone. It is `None` for a kind the engine does not know, and for a shape without a
  /// size or with numbers that describe none.
  pub(crate) fn read(shape: &SkeletonBoneShape) -> Option<Self> {
    let shape: Self = match shape.kind {
      SkeletonBoneShapeKind::Box => Self::read_box(&shape.obb),
      SkeletonBoneShapeKind::Sphere => Self::read_sphere(&shape.sphere),
      SkeletonBoneShapeKind::Cylinder => Self::read_cylinder(&shape.cylinder),
      SkeletonBoneShapeKind::None | SkeletonBoneShapeKind::Unknown(_) => None,
    }?;

    (shape.rotation.is_finite() && shape.translation.is_finite()).then_some(shape)
  }

  fn read_box(obb: &Obb) -> Option<Self> {
    let [i, j, k]: [Vec3; 3] = obb.rotation.map(ModelSpace::mirror_vector);
    let axes: Mat3 = Mat3::from_cols(i, j, k);
    let half: [f32; 3] = Vec3::from(obb.half_extents).to_array();

    // A flat box is a shape too: X-Ray thickens it as it builds the body.
    if !half.iter().all(|it| it.is_finite() && *it >= 0.0)
      || !(axes.transpose() * axes).abs_diff_eq(Mat3::IDENTITY, Self::AXIS_TOLERANCE)
    {
      return None;
    }

    // A box is the same with an axis turned round, which makes a rotation of mirrored axes.
    let axes: Mat3 = Mat3::from_cols(i * axes.determinant().signum(), j, k);

    Some(Self {
      prefix: Self::BOX_PREFIX,
      rotation: Quat::from_mat3(&axes).normalize(),
      translation: ModelSpace::mirror_vector(obb.center),
      mesh: ShapeMesh::create_box(half),
    })
  }

  fn read_sphere(sphere: &Sphere) -> Option<Self> {
    Self::is_size(sphere.radius).then(|| Self {
      prefix: Self::SPHERE_PREFIX,
      rotation: Quat::IDENTITY,
      translation: ModelSpace::mirror_vector(sphere.center),
      mesh: ShapeMesh::create_sphere(sphere.radius),
    })
  }

  fn read_cylinder(cylinder: &Cylinder) -> Option<Self> {
    // In double precision, since the arc of a single one drops a tilt of under a thousandth.
    let axis: DVec3 = ModelSpace::mirror_vector(cylinder.direction)
      .as_dvec3()
      .try_normalize()?;

    (Self::is_size(cylinder.radius) && Self::is_size(cylinder.height)).then(|| Self {
      prefix: Self::CYLINDER_PREFIX,
      rotation: DQuat::from_rotation_arc(DVec3::Y, axis).as_quat(),
      translation: ModelSpace::mirror_vector(cylinder.center),
      mesh: ShapeMesh::create_cylinder(cylinder.radius, cylinder.height),
    })
  }

  fn is_size(value: f32) -> bool {
    value.is_finite() && value > 0.0
  }
}

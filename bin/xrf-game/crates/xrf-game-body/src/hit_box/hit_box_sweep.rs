use xrf_math::glam::{Mat4, Vec3};
use xrf_math::{Cylinder, Obb, Sphere};
use xrf_skeleton::HitShape;

use crate::hit_box::body_ray::BodyRay;
use crate::hit_box::hit_box::HitBox;

impl HitBox {
  /// Returns the distance that a sphere of `radius` metres moves along `ray` before it touches this shape on `bone`,
  /// and the unit normal of the face it touches; `None` when it touches none within the ray's range.
  ///
  /// A shape that holds the sphere's centre is not met, nor is one it touches but moves away from. The shape is grown
  /// by the radius with its edges kept sharp, so an edge is met up to 0.75 of the radius early.
  pub fn sweep_sphere(&self, bone: &Mat4, ray: BodyRay, radius: f32) -> Option<(f32, Vec3)> {
    let is_against = |(_, normal): &(f32, Vec3)| normal.dot(ray.direction) < 0.0;
    let (depth, normal): (f32, Vec3) = Self::find_face(&self.shape, bone, ray.start);

    if depth > 0.0 {
      return None;
    }

    if depth > -radius {
      return Some((0.0, normal)).filter(is_against);
    }

    let grown: HitShape = Self::grow(&self.shape, radius);
    let distance: f32 = Self::cast_shape(&grown, bone, ray)?;
    let (_, normal): (f32, Vec3) = Self::find_face(&grown, bone, ray.start + ray.direction * distance);

    Some((distance, normal)).filter(is_against)
  }

  /// Returns `shape` with every face `radius` further out.
  fn grow(shape: &HitShape, radius: f32) -> HitShape {
    match shape {
      HitShape::Box(obb) => HitShape::Box(Obb {
        half_extents: (Vec3::from(obb.half_extents) + Vec3::splat(radius)).into(),
        ..*obb
      }),
      HitShape::Sphere(sphere) => HitShape::Sphere(Sphere {
        radius: sphere.radius + radius,
        ..*sphere
      }),
      HitShape::Cylinder(cylinder) => HitShape::Cylinder(Cylinder {
        height: cylinder.height + 2.0 * radius,
        radius: cylinder.radius + radius,
        ..*cylinder
      }),
    }
  }

  /// Returns the face of `shape` on `bone` that `point` is the least deep under: that depth, negative outside, and the
  /// face's unit normal.
  fn find_face(shape: &HitShape, bone: &Mat4, point: Vec3) -> (f32, Vec3) {
    match shape {
      HitShape::Box(obb) => {
        let world: Mat4 = Self::place_box(obb, bone);
        let local: Vec3 = world.inverse().transform_point3(point);
        let depths: Vec3 = Vec3::from(obb.half_extents) - local.abs();
        let axis: usize = depths.min_position();
        let normal: Vec3 = Vec3::AXES[axis] * local[axis].signum();

        (depths[axis], world.transform_vector3(normal).normalize_or(Vec3::Y))
      }
      HitShape::Sphere(sphere) => {
        let offset: Vec3 = point - bone.transform_point3(Vec3::from(sphere.center));

        (sphere.radius - offset.length(), offset.normalize_or(Vec3::Y))
      }
      HitShape::Cylinder(cylinder) => {
        let axis: Vec3 = bone
          .transform_vector3(Vec3::from(cylinder.direction))
          .normalize_or(Vec3::Y);
        let offset: Vec3 = point - bone.transform_point3(Vec3::from(cylinder.center));
        let along: f32 = offset.dot(axis);
        let across: Vec3 = offset - axis * along;
        let cap: f32 = 0.5 * cylinder.height - along.abs();
        let wall: f32 = cylinder.radius - across.length();

        if wall < cap {
          (wall, across.normalize_or(axis.any_orthonormal_vector()))
        } else {
          (cap, axis * along.signum())
        }
      }
    }
  }
}

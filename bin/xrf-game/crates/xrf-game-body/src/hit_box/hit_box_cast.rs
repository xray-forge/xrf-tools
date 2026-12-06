use xrf_math::glam::{Mat4, Vec3};
use xrf_skeleton::SkeletonBoneShapeKind;

use crate::hit_box::hit_box::HitBox;

impl HitBox {
  /// `fEpsilon` of `Fcylinder::intersect`, within which a ray runs along the axis or across it.
  const AXIS_EPSILON: f32 = 1e-12;

  /// `CCF_Skeleton::_RayQuery`'s test of one element, unculled as a bullet's query asks: how far along the ray from
  /// `start` heading unit `direction` it meets this shape stood on `bone` (its engine-space world transform), when
  /// nearer than `range`. A ray starting inside a box meets it at once, inside a sphere or cylinder where it leaves. A
  /// box whose transform cannot be inverted is met by nothing, as `BuildState` disables its bone.
  pub fn cast_ray(&self, bone: &Mat4, (start, direction, range): (Vec3, Vec3, f32)) -> Option<f32> {
    match self.shape.kind {
      SkeletonBoneShapeKind::Box => self.cast_box(bone, (start, direction, range)),
      SkeletonBoneShapeKind::Sphere => {
        let sphere = &self.shape.sphere;

        Self::cast_sphere(
          (bone.transform_point3(Vec3::from(sphere.center)), sphere.radius),
          (start, direction, range),
        )
      }
      SkeletonBoneShapeKind::Cylinder => self.cast_cylinder(bone, (start, direction, range)),
      // `_RayQuery`'s switch tests no other type.
      SkeletonBoneShapeKind::None | SkeletonBoneShapeKind::Unknown(_) => None,
    }
  }

  /// `SElement::center`: where the shape's centre stands on `bone`.
  pub fn get_center(&self, bone: &Mat4) -> Vec3 {
    let center: Vec3 = match self.shape.kind {
      SkeletonBoneShapeKind::Box => Vec3::from(self.shape.obb.center),
      SkeletonBoneShapeKind::Sphere => Vec3::from(self.shape.sphere.center),
      SkeletonBoneShapeKind::Cylinder => Vec3::from(self.shape.cylinder.center),
      SkeletonBoneShapeKind::None | SkeletonBoneShapeKind::Unknown(_) => Vec3::ZERO,
    };

    bone.transform_point3(center)
  }

  /// How far the shape reaches from its bone's origin.
  pub fn get_reach(&self) -> f32 {
    match self.shape.kind {
      SkeletonBoneShapeKind::Box => {
        Vec3::from(self.shape.obb.center).length() + Vec3::from(self.shape.obb.half_extents).length()
      }
      SkeletonBoneShapeKind::Sphere => Vec3::from(self.shape.sphere.center).length() + self.shape.sphere.radius,
      SkeletonBoneShapeKind::Cylinder => {
        let cylinder = &self.shape.cylinder;

        Vec3::from(cylinder.center).length() + f32::hypot(cylinder.height * 0.5, cylinder.radius)
      }
      SkeletonBoneShapeKind::None | SkeletonBoneShapeKind::Unknown(_) => 0.0,
    }
  }

  /// `RAYvsOBB`: the ray taken into the box's own space by the inverse of its world transform (`Fobb::xform_get` on the
  /// bone), picked against its half sizes by `Fbox::Pick2`.
  fn cast_box(&self, bone: &Mat4, (start, direction, range): (Vec3, Vec3, f32)) -> Option<f32> {
    let obb = &self.shape.obb;
    let [i, j, k] = obb.rotation.map(Vec3::from);
    let world: Mat4 = *bone
      * Mat4::from_cols(
        i.extend(0.0),
        j.extend(0.0),
        k.extend(0.0),
        Vec3::from(obb.center).extend(1.0),
      );

    if world.determinant() == 0.0 {
      return None;
    }

    let inverse: Mat4 = world.inverse();
    let local_start: Vec3 = inverse.transform_point3(start);
    let local_direction: Vec3 = inverse.transform_vector3(direction);
    let point: Vec3 = Self::pick_box(Vec3::from(obb.half_extents), (local_start, local_direction))?;
    let distance: f32 = point.distance_squared(local_start);

    (distance < range * range).then(|| distance.sqrt())
  }

  /// `Fbox::Pick2` on the box from `-half` to `half`: where the ray from `origin` along `direction` enters it, or
  /// `origin` itself inside it.
  fn pick_box(half: Vec3, (origin, direction): (Vec3, Vec3)) -> Option<Vec3> {
    let mut is_inside: bool = true;
    let mut point: Vec3 = Vec3::ZERO;
    let mut times: Vec3 = Vec3::splat(-1.0);

    for axis in 0..3 {
      let face: f32 = if origin[axis] < -half[axis] {
        -half[axis]
      } else if origin[axis] > half[axis] {
        half[axis]
      } else {
        continue;
      };

      point[axis] = face;
      is_inside = false;

      // X-Ray tests the direction's bits, so a negative zero divides too.
      if direction[axis].to_bits() != 0 {
        times[axis] = (face - origin[axis]) / direction[axis];
      }
    }

    if is_inside {
      return Some(origin);
    }

    let mut plane: usize = 0;

    if times[1] > times[0] {
      plane = 1;
    }

    if times[2] > times[plane] {
      plane = 2;
    }

    if times[plane].is_sign_negative() {
      return None;
    }

    for axis in (0..3).filter(|axis| *axis != plane) {
      point[axis] = origin[axis] + times[plane] * direction[axis];

      if point[axis] < -half[axis] || point[axis] > half[axis] {
        return None;
      }
    }

    Some(point)
  }

  /// `RAYvsSPHERE` by `Fsphere::intersect`: the nearer root ahead of the ray's start, or the farther from inside.
  fn cast_sphere((center, radius): (Vec3, f32), (start, direction, range): (Vec3, Vec3, f32)) -> Option<f32> {
    let offset: Vec3 = start - center;
    let a: f32 = range * range;
    let b: f32 = offset.dot(direction) * range;
    let c: f32 = offset.length_squared() - radius * radius;
    let discriminant: f32 = b * b - a * c;
    let distance: f32 = if discriminant > 0.0 {
      let root: f32 = discriminant.sqrt();
      let inverse: f32 = 1.0 / a;
      let near: f32 = range * (-b - root) * inverse;
      let far: f32 = range * (-b + root) * inverse;

      if near >= 0.0 {
        near
      } else if far >= 0.0 {
        far
      } else {
        return None;
      }
    } else if discriminant == 0.0 {
      let touch: f32 = range * (-b / a);

      if touch < 0.0 {
        return None;
      }

      touch
    } else {
      return None;
    };

    (distance < range).then_some(distance)
  }

  /// `RAYvsCYLINDER` by `Fcylinder::intersect`: the nearest of the ray's meetings with the caps and the wall ahead of
  /// its start.
  fn cast_cylinder(&self, bone: &Mat4, (start, direction, range): (Vec3, Vec3, f32)) -> Option<f32> {
    let cylinder = &self.shape.cylinder;
    let center: Vec3 = bone.transform_point3(Vec3::from(cylinder.center));
    let axis: Vec3 = bone.transform_vector3(Vec3::from(cylinder.direction));

    Self::meet_cylinder((center, axis), (cylinder.height, cylinder.radius), (start, direction))
      .into_iter()
      .filter(|time| *time >= 0.0 && *time < range)
      .min_by(f32::total_cmp)
  }

  /// `Fcylinder::intersect`'s meetings of the line from `start` along `direction` with the cylinder about `axis` through
  /// `center`, `height` long and `radius` wide, in distances along the line, caps first, at most two.
  fn meet_cylinder(
    (center, axis): (Vec3, Vec3),
    (height, radius): (f32, f32),
    (start, direction): (Vec3, Vec3),
  ) -> Vec<f32> {
    // Bone shapes carry unit axes; normalised again so a turned bone's rounding cannot skew the basis.
    let axis: Vec3 = axis.normalize_or(Vec3::Y);
    let (u, v): (Vec3, Vec3) = axis.any_orthonormal_pair();
    let turned: Vec3 = Vec3::new(u.dot(direction), v.dot(direction), axis.dot(direction));
    let length: f32 = turned.length();
    let turned: Vec3 = turned / length;
    let inverse_length: f32 = 1.0 / length;
    let offset: Vec3 = start - center;
    let point: Vec3 = Vec3::new(u.dot(offset), v.dot(offset), axis.dot(offset));
    let half_height: f32 = 0.5 * height;
    let radius_squared: f32 = radius * radius;
    let mut times: Vec<f32> = Vec::with_capacity(2);

    if turned.z.abs() >= 1.0 - Self::AXIS_EPSILON {
      // Along the axis: through both caps or past the wall.
      if point.x * point.x + point.y * point.y <= radius_squared {
        let scale: f32 = inverse_length / turned.z;

        times.push((half_height - point.z) * scale);
        times.push((-half_height - point.z) * scale);
      }

      return times;
    }

    let a: f32 = turned.x * turned.x + turned.y * turned.y;
    let b: f32 = point.x * turned.x + point.y * turned.y;
    let c: f32 = point.x * point.x + point.y * point.y - radius_squared;
    let discriminant: f32 = b * b - a * c;

    if turned.z.abs() <= Self::AXIS_EPSILON {
      // Across the axis: the wall alone, between the caps' planes.
      if point.z.abs() > half_height || discriminant < 0.0 {
        return times;
      }

      if discriminant > 0.0 {
        let root: f32 = discriminant.sqrt();
        let scale: f32 = inverse_length / a;

        times.push((-b - root) * scale);
        times.push((-b + root) * scale);
      } else {
        times.push(-b * inverse_length / a);
      }

      return times;
    }

    let inverse_z: f32 = 1.0 / turned.z;
    let top: f32 = (half_height - point.z) * inverse_z;
    let bottom: f32 = (-half_height - point.z) * inverse_z;

    for cap in [top, bottom] {
      let x: f32 = point.x + cap * turned.x;
      let y: f32 = point.y + cap * turned.y;

      if x * x + y * y <= radius_squared {
        times.push(cap * inverse_length);
      }
    }

    if times.len() == 2 || discriminant < 0.0 {
      return times;
    }

    let (low, high): (f32, f32) = if top <= bottom { (top, bottom) } else { (bottom, top) };
    let walls: [Option<f32>; 2] = if discriminant > 0.0 {
      let root: f32 = discriminant.sqrt();
      let inverse: f32 = 1.0 / a;

      [Some((-b - root) * inverse), Some((-b + root) * inverse)]
    } else {
      [Some(-b / a), None]
    };

    for wall in walls.into_iter().flatten() {
      if low <= wall && wall <= high && times.len() < 2 {
        times.push(wall * inverse_length);
      }
    }

    times
  }
}

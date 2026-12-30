use xrf_math::{Affine3d, Quaternion, Vector3d};

use crate::data::visual::skeleton::visual_transform::VisualTransform;

/// Bone transform: a rotation basis in row-vector order and a translation.
#[derive(Clone, Debug)]
pub(crate) struct BindTransform {
  pub(crate) i: Vector3d,
  pub(crate) j: Vector3d,
  pub(crate) k: Vector3d,
  pub(crate) c: Vector3d,
}

impl BindTransform {
  /// Returns the identity, which root bones compose against.
  pub(crate) fn identity() -> Self {
    Self {
      i: Vector3d { x: 1.0, y: 0.0, z: 0.0 },
      j: Vector3d { x: 0.0, y: 1.0, z: 0.0 },
      k: Vector3d { x: 0.0, y: 0.0, z: 1.0 },
      c: Vector3d { x: 0.0, y: 0.0, z: 0.0 },
    }
  }

  /// Creates a bone's bind transform as the engine composes it, `setXYZi`.
  pub(crate) fn from_bind(rotation: &Vector3d, position: &Vector3d) -> Self {
    // Argument order of `setXYZi` in `_matrix.h`.
    Self::from_hpb(-rotation.y, -rotation.x, -rotation.z, position)
  }

  /// Creates an object's placement as `CGameObject::net_Spawn` sets it: `setXYZ(o_Angle)` at `o_Position`.
  pub(crate) fn from_angle(angle: &Vector3d, position: &Vector3d) -> Self {
    Self::from_hpb(angle.y, angle.x, angle.z, position)
  }

  /// Creates a transform by `Fmatrix::setHPB`, which every Euler setter of the engine calls, at `position`.
  fn from_hpb(h: f32, p: f32, b: f32, position: &Vector3d) -> Self {
    let (sh, ch) = (h.sin(), h.cos());
    let (sp, cp) = (p.sin(), p.cos());
    let (sb, cb) = (b.sin(), b.cos());

    let (cc, cs, sc, ss) = (ch * cb, ch * sb, sh * cb, sh * sb);

    Self {
      i: Vector3d {
        x: cc - sp * ss,
        y: -cp * sb,
        z: sp * cs + sc,
      },
      j: Vector3d {
        x: sp * sc + cs,
        y: cp * cb,
        z: ss - sp * cc,
      },
      k: Vector3d {
        x: -cp * sh,
        y: sp,
        z: cp * ch,
      },
      c: *position,
    }
  }

  /// Creates a bone's animated transform from a motion key.
  pub(crate) fn from_key(rotation: &Quaternion, translation: &Vector3d) -> Self {
    let (x, y, z, w) = (rotation.x, rotation.y, rotation.z, rotation.w);

    let (xx, yy, zz) = (x * x, y * y, z * z);
    let (xy, xz, yz) = (x * y, x * z, y * z);
    let (wx, wy, wz) = (w * x, w * y, w * z);

    Self {
      i: Vector3d {
        x: 1.0 - 2.0 * (yy + zz),
        y: 2.0 * (xy - wz),
        z: 2.0 * (xz + wy),
      },
      j: Vector3d {
        x: 2.0 * (xy + wz),
        y: 1.0 - 2.0 * (xx + zz),
        z: 2.0 * (yz - wx),
      },
      k: Vector3d {
        x: 2.0 * (xz - wy),
        y: 2.0 * (yz + wx),
        z: 1.0 - 2.0 * (xx + yy),
      },
      c: *translation,
    }
  }

  /// Returns the transform with a scale along its own axes applied first.
  pub(crate) fn scaled(&self, scale: &Vector3d) -> Self {
    Self {
      i: &self.i * scale.x,
      j: &self.j * scale.y,
      k: &self.k * scale.z,
      c: self.c,
    }
  }

  /// Returns this transform followed by `parent`, `Fmatrix::mul_43(parent, self)`.
  pub(crate) fn then(&self, parent: &Self) -> Self {
    Self {
      i: parent.rotate(&self.i),
      j: parent.rotate(&self.j),
      k: parent.rotate(&self.k),
      c: parent.transform(&self.c),
    }
  }

  /// Returns the inverse of a rigid transform.
  pub(crate) fn inverse(&self) -> Self {
    let transposed: Self = Self {
      i: Vector3d::new(self.i.x, self.j.x, self.k.x),
      j: Vector3d::new(self.i.y, self.j.y, self.k.y),
      k: Vector3d::new(self.i.z, self.j.z, self.k.z),
      c: Vector3d::new(0.0, 0.0, 0.0),
    };
    let back: Vector3d = transposed.rotate(&self.c);

    Self {
      c: Vector3d::new(-back.x, -back.y, -back.z),
      ..transposed
    }
  }

  /// Composes local transforms into model space, root downwards; `None` for a bone whose chain reaches no root.
  pub(crate) fn compose_chain(locals: &[Self], parents: &[Option<usize>]) -> Vec<Option<Self>> {
    let mut model: Vec<Option<Self>> = vec![None; locals.len()];

    loop {
      let mut placed: usize = 0;

      for index in 0..locals.len() {
        if model[index].is_some() {
          continue;
        }

        let resolved: Option<Self> = match parents[index] {
          None => Some(locals[index].then(&Self::identity())),
          Some(parent) => model[parent].as_ref().map(|it| locals[index].then(it)),
        };

        if let Some(resolved) = resolved {
          model[index] = Some(resolved);
          placed += 1;
        }
      }

      if placed == 0 {
        return model;
      }
    }
  }

  /// Returns the transform mirrored through `z`, which converts it between engine and renderer space.
  pub(crate) fn mirrored(&self) -> Self {
    Self {
      i: Vector3d {
        x: self.i.x,
        y: self.i.y,
        z: -self.i.z,
      },
      j: Vector3d {
        x: self.j.x,
        y: self.j.y,
        z: -self.j.z,
      },
      k: Vector3d {
        x: -self.k.x,
        y: -self.k.y,
        z: self.k.z,
      },
      c: Vector3d {
        x: self.c.x,
        y: self.c.y,
        z: -self.c.z,
      },
    }
  }

  /// Creates a transform from one in renderer space without converting it.
  ///
  /// Composing in either space gives the same result, because the mirror commutes with composition.
  pub(crate) fn from_renderer_space(transform: &VisualTransform) -> Self {
    Self {
      i: transform.i,
      j: transform.j,
      k: transform.k,
      c: transform.c,
    }
  }

  /// Returns the public form of a transform already in renderer space, without converting it.
  pub(crate) fn to_visual(&self) -> VisualTransform {
    VisualTransform {
      i: self.i,
      j: self.j,
      k: self.k,
      c: self.c,
    }
  }

  /// Converts an engine-space transform to its public form in renderer space.
  pub(crate) fn to_renderer_space(&self) -> VisualTransform {
    let mirrored: Self = self.mirrored();

    VisualTransform {
      i: mirrored.i,
      j: mirrored.j,
      k: mirrored.k,
      c: mirrored.c,
    }
  }

  pub(crate) fn rotate(&self, vector: &Vector3d) -> Vector3d {
    Vector3d {
      x: self.i.x * vector.x + self.j.x * vector.y + self.k.x * vector.z,
      y: self.i.y * vector.x + self.j.y * vector.y + self.k.y * vector.z,
      z: self.i.z * vector.x + self.j.z * vector.y + self.k.z * vector.z,
    }
  }

  pub(crate) fn transform(&self, point: &Vector3d) -> Vector3d {
    let rotated: Vector3d = self.rotate(point);

    Vector3d {
      x: rotated.x + self.c.x,
      y: rotated.y + self.c.y,
      z: rotated.z + self.c.z,
    }
  }
}

impl From<&Affine3d> for BindTransform {
  fn from(transform: &Affine3d) -> Self {
    Self {
      i: transform.x_axis,
      j: transform.y_axis,
      k: transform.z_axis,
      c: transform.translation,
    }
  }
}

#[cfg(test)]
mod tests {
  use std::f32::consts::FRAC_PI_2;

  use super::{BindTransform, Quaternion, Vector3d};
  use crate::pack::visual_conversion::convert_vector;

  fn vector(x: f32, y: f32, z: f32) -> Vector3d {
    Vector3d { x, y, z }
  }

  fn assert_close(actual: &Vector3d, expected: Vector3d) {
    let epsilon: f32 = 1e-5;

    assert!(
      (actual.x - expected.x).abs() < epsilon
        && (actual.y - expected.y).abs() < epsilon
        && (actual.z - expected.z).abs() < epsilon,
      "expected {expected:?}, got {actual:?}"
    );
  }

  #[test]
  fn an_unrotated_bind_is_a_plain_translation() {
    let transform: BindTransform = BindTransform::from_bind(&vector(0.0, 0.0, 0.0), &vector(1.0, 2.0, 3.0));

    assert_close(&transform.i, vector(1.0, 0.0, 0.0));
    assert_close(&transform.j, vector(0.0, 1.0, 0.0));
    assert_close(&transform.k, vector(0.0, 0.0, 1.0));
    assert_close(&transform.c, vector(1.0, 2.0, 3.0));
  }

  #[test]
  fn a_quarter_turn_about_y_follows_the_engines_euler_convention() {
    // `setXYZi(x, y, z)` is `setHPB(-y, -x, -z)`, so this turn enters `setHPB` as h = -pi/2, whose basis takes +x to -z
    // (`matrix.cpp:437`, by hand). A wrong sign or order still gives a rotation, so the whole basis is checked.
    let transform: BindTransform = BindTransform::from_bind(&vector(0.0, FRAC_PI_2, 0.0), &vector(0.0, 0.0, 0.0));

    assert_close(&transform.i, vector(0.0, 0.0, -1.0));
    assert_close(&transform.j, vector(0.0, 1.0, 0.0));
    assert_close(&transform.k, vector(1.0, 0.0, 0.0));
    assert_close(&transform.transform(&vector(1.0, 0.0, 0.0)), vector(0.0, 0.0, -1.0));
  }

  #[test]
  fn a_child_bind_is_composed_through_its_parent() {
    // `mul_43(parent, child)` passes a point through the child first; the other order would put this joint at (1, 0,
    // 0).
    let parent: BindTransform = BindTransform::from_bind(&vector(0.0, FRAC_PI_2, 0.0), &vector(0.0, 0.0, 0.0));
    let child: BindTransform = BindTransform::from_bind(&vector(0.0, 0.0, 0.0), &vector(1.0, 0.0, 0.0));

    assert_close(&child.then(&parent).c, vector(0.0, 0.0, -1.0));
  }

  #[test]
  fn translations_accumulate_down_a_chain() {
    let root: BindTransform = BindTransform::from_bind(&vector(0.0, 0.0, 0.0), &vector(1.0, 2.0, 3.0));
    let child: BindTransform = BindTransform::from_bind(&vector(0.0, 0.0, 0.0), &vector(0.0, 5.0, 0.0));

    assert_close(&child.then(&root).c, vector(1.0, 7.0, 3.0));
  }

  #[test]
  fn an_identity_quaternion_key_is_a_plain_translation() {
    let transform: BindTransform = BindTransform::from_key(
      &Quaternion {
        x: 0.0,
        y: 0.0,
        z: 0.0,
        w: 1.0,
      },
      &vector(1.0, 2.0, 3.0),
    );

    assert_close(&transform.i, vector(1.0, 0.0, 0.0));
    assert_close(&transform.j, vector(0.0, 1.0, 0.0));
    assert_close(&transform.k, vector(0.0, 0.0, 1.0));
    assert_close(&transform.c, vector(1.0, 2.0, 3.0));
  }

  #[test]
  fn a_quarter_turn_key_about_y_builds_the_basis_mk_xform_states() {
    // By hand from `matrix.cpp:41` for q = (0, sin45, 0, cos45), +x goes to +z. The whole basis is checked, because a
    // transposition is still a valid rotation. The Euler test above turns the other way, because `setXYZi` negates its
    // arguments.
    let half: f32 = FRAC_PI_2 / 2.0;
    let transform: BindTransform = BindTransform::from_key(
      &Quaternion {
        x: 0.0,
        y: half.sin(),
        z: 0.0,
        w: half.cos(),
      },
      &vector(0.0, 0.0, 0.0),
    );

    assert_close(&transform.i, vector(0.0, 0.0, 1.0));
    assert_close(&transform.j, vector(0.0, 1.0, 0.0));
    assert_close(&transform.k, vector(-1.0, 0.0, 0.0));
    assert_close(&transform.transform(&vector(1.0, 0.0, 0.0)), vector(0.0, 0.0, 1.0));
  }

  #[test]
  fn mirroring_a_transform_agrees_with_mirroring_what_it_produces() {
    // The rotation is asymmetric and the translation off-axis, because a turn about y alone also passes with the wrong
    // mirror.
    let transform: BindTransform = BindTransform::from_bind(&vector(0.3, -0.7, 1.1), &vector(1.0, -2.0, 3.0));
    let point: Vector3d = vector(0.4, 0.5, -0.6);

    let posed_then_converted: Vector3d = convert_vector(&transform.transform(&point));
    let converted_then_posed: Vector3d = transform.mirrored().transform(&convert_vector(&point));

    assert_close(&converted_then_posed, posed_then_converted);
  }

  #[test]
  fn mirroring_twice_returns_the_transform() {
    let transform: BindTransform = BindTransform::from_bind(&vector(0.3, -0.7, 1.1), &vector(1.0, -2.0, 3.0));
    let round_trip: BindTransform = transform.mirrored().mirrored();

    assert_close(&round_trip.i, transform.i);
    assert_close(&round_trip.j, transform.j);
    assert_close(&round_trip.k, transform.k);
    assert_close(&round_trip.c, transform.c);
  }
}

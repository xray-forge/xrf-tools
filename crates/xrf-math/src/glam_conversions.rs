//! The vectors as `glam`'s and back, components unchanged and in the same space: `f32` ones as `Vec3` and `Vec2`, `f64`
//! ones as `DVec3` and `DVec2`.

use glam::{DVec2, DVec3, Vec2, Vec3};

use crate::vector_2d::Vector2d;
use crate::vector_3d::Vector3d;

macro_rules! impl_glam_conversions {
  ($float:ty, $vec3:ty, $vec2:ty) => {
    impl From<&Vector3d<$float>> for $vec3 {
      fn from(vector: &Vector3d<$float>) -> Self {
        Self::new(vector.x, vector.y, vector.z)
      }
    }

    impl From<Vector3d<$float>> for $vec3 {
      fn from(vector: Vector3d<$float>) -> Self {
        Self::from(&vector)
      }
    }

    impl From<&$vec3> for Vector3d<$float> {
      fn from(vector: &$vec3) -> Self {
        Self::new(vector.x, vector.y, vector.z)
      }
    }

    impl From<$vec3> for Vector3d<$float> {
      fn from(vector: $vec3) -> Self {
        Self::from(&vector)
      }
    }

    impl From<Vector2d<$float>> for $vec2 {
      fn from(vector: Vector2d<$float>) -> Self {
        Self::new(vector.x, vector.y)
      }
    }

    impl From<$vec2> for Vector2d<$float> {
      fn from(vector: $vec2) -> Self {
        Self::new(vector.x, vector.y)
      }
    }
  };
}

impl_glam_conversions!(f32, Vec3, Vec2);
impl_glam_conversions!(f64, DVec3, DVec2);

#[cfg(test)]
mod tests {
  use glam::{DVec2, DVec3, Vec2, Vec3};

  use crate::vector_2d::Vector2d;
  use crate::vector_3d::Vector3d;

  #[test]
  fn carries_each_component_across_and_back() {
    let stored: Vector3d = Vector3d::new(1.5, -2.0, 3.25);

    assert_eq!(Vec3::from(&stored), Vec3::new(1.5, -2.0, 3.25));
    assert_eq!(Vector3d::from(Vec3::from(stored)), stored);
    assert_eq!(Vector3d::from(&Vec3::new(1.5, -2.0, 3.25)), stored);
    assert_eq!(
      Vector2d::from(Vec2::from(Vector2d::new(0.25, 4.0))),
      Vector2d::new(0.25, 4.0)
    );
  }

  #[test]
  fn carries_double_precision_components_across_and_back() {
    let stored: Vector3d<f64> = Vector3d::new(0.1, -2.0, 1e-300);

    assert_eq!(DVec3::from(&stored), DVec3::new(0.1, -2.0, 1e-300));
    assert_eq!(Vector3d::from(DVec3::from(stored)), stored);
    assert_eq!(
      Vector2d::from(DVec2::from(Vector2d::new(0.1_f64, 4.0))),
      Vector2d::new(0.1, 4.0)
    );
  }
}

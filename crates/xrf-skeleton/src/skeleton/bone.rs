use xrf_math::Affine3d;

use crate::skeleton::bone_joint::BoneJoint;
use crate::skeleton::hit_shape::HitShape;

/// Bone of a [`crate::Skeleton`].
#[derive(Clone, Debug, PartialEq)]
pub struct Bone {
  pub name: String,
  /// Index of the bone it hangs from, or `None` for a root.
  pub parent: Option<usize>,
  /// Place against its parent while no clip moves it.
  pub bind: Affine3d,
  /// Surface that a hit on its shape reports.
  pub surface: String,
  /// Shape in the bone's own space.
  pub shape: Option<HitShape>,
  /// Whether rays pass through its shape.
  pub ignores_rays: bool,
  /// Whether its shape touches nothing.
  pub ignores_physics: bool,
  /// Mass in kilograms.
  pub mass: f32,
  /// Joint to its parent, or `None` for a bone welded to it.
  pub joint: Option<BoneJoint>,
}

impl Bone {
  /// Creates a bone without a surface, a shape or a mass, welded to its parent.
  pub fn new(name: &str, parent: Option<usize>, bind: Affine3d) -> Self {
    Self {
      name: String::from(name),
      parent,
      bind,
      surface: String::new(),
      shape: None,
      ignores_rays: false,
      ignores_physics: false,
      mass: 0.0,
      joint: None,
    }
  }
}

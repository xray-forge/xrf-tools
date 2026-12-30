/// Kind of a hit shape, which the start of its node's name in the glTF file tells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HitShapeKind {
  Box,
  Sphere,
  /// Along its own Y.
  Cylinder,
}

impl HitShapeKind {
  /// Start of the name of every hit shape.
  pub const PREFIX: &'static str = "hit_";
  /// Name of the material that shows hit shapes in an editor.
  pub const MATERIAL: &'static str = "hit_shape";

  const ALL: [Self; 3] = [Self::Box, Self::Sphere, Self::Cylinder];

  /// Returns the start of the name of a shape of this kind, which its bone's name follows.
  pub const fn get_prefix(self) -> &'static str {
    match self {
      Self::Box => "hit_box_",
      Self::Sphere => "hit_sphere_",
      Self::Cylinder => "hit_cylinder_",
    }
  }

  /// Finds the kind that the name of a node tells.
  pub fn find_by_name(name: &str) -> Option<Self> {
    Self::ALL.into_iter().find(|it| name.starts_with(it.get_prefix()))
  }
}

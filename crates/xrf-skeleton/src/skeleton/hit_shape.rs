use xrf_math::{Cylinder, Obb, Sphere};

/// Shape of a bone, which bullets strike and physics collides.
#[derive(Clone, Debug, PartialEq)]
pub enum HitShape {
  Box(Obb),
  Sphere(Sphere),
  Cylinder(Cylinder),
}

use xrf_math::glam::{Mat3, Vec3};

/// Shape of a [`VolumePart`](crate::VolumePart), in its object's own space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum VolumePartShape {
  Sphere {
    center: Vec3,
    radius: f32,
  },
  Box {
    center: Vec3,
    /// Three sides of the box, each a column as long as the side.
    sides: Mat3,
  },
}

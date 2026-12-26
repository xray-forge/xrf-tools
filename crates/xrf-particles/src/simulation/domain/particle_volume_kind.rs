/// `PDomainEnum`: the shape of a particle region, by its stored code.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ParticleVolumeKind {
  Point,
  Line,
  Triangle,
  Plane,
  Box,
  Sphere,
  Cylinder,
  Cone,
  Blob,
  Disc,
  Rectangle,
  /// An unknown code. No point is inside it or generated in it.
  Unknown(u32),
}

impl From<u32> for ParticleVolumeKind {
  fn from(code: u32) -> Self {
    match code {
      0 => Self::Point,
      1 => Self::Line,
      2 => Self::Triangle,
      3 => Self::Plane,
      4 => Self::Box,
      5 => Self::Sphere,
      6 => Self::Cylinder,
      7 => Self::Cone,
      8 => Self::Blob,
      9 => Self::Disc,
      10 => Self::Rectangle,
      code => Self::Unknown(code),
    }
  }
}

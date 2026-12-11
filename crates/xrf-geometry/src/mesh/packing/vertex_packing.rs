/// How an export packs a split's corners into vertices (see [`crate::VertexPacker`]): the grid of
/// candidates it lays over the object's box, whether a face packing onto the vertices of one already added is dropped,
/// and whether corners near each other become one point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VertexPacking {
  /// Cells along each axis, past the first.
  pub cells: [u32; 3],
  /// How far the grid's box reaches past the object's on every side, before the `EPS` both exports add.
  pub growth: f32,
  /// Whether a face whose corners pack onto the vertices of a face already added, in any winding, is dropped.
  pub(crate) drops_repeated_faces: bool,
  /// Whether only corners at one position, bit for bit, share a point, where both exports move a corner onto a vertex
  /// within a millimetre and drop a face with two corners as near as that.
  pub(crate) is_exact: bool,
}

impl VertexPacking {
  /// `CSkeletonCollectorPacked`: `clpSMX`, `clpSMY` and `clpSMZ` cells over the object's box grown by
  /// `g_EpsSkelPositionDelta`, a repeated face dropped.
  pub const SKELETON: Self = Self {
    cells: [28, 16, 28],
    growth: 1e-3,
    drops_repeated_faces: true,
    is_exact: false,
  };

  /// `CObjectOGFCollectorPacked`: `clpOGFMX`, `clpOGFMY` and `clpOGFMZ` cells over the object's box, a face dropped
  /// only where two of its corners pack onto one vertex.
  pub const RIGID: Self = Self {
    cells: [48, 16, 48],
    growth: 0.0,
    drops_repeated_faces: false,
    is_exact: false,
  };

  /// The same packing with every corner left where it stands, for geometry whose points are already those to draw.
  pub const fn exact(self) -> Self {
    Self { is_exact: true, ..self }
  }
}

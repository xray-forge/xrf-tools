/// Settings of an export's packing of a split's corners into vertices ([`crate::VertexPacker`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VertexPacking {
  /// Cells of the grid along each axis, past the first.
  pub cells: [u32; 3],
  /// Margin of the grid's box around the object's on every side, before the `EPS` both exports add.
  pub growth: f32,
  /// Whether a face on the same vertices as an earlier one, in any winding, is dropped.
  pub(crate) drops_repeated_faces: bool,
  /// Whether corners share a point only at one position, bit for bit. Both exports instead move a corner onto a vertex
  /// within a millimetre, and drop a face with two corners that close.
  pub(crate) is_exact: bool,
}

impl VertexPacking {
  /// `CSkeletonCollectorPacked`: `clpSMX`, `clpSMY` and `clpSMZ` cells over the object's box grown by
  /// `g_EpsSkelPositionDelta`, with repeated faces dropped.
  pub const SKELETON: Self = Self {
    cells: [28, 16, 28],
    growth: 1e-3,
    drops_repeated_faces: true,
    is_exact: false,
  };

  /// `CObjectOGFCollectorPacked`: `clpOGFMX`, `clpOGFMY` and `clpOGFMZ` cells over the object's box, with repeated
  /// faces kept.
  pub const RIGID: Self = Self {
    cells: [48, 16, 48],
    growth: 0.0,
    drops_repeated_faces: false,
    is_exact: false,
  };

  /// Returns the same packing with every corner left in place, for geometry whose points are already final.
  pub const fn exact(self) -> Self {
    Self { is_exact: true, ..self }
  }
}

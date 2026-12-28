/// Precision of the normal stored in a compiled vertex.
///
/// It decides how far apart one normal may come back, smoothed across a seam or turned around in a two-sided copy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NormalPrecision {
  /// Three floats, as in an OGF.
  ///
  /// The export sums the fan of each corner from a different face, so one smoothed normal can differ in its last bits.
  /// A hard edge differs by far more.
  Float,
  /// A byte a component, `(n + 1) * 127.5` truncated, as in a level (`D3DCOLOR`).
  ///
  /// The inverted normal of a mirror truncates one step off the exact negation. Over vanilla CoP's levels 11.7 million
  /// mirrored corners stand one step off and 36 at none, while corners sharing a position agree exactly or differ by
  /// over 20 steps.
  Byte,
  /// No normal, as in a detail model (`fvfVertexIn`).
  ///
  /// Nothing tells a hard edge from a soft one or a face from its mirror, and `EDetail::Update` drops a mirror anyway.
  Unstored,
}

impl NormalPrecision {
  /// Component difference within which two float normals are one.
  const FLOAT_TOLERANCE: f32 = 1e-3;

  /// One quantisation step, `1 / 127.5`, plus the float error of its decoding.
  const BYTE_TOLERANCE: f32 = 1.0 / 127.5 + 1e-5;

  /// Returns the component difference within which normals of `self` and `other` precision are one.
  ///
  /// The coarser precision decides, and `None` means either stores no normal.
  pub(crate) fn get_tolerance_with(self, other: Self) -> Option<f32> {
    match (self, other) {
      (Self::Unstored, _) | (_, Self::Unstored) => None,
      (Self::Byte, _) | (_, Self::Byte) => Some(Self::BYTE_TOLERANCE),
      (Self::Float, Self::Float) => Some(Self::FLOAT_TOLERANCE),
    }
  }
}

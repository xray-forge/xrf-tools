use crate::surface::XraySurfaceDraw;

/// Blend equation selected by the `Blending` token of `B_SCREEN_SET`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum XrayScreenSetBlending {
  /// `SET`: written over the destination without reading alpha.
  Set,
  /// `BLEND`, `BLEND (2r)`, `BLEND (4r)`: source alpha over inverse source alpha, alpha tested.
  Blend,
  /// `ADD`: added, without an alpha test.
  Add,
  /// `MUL`: multiplied by the destination, without an alpha test.
  Multiply,
  /// `MUL_2X`, `MUL_2X (B^D)`: multiplied by the destination and doubled, without an alpha test.
  MultiplyDoubled,
  /// `ALPHA-ADD`: added, weighted by the source alpha, alpha tested.
  AlphaAdd,
  /// `SET (2r)`: written over the destination, with an alpha test against zero that discards nothing.
  SetTested,
}

impl XrayScreenSetBlending {
  /// Name of the token property.
  pub(crate) const PROPERTY: &'static str = "Blending";

  /// Returns the equation of a token index, or `None` for an index no version of the class defines.
  pub(crate) const fn of(selected: u32) -> Option<Self> {
    match selected {
      0 => Some(Self::Set),
      1 | 8 | 9 => Some(Self::Blend),
      2 => Some(Self::Add),
      3 => Some(Self::Multiply),
      4 | 6 => Some(Self::MultiplyDoubled),
      5 => Some(Self::AlphaAdd),
      7 => Some(Self::SetTested),
      _ => None,
    }
  }

  /// Returns the draw mode of this equation; `reference` is the blender's `Alpha ref`.
  pub(crate) const fn draw(self, reference: u8) -> XraySurfaceDraw {
    match self {
      // `Set` does not blend, and the test of `SetTested` against zero discards nothing.
      Self::Set | Self::SetTested => XraySurfaceDraw::Opaque,
      Self::Blend => XraySurfaceDraw::Blended { reference },
      Self::Add => XraySurfaceDraw::Added {
        is_weighted: false,
        reference: 0,
      },
      Self::AlphaAdd => XraySurfaceDraw::Added {
        is_weighted: true,
        reference,
      },
      Self::Multiply => XraySurfaceDraw::Multiplied { is_doubled: false },
      Self::MultiplyDoubled => XraySurfaceDraw::Multiplied { is_doubled: true },
    }
  }
}

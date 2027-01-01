use crate::surface::XraySurfaceDraw;

/// Blend equation selected by the `Blending` token of `B_PARTICLE`, as the deferred renderer compiles it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum XrayParticleBlending {
  /// `SET`: the lit deferred pass `deffer_particle`, cut out at the shader's own constant.
  Set,
  /// `BLEND`: source alpha over inverse source alpha.
  Blend,
  /// `ADD`: added.
  Add,
  /// `MUL`: multiplied by the destination.
  Multiply,
  /// `MUL_2X`: multiplied by the destination and doubled.
  MultiplyDoubled,
  /// `ALPHA-ADD`: added, weighted by the source alpha.
  AlphaAdd,
}

impl XrayParticleBlending {
  /// Name of the token property.
  pub(crate) const PROPERTY: &'static str = "Blending";

  /// Returns the equation of a token index, or `None` for an index the class does not define.
  pub(crate) const fn of(selected: u32) -> Option<Self> {
    match selected {
      0 => Some(Self::Set),
      1 => Some(Self::Blend),
      2 => Some(Self::Add),
      3 => Some(Self::Multiply),
      4 => Some(Self::MultiplyDoubled),
      5 => Some(Self::AlphaAdd),
      _ => None,
    }
  }

  /// Returns the draw mode of this equation; every forward pass tests alpha against zero, whatever `Alpha ref` says.
  pub(crate) const fn draw(self) -> XraySurfaceDraw {
    match self {
      // Written into the g-buffer and lit there, like every cut-out surface.
      Self::Set => XraySurfaceDraw::AlphaTested {
        reference: XraySurfaceDraw::DEFERRED_ALPHA_REFERENCE,
      },
      Self::Blend => XraySurfaceDraw::Blended { reference: 0 },
      Self::Add => XraySurfaceDraw::Added {
        is_weighted: false,
        reference: 0,
      },
      Self::Multiply => XraySurfaceDraw::Multiplied { is_doubled: false },
      Self::MultiplyDoubled => XraySurfaceDraw::Multiplied { is_doubled: true },
      Self::AlphaAdd => XraySurfaceDraw::Added {
        is_weighted: true,
        reference: 0,
      },
    }
  }
}

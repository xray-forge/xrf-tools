use serde::Serialize;
use xrf_material::MaterialBlend;

/// Draw mode of a surface once its shader is compiled.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum XraySurfaceDraw {
  /// Every texel is drawn, and the texture's alpha is ignored.
  Opaque,
  /// Texels below the reference are discarded and the rest are drawn opaque, in the g-buffer pass.
  AlphaTested { reference: u8 },
  /// Drawn in a forward pass, source alpha over inverse source alpha, with an alpha test against the reference.
  Blended { reference: u8 },
  /// Added to the destination, as a glow is. `is_weighted` multiplies the source by its alpha (`ALPHA-ADD`,
  /// `blend(srcalpha, one)`) instead of adding it whole (`ADD`, `blend(one, one)`).
  Added { reference: u8, is_weighted: bool },
  /// Multiplied into the destination, as a decal that darkens a wall is. `is_doubled` is `MUL_2X`, whose destination
  /// factor is the source colour instead of zero.
  Multiplied { is_doubled: bool },
  /// Blended by an equation that keeps the destination and drops the source, so nothing is drawn.
  Invisible,
  /// Drawn by a `water` program: reflects the sky, ripples and distorts what is behind it.
  ///
  /// `is_soft` marks a program that blends by the depth behind it, as `water_soft` of the vanilla engine and every
  /// water program of the extended engine do; plain `water` does not blend.
  Water { is_soft: bool },
}

impl XraySurfaceDraw {
  /// Alpha reference of a cut-out surface: `def_aref`, a constant of the deferred pixel shader.
  pub const DEFERRED_ALPHA_REFERENCE: u8 = 200;

  /// [`Self::DEFERRED_ALPHA_REFERENCE`] as an alpha in `[0, 1]`.
  pub const DEFERRED_CUTOFF: f32 = Self::get_cutoff(Self::DEFERRED_ALPHA_REFERENCE);

  /// Returns how a surface drawn so is blended, or `None` for one that is invisible or water.
  pub fn to_blend(self) -> Option<MaterialBlend> {
    match self {
      Self::Opaque => Some(MaterialBlend::Opaque),
      Self::AlphaTested { reference } => Some(MaterialBlend::Masked {
        cutoff: Self::get_cutoff(reference),
      }),
      Self::Blended { reference } => Some(MaterialBlend::Alpha {
        cutoff: Self::get_cutoff(reference),
      }),
      Self::Added { reference, is_weighted } => Some(MaterialBlend::Additive {
        cutoff: Self::get_cutoff(reference),
        is_weighted,
      }),
      Self::Multiplied { is_doubled } => Some(MaterialBlend::Multiply { is_doubled }),
      Self::Invisible | Self::Water { .. } => None,
    }
  }

  const fn get_cutoff(reference: u8) -> f32 {
    reference as f32 / 255.0
  }
}

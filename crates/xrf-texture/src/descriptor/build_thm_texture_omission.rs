use xray_thm::ThmTextureFlag;

/// Descriptor feature the builder does not reproduce.
///
/// The SDK passes each of them to nvDXT, a closed library, and no shipped texture shows the effect.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuildThmTextureOmission {
  ColorBorder,
  AlphaBorder,
  BinaryAlpha,
}

impl BuildThmTextureOmission {
  /// Returns the SDK's name of the field.
  pub const fn field(self) -> &'static str {
    match self {
      Self::ColorBorder => ThmTextureFlag::ColorBorder.label(),
      Self::AlphaBorder => ThmTextureFlag::AlphaBorder.label(),
      Self::BinaryAlpha => ThmTextureFlag::BinaryAlpha.label(),
    }
  }

  /// Returns the reason to show to a user.
  pub const fn reason(self) -> &'static str {
    match self {
      Self::ColorBorder => {
        "the colour border is drawn inside nvDXT, whose code is not available, and no shipped texture that asks for one \
         shows what it draws, so there is nothing to reproduce it from"
      }
      Self::AlphaBorder => {
        "the alpha border is drawn inside nvDXT, whose code is not available, and no descriptor anywhere sets the flag, \
         so there is nothing to check a guess against"
      }
      Self::BinaryAlpha => {
        "the converter passes a threshold of zero into a closed library, and no corpus descriptor sets the flag, so \
         there is nothing to reproduce and nothing to check against"
      }
    }
  }
}

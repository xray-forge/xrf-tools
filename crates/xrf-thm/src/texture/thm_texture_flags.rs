use serde::{Deserialize, Serialize};

use crate::texture::thm_texture_flag::ThmTextureFlag;

/// Texture param flag word, `Flags32 flags` of `STextureParams` (`ETextureParams.h`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "u32", into = "u32")]
pub struct ThmTextureFlags(u32);

impl ThmTextureFlags {
  /// Flag word `STextureParams::STextureParams` gives a new descriptor (`ETextureParams.h:115`).
  pub const DEFAULT: Self = Self::none()
    .with(ThmTextureFlag::GenerateMipMaps, true)
    .with(ThmTextureFlag::DitherColor, true);

  /// Creates a word with no bit set.
  pub const fn none() -> Self {
    Self(0)
  }

  /// Returns the word as the file stores it.
  pub const fn raw(self) -> u32 {
    self.0
  }

  /// Returns whether the flag is set.
  pub const fn has(self, flag: ThmTextureFlag) -> bool {
    self.0 & flag.bit() != 0
  }

  /// Returns the word with one flag set or cleared.
  pub const fn with(self, flag: ThmTextureFlag, is_set: bool) -> Self {
    if is_set {
      Self(self.0 | flag.bit())
    } else {
      Self(self.0 & !flag.bit())
    }
  }

  /// Returns the word with every bit of `flags` set, named or not.
  pub const fn with_all(self, flags: Self) -> Self {
    Self(self.0 | flags.0)
  }

  /// Returns the word with every bit of `flags` cleared, named or not.
  pub const fn without_all(self, flags: Self) -> Self {
    Self(self.0 & !flags.0)
  }

  /// Sets or clears one flag in place.
  pub const fn set(&mut self, flag: ThmTextureFlag, is_set: bool) {
    *self = self.with(flag, is_set);
  }

  /// Returns the named flags that are set, in bit order.
  pub fn named(self) -> impl Iterator<Item = ThmTextureFlag> {
    ThmTextureFlag::NAMED.into_iter().filter(move |flag| self.has(*flag))
  }

  /// Returns the set bits the SDK has no name for.
  pub fn unnamed(self) -> u32 {
    ThmTextureFlag::NAMED
      .into_iter()
      .fold(self.0, |remaining, flag| remaining & !flag.bit())
  }
}

impl From<u32> for ThmTextureFlags {
  fn from(raw: u32) -> Self {
    Self(raw)
  }
}

impl From<ThmTextureFlags> for u32 {
  fn from(flags: ThmTextureFlags) -> Self {
    flags.0
  }
}

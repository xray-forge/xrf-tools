use serde::{Deserialize, Serialize};

/// Lighting model of a texture, a pair of shading models, `STextureParams::ETMaterial` (`ETextureParams.h`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "u32", into = "u32")]
pub enum ThmMaterial {
  OrenNayarBlin,
  BlinPhong,
  PhongMetal,
  MetalOrenNayar,
  /// Value the SDK has no name for, kept to write it back unchanged.
  Unknown(u32),
}

impl ThmMaterial {
  /// Every material the SDK names, in declaration order.
  pub const NAMED: [Self; 4] = [
    Self::OrenNayarBlin,
    Self::BlinPhong,
    Self::PhongMetal,
    Self::MetalOrenNayar,
  ];

  /// Returns the editor's token for the material, `tmtl_token` (`ETextureParams.cpp`), or the number of an unnamed one.
  pub fn label(self) -> String {
    match self {
      Self::OrenNayarBlin => String::from("OrenNayar <-> Blin"),
      Self::BlinPhong => String::from("Blin <-> Phong"),
      Self::PhongMetal => String::from("Phong <-> Metal"),
      Self::MetalOrenNayar => String::from("Metal <-> OrenNayar"),
      Self::Unknown(raw) => raw.to_string(),
    }
  }
}

impl Default for ThmMaterial {
  /// Returns `tmBlin_Phong`, as `STextureParams::STextureParams` sets (`ETextureParams.h:120`).
  fn default() -> Self {
    Self::BlinPhong
  }
}

impl From<u32> for ThmMaterial {
  fn from(raw: u32) -> Self {
    match raw {
      0 => Self::OrenNayarBlin,
      1 => Self::BlinPhong,
      2 => Self::PhongMetal,
      3 => Self::MetalOrenNayar,
      raw => Self::Unknown(raw),
    }
  }
}

impl From<ThmMaterial> for u32 {
  fn from(material: ThmMaterial) -> Self {
    match material {
      ThmMaterial::OrenNayarBlin => 0,
      ThmMaterial::BlinPhong => 1,
      ThmMaterial::PhongMetal => 2,
      ThmMaterial::MetalOrenNayar => 3,
      ThmMaterial::Unknown(raw) => raw,
    }
  }
}

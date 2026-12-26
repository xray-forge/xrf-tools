use serde::{Deserialize, Serialize};
use xrf_dds::DdsEncodeCandidate;

/// Format of both halves of a bump pair.
///
/// Both formats keep alpha at full precision, which the normal's `x` in the first half and the height in the second
/// need; BC1 keeps one bit of alpha and BC2 four. The second half's error plane is measured against the encoded first
/// half, so the halves always share a format.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GenerateBumpFormat {
  /// DXT5, which `DXTCompressBump` writes and both DX9 and DX11 load.
  #[default]
  Bc3,
  /// BC7, which loses less of the normals but which D3DX9, and so the DX9 renderer, cannot load.
  Bc7,
}

impl GenerateBumpFormat {
  pub const ALL: [Self; 2] = [Self::Bc3, Self::Bc7];

  /// Returns the encoder candidate of this format, which also tells its renderer support.
  pub const fn to_candidate(self) -> DdsEncodeCandidate {
    match self {
      Self::Bc3 => DdsEncodeCandidate::Bc3,
      Self::Bc7 => DdsEncodeCandidate::Bc7,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::GenerateBumpFormat;

  #[test]
  fn only_a_bc7_pair_is_refused_by_a_renderer() {
    assert!(GenerateBumpFormat::Bc7.to_candidate().is_refused_anywhere());
    assert!(!GenerateBumpFormat::Bc3.to_candidate().is_refused_anywhere());
  }
}

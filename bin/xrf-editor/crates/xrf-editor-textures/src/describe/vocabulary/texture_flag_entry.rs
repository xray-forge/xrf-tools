use serde::Serialize;
use xray_thm::ThmTextureFlag;

/// Named bit of the `STextureParams` flag word.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TextureFlagEntry {
  /// Bit as a mask, not an index: the SDK's bits are not contiguous.
  pub bit: u32,
  pub label: String,
}

impl TextureFlagEntry {
  /// Returns the named bits of the flag word.
  pub(crate) fn of_all() -> Vec<Self> {
    ThmTextureFlag::NAMED
      .into_iter()
      .map(|flag| Self {
        bit: flag.bit(),
        label: flag.label().to_owned(),
      })
      .collect()
  }
}

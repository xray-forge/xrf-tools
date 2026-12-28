use serde::Serialize;
use xray_thm::ThmTextureType;

/// Changes the SDK's editor makes when a descriptor gets a texture type (`STextureParams::OnTypeChange`).
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TextureTypeChange {
  pub texture_type: u32,
  /// Bits cleared from the flag word before `set_flags` are set.
  pub cleared_flags: u32,
  pub set_flags: u32,
  /// Format the type sets, or `None` to keep the descriptor's own.
  pub format: Option<u32>,
  /// Mip filter the type sets, or `None` to keep the descriptor's own.
  pub mip_filter: Option<u32>,
}

impl TextureTypeChange {
  /// Returns the change for every type the SDK names, in SDK order.
  pub(crate) fn of_all() -> Vec<Self> {
    ThmTextureType::NAMED
      .into_iter()
      .map(|texture_type| Self {
        texture_type: texture_type.into(),
        cleared_flags: texture_type.get_cleared_flags().raw(),
        set_flags: texture_type.get_set_flags().raw(),
        format: texture_type.get_format().map(u32::from),
        mip_filter: texture_type.get_mip_filter().map(u32::from),
      })
      .collect()
  }
}

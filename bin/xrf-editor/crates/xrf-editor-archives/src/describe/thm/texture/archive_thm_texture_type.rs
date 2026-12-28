use serde::Serialize;
use xray_thm::{ThmFile, ThmTextureType};

/// Kind of texture a descriptor describes, `STextureParams::ETType`.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveThmTextureType {
  /// Engine token of the kind, or its number when the SDK does not name it.
  pub label: String,
  pub value: u32,
  /// Whether `CTextureDescrMngr::LoadTHM` reads the bump, detail and material of this kind.
  pub is_read_by_engine: bool,
  /// Whether the file declares the kind, rather than the engine's zero default applying.
  pub is_declared: bool,
}

impl ArchiveThmTextureType {
  /// Returns the texture kind of a descriptor, declared or defaulted.
  pub fn of(file: &ThmFile) -> Self {
    let texture_type: ThmTextureType = file.texture_type();

    Self {
      label: texture_type.label(),
      value: texture_type.into(),
      is_read_by_engine: texture_type.is_described_by_engine(),
      is_declared: file.texture_type.is_some(),
    }
  }
}

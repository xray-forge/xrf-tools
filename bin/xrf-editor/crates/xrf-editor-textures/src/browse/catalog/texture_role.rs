use serde::Serialize;
use xrf_material_xray_import::XrayBumpNaming;

/// Role of a texture by its name alone, without reading a descriptor.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum TextureRole {
  /// Texture a mesh or a level binds by name.
  Texture,
  /// First half of a bump pair: packed normal and gloss.
  Bump,
  /// Second half of a bump pair: packed error and height.
  BumpCompanion,
}

impl TextureRole {
  /// Returns the role a reference has by the engine's bump naming.
  pub fn of_reference(reference: &str) -> Self {
    if XrayBumpNaming::is_companion(reference) {
      Self::BumpCompanion
    } else if XrayBumpNaming::is_conventional_bump(reference) {
      Self::Bump
    } else {
      Self::Texture
    }
  }
}

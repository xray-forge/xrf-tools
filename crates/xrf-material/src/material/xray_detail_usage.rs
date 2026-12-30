use serde::Serialize;

/// Use of a detail texture, from the two texture param flags (`TextureDescrManager.cpp`).
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum XrayDetailUsage {
  Diffuse,
  Bump,
  DiffuseAndBump,
}

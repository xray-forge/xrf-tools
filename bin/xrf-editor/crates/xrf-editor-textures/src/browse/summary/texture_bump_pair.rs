use serde::Serialize;
use xrf_material_xray_import::XrayBumpNaming;

/// References of a bump pair, which the tree folds under the texture declaring it.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TextureBumpPair {
  pub bump: String,
  pub companion: String,
}

impl TextureBumpPair {
  /// Returns the pair the SDK's generator writes for `texture`.
  pub(crate) fn generated_for(texture: &str) -> Self {
    let bump: String = XrayBumpNaming::bump_of(texture);

    Self {
      companion: XrayBumpNaming::companion_of(&bump),
      bump,
    }
  }
}

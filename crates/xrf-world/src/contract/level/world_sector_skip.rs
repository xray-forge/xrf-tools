use serde::Serialize;
use xrf_visual::SectorSkip;

/// Drawable of a level sector that the packer left out, with the reason.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorldSectorSkip {
  pub sector: u32,
  pub skip: SectorSkip,
}

use serde::Serialize;
use xrf_texture::BumpAlignment;

/// Outcome of comparing one set.
#[derive(Debug, Serialize)]
#[serde(tag = "status", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub(crate) enum BumpAlignmentOutcome {
  Measured {
    alignment: BumpAlignment,
  },
  /// Diffuse held by no root, as for a descriptor left behind by a removed texture.
  MissingDiffuse,
  /// Bump held by no root, so the renderer binds its replacement; `xray-gamedata verify` reports it.
  MissingBump,
  Unread {
    reason: String,
  },
}

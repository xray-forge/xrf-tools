use serde::Serialize;
use xrf_texture::BumpAlignment;

/// Diffuse and bump of one descriptor, with how well they match.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BumpAlignmentSet {
  /// Descriptor that declares the bump.
  pub descriptor: String,
  /// Diffuse of the descriptor's name, if a root holds one.
  pub diffuse: Option<String>,
  /// Bump name in the descriptor.
  pub bump: String,
  /// File the bump resolved to, if a root holds it.
  pub bump_file: Option<String>,
  /// Whether the bump belongs to another texture instead of being the diffuse's own `<texture>_bump`.
  ///
  /// A borrowed bump follows the diffuse only as far as the two pictures agree.
  pub is_borrowed: bool,
  #[serde(flatten)]
  pub outcome: BumpAlignmentOutcome,
}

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

impl BumpAlignmentSet {
  /// Returns the measured alignment, if the set was measured.
  pub(crate) fn get_alignment(&self) -> Option<&BumpAlignment> {
    match &self.outcome {
      BumpAlignmentOutcome::Measured { alignment } => Some(alignment),
      _ => None,
    }
  }
}

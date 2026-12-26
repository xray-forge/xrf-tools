use serde::{Deserialize, Serialize};

/// Kind of drawable beside the static scene.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum RenderDrawableKind {
  /// The grass's tufts.
  Grass,
}

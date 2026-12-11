use serde::{Deserialize, Serialize};

/// Where a compiled `level.ai`'s graph identity came from.
///
/// xrAI gives every run a new random identity, which the game spawn's game graph and cross table must carry for the
/// level to load. Ours is that of the map it stands in for when the graph a spawn indexes is unchanged, so the existing
/// spawn still loads the level; otherwise one derived from that graph alone, so maps of the same graph take the same
/// identity.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AiMapGuid {
  /// That of the map it stands in for: its nodes are as many, in the same order, at the same cells and with the same
  /// links.
  Kept,
  /// Hashed from the compiled graph, there being no such map or its graph having changed.
  Derived,
}

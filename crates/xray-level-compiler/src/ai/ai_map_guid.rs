use serde::{Deserialize, Serialize};

/// Origin of the graph identity of a compiled `level.ai`.
///
/// A level loads only when the game spawn's game graph and cross table carry the same identity. xrAI draws a random one
/// on every run. This compiler keeps the replaced map's while the graph is unchanged, so the existing spawn still loads
/// the level.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AiMapGuid {
  /// Taken from the replaced map: the same number of nodes, in the same order, cells and links.
  Kept,
  /// Hashed from the compiled graph, when there is no replaced map or its graph differs.
  Derived,
}

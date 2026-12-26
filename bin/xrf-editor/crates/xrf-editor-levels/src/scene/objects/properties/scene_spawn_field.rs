use serde::Serialize;

/// Field of a spawned entity's packet as saved in `[object_N_spawndata]`, where values, custom data included, are
/// numbered in write order.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SceneSpawnField {
  pub key: String,
  /// Value as the scene stores it.
  pub value: String,
}

use serde::Serialize;
use xray_spawn::{AlifeObject, AlifeObjectAbstract, GameVertexId, SpawnId};

/// Spawned object data the viewer shows beyond position: ids and custom data.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelSpawnObjectDetails {
  /// Id in the game's built spawn, unique there.
  pub spawn_id: SpawnId,
  /// Game graph vertex; `None` without an abstract part, or while the game's spawn build has not placed the object.
  pub game_vertex_id: Option<GameVertexId>,
  /// Level graph vertex on the AI map, if any.
  pub level_vertex_id: Option<u32>,
  /// Script `custom_data`; empty when absent.
  pub custom_data: String,
}

impl LevelSpawnObjectDetails {
  /// Reads `object`'s details; without an abstract part the vertices are `None` rather than the engine's invalid
  /// values.
  pub fn of(object: &AlifeObject) -> Self {
    let base: Option<&AlifeObjectAbstract> = object.inherited.get_abstract();

    Self {
      spawn_id: object.header.spawn_id,
      game_vertex_id: base.and_then(|it| it.get_game_vertex_id()),
      level_vertex_id: base.map(|it| it.level_vertex_id),
      custom_data: base.map(|it| it.custom_data.clone()).unwrap_or_default(),
    }
  }
}

use serde::Serialize;
use xrf_spawn::{AlifeObject, AlifeObjectAbstract};

/// Spawned object data the viewer shows beyond position: ids and custom data.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelSpawnObjectDetails {
  /// ALife id in the spawn.
  pub id: u16,
  /// Game graph vertex, which places it among levels; `None` without an abstract part.
  pub game_vertex_id: Option<u16>,
  /// Level graph vertex on the AI map, if any.
  pub level_vertex_id: Option<u32>,
  /// Script `custom_data`; empty when absent.
  pub custom_data: String,
}

impl LevelSpawnObjectDetails {
  /// Reads `object`'s details, with vertices `None` rather than engine invalid values when it has no abstract part.
  pub fn of(object: &AlifeObject) -> Self {
    let base: Option<&AlifeObjectAbstract> = object.inherited.get_abstract();

    Self {
      id: object.header.id,
      game_vertex_id: base.map(|it| it.game_vertex_id),
      level_vertex_id: base.map(|it| it.level_vertex_id),
      custom_data: base.map(|it| it.custom_data.clone()).unwrap_or_default(),
    }
  }
}

use uuid::Uuid;

/// Level that the game graph declares.
pub(crate) struct RosterLevel {
  pub(crate) name: String,
  pub(crate) id: u8,
  pub(crate) guid: Uuid,
  pub(crate) graph_guid: Uuid,
  /// Spawn file whose game graph declares this level.
  pub(crate) source: String,
  /// Level guid of this level's cross table; `None` when the graph has fewer tables than levels.
  pub(crate) cross_table_level_guid: Option<Uuid>,
  pub(crate) cross_table_game_guid: Option<Uuid>,
  pub(crate) cross_table_nodes_count: Option<u32>,
}

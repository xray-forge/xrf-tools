use xrf_game_expression::Select;

/// Respawn rule of a smart terrain, from a section named in `respawn_params`: the squads to draw from (`spawn_squads`)
/// and the most to keep (`spawn_num`, a condlist).
#[derive(Clone, Debug, PartialEq)]
pub struct SmartRespawn {
  pub section: String,
  pub squads: Vec<String>,
  pub count: Select<Option<String>>,
}

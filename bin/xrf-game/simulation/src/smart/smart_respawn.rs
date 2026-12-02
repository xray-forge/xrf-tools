use xrf_game_config::Condlist;

/// Smart terrain respawn rule from a `respawn_params` line's section: squads to draw from (`spawn_squads`) and the
/// maximum kept (`spawn_num`, a condlist).
#[derive(Clone, Debug, PartialEq)]
pub struct SmartRespawn {
  pub section: String,
  pub squads: Vec<String>,
  pub count: Condlist,
}

use xrf_game_definition::Definition;

/// How a shotgun loads; a magazine is filled whole.
#[derive(Clone, Copy, Debug, Default, Definition, Eq, PartialEq)]
pub struct WeaponReload {
  /// Whether it opens, loads one round at a time and closes.
  #[field(default = false)]
  pub is_by_round: bool,
  /// Whether an action opened empty closes after its first round.
  #[field(default = false)]
  pub is_empty_close: bool,
}

use xrf_game_definition::Definition;

/// Reloading of a weapon.
#[derive(Clone, Debug, Default, Definition, Eq, PartialEq)]
pub struct WeaponReload {
  /// Whether a shotgun opens, loads one round at a time and closes.
  #[field(default = false)]
  pub is_by_round: bool,
  /// Whether a shotgun opened empty closes after its first round.
  #[field(default = false)]
  pub is_empty_close: bool,
  /// Mark of the reload motion at which the rounds are loaded. Defaults to its first mark, else its end.
  pub mark: Option<String>,
  /// Whether the model shows the rounds left. The motion's `lmg_reload` mark then shows them and loads nothing.
  #[field(default = false)]
  pub has_round_bones: bool,
}

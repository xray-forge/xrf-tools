use xrf_game_definition::Definition;

/// Reloading of a weapon.
#[derive(Clone, Debug, Default, Definition, Eq, PartialEq)]
pub struct WeaponReload {
  /// Whether the weapon opens, loads one round at a time and closes, as one with a tube does. Any other is filled at
  /// once.
  #[field(default = false)]
  pub is_by_round: bool,
  /// Whether the weapon reloads by itself after the shot that empties it, and when the trigger is pulled with nothing
  /// loaded.
  #[field(default = false)]
  pub is_automatic: bool,
  /// Whether a weapon that loads one round at a time closes after its first round when it was opened empty.
  #[field(default = false)]
  pub is_empty_close: bool,
  /// Mark of the reload motion at which the rounds are loaded. Defaults to its first mark, else its end.
  pub mark: Option<String>,
  /// Whether the model shows the rounds left. The motion's `lmg_reload` mark then shows them and loads nothing.
  #[field(default = false)]
  pub has_round_bones: bool,
}

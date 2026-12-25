use xrf_game_definition::Definition;

/// How a weapon loads.
#[derive(Clone, Debug, Default, Definition, Eq, PartialEq)]
pub struct WeaponReload {
  /// Whether a shotgun opens, loads one round at a time and closes.
  #[field(default = false)]
  pub is_by_round: bool,
  /// Whether a shotgun opened empty closes after its first round.
  #[field(default = false)]
  pub is_empty_close: bool,
  /// The mark of the reload's motion the rounds are loaded at; its first mark where left out, else its end.
  pub mark: Option<String>,
  /// Whether its model shows the rounds left, so the motion's `lmg_reload` mark shows them and loads nothing.
  #[field(default = false)]
  pub has_round_bones: bool,
}

use xrf_game_archive::Archived;

/// Ammo box row.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Archived)]
pub struct ObjectAmmo {
  /// Rounds left; an empty box stays online (`CSE_ALifeItemAmmo::can_switch_offline`).
  pub rounds: u16,
}

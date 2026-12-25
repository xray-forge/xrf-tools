use xrf_game_definition::Definition;

/// The condition, of 1 for a new weapon, that shots wear off, before the round's own factor.
#[derive(Clone, Copy, Debug, Definition, PartialEq)]
pub struct WeaponWear {
  /// By the first shot of a pull.
  #[field(min = 0, max = 1)]
  pub first_shot: f32,
  /// By each shot after it; without it, as the first.
  #[field(min = 0, max = 1)]
  pub next_shot: Option<f32>,
}

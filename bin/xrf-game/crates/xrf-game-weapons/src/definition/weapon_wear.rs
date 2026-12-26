use xrf_game_definition::Definition;

/// Condition lost by shots, before the factor of the round. A new weapon has a condition of 1.
#[derive(Clone, Copy, Debug, Definition, PartialEq)]
pub struct WeaponWear {
  /// Loss from the first shot of a pull.
  #[field(min = 0, max = 1)]
  pub first_shot: f32,
  /// Loss from each later shot of a pull. Defaults to `first_shot`.
  #[field(min = 0, max = 1)]
  pub next_shot: Option<f32>,
}

use xrf_game_definition::Definition;

/// Time a quest must end in, whatever state it is in.
///
/// One of `after` and `after_game` is that time. Both count from the quest's start and go on as it moves between
/// states.
#[derive(Debug, Definition)]
pub struct DeadlineDefinition {
  /// Real seconds of play from the start of the quest.
  #[field(above = 0, unit = "seconds")]
  pub after: Option<f32>,
  /// Time from the start of the quest on the game's clock: `after_game = 86400` is a day of the game.
  #[field(above = 0, unit = "game seconds")]
  pub after_game: Option<f32>,
  /// Ending it leads to: `failed`, `cancelled` or `done`. What else the same tick takes goes first.
  pub to: String,
}

use xrf_collections::BTreeMap;

use crate::difficulty::difficulty_choice::DifficultyChoice;
use crate::difficulty::difficulty_command::DifficultyCommand;
use crate::difficulty::difficulty_error::DifficultyError;
use crate::difficulty::difficulty_values::DifficultyValues;
use crate::state::game_state::GameState;

impl GameState {
  /// Changes one difficulty of the game as `command` says.
  ///
  /// # Errors
  ///
  /// Returns an error, with nothing changed, for a difficulty, a preset or a value that the game's definitions do not
  /// take.
  pub(crate) fn change_difficulty(&mut self, command: DifficultyCommand) -> Result<(), DifficultyError> {
    let choices: BTreeMap<String, DifficultyChoice> = self
      .static_data
      .difficulties
      .change(&self.rules.difficulties, command)?;
    let values: DifficultyValues = self.static_data.join_difficulties(&choices)?;

    self.rules.difficulties = choices;
    self.difficulty = values;

    Ok(())
  }
}

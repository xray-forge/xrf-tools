use std::convert::Infallible;

use xrf_error::XrfResult;

use crate::record::game_recorded_level::GameRecordedLevel;
use crate::state::game_command::GameCommand;
use crate::state::level::game_level_entry::GameLevelEntry;

/// Command as a recording keeps it: a level replacement by its level's name, which a replay builds again.
pub(crate) type GameRecordedCommand = GameCommand<GameRecordedLevel>;

impl GameRecordedCommand {
  /// Creates the recorded form of `command`.
  pub fn of(command: &GameCommand) -> Self {
    let Ok(recorded) = command.borrow_level().try_map_level(|entry| {
      Ok::<_, Infallible>(GameRecordedLevel {
        level: entry.level.name.clone(),
      })
    });

    recorded
  }

  /// Converts the recorded command back into the game command, building a level entered with `load`.
  ///
  /// # Errors
  ///
  /// Returns `load`'s error for a level that does not build.
  pub fn into_command(self, load: &mut impl FnMut(&str) -> XrfResult<GameLevelEntry>) -> XrfResult<GameCommand> {
    self.try_map_level(|recorded| load(&recorded.level).map(Box::new))
  }
}

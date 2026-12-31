use xrf_error::XrfResult;
use xrf_game_config::ConfigSource;
use xrf_game_state::{GameDefinitions, TimeToKillRequest, TimeToKillTable};
use xrf_sound_definition::SoundDefinitions;

use crate::host::game_configs::GameConfigs;
use crate::host::game_definition_files::GameDefinitionFiles;
use crate::host::game_file_system::GameFileSystem;

/// Reader of the time to kill from a tree's definition files, with no game.
pub struct GameTimeToKill;

impl GameTimeToKill {
  /// Weighs what `request` asks for by the definitions of `files`.
  ///
  /// # Errors
  ///
  /// Returns an error for configs that do not resolve, for definitions that no game starts with, and as
  /// [`TimeToKillTable::read`] does.
  pub fn read(files: &GameFileSystem, request: &TimeToKillRequest) -> XrfResult<TimeToKillTable> {
    let configs: GameConfigs = files.open_configs()?;
    let sounds: SoundDefinitions = GameDefinitionFiles::read_sounds(files)?.into_definitions()?;
    let definitions: GameDefinitions =
      GameDefinitionFiles::<GameDefinitions>::read(files, Some(configs.get_system()), &sounds)?.into_definitions()?;

    TimeToKillTable::read(&definitions, &configs, request)
  }
}

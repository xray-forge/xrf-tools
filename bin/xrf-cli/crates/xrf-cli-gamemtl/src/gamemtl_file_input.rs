use clap::ArgMatches;
use xray_gamemtl::GameMtlFile;
use xrf_cli_core::arguments::InputArgument;
use xrf_cli_core::command::CommandInput;
use xrf_error::XrfResult;

/// Input of the commands that read one game material library, `gamemtl.xr`.
pub(crate) struct GameMtlFileInput;

impl GameMtlFileInput {
  /// Returns the input shared by those commands.
  pub(crate) fn input() -> CommandInput {
    CommandInput::path("Path to the game material library, gamemtl.xr")
  }

  /// Reads the game material library a command names.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read or is not a game material library the engine loads.
  pub(crate) fn open(matches: &ArgMatches) -> XrfResult<GameMtlFile> {
    GameMtlFile::read_from_path(InputArgument::of(matches))
  }
}

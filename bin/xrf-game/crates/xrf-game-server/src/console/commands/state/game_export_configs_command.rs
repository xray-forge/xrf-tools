use std::path::PathBuf;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use xrf_error::XrfResult;
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply, Pending};
use xrf_game_state::GameStaticData;
use xrf_text::ValueRows;

use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// What `export_configs` takes: where the values are written.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameExportConfigsArguments {
  /// The text file to write, replacing one there
  #[argument(rest)]
  pub(crate) file: String,
}

/// `export_configs <file>`: writes every value the running game read from its tree's configs and definitions, a line
/// each by its path, sorted. Two builds' files of one tree differ in exactly the values a change of a reader moved. A
/// developer's check, so a development run's.
pub(crate) struct GameExportConfigsCommand;

impl GameExportConfigsCommand {
  /// Writes the values of `data` to `file`, answering how many.
  fn write(file: &PathBuf, data: &GameStaticData) -> ConsoleAnswer {
    let written: XrfResult<usize> = ValueRows::list(data).and_then(|values| {
      xrf_fs::write(file, values.join("\n") + "\n")?;

      Ok(values.len())
    });

    match written {
      Ok(count) => ConsoleAnswer::succeed(vec![format!("Wrote {count} values to {}", file.display())]),
      Err(error) => ConsoleAnswer::fail(format!("The values were not written to {}: {error}", file.display())),
    }
  }
}

impl CommandDeclaration for GameExportConfigsCommand {
  const NAME: &'static str = "export_configs";
  const ABOUT: &'static str = "writes every value the game read from its tree's configs and definitions to a text \
    file, a line each, sorted: compare two builds' files to see what a change of a reader moved";

  type Availability = Development;
  type Arguments = GameExportConfigsArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameExportConfigsCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameExportConfigsArguments) -> ConsoleReply {
    let Some(game) = line.get_loop() else {
      return ConsoleReply::Now(ConsoleAnswer::fail(GameServerLine::NO_GAME));
    };
    let file: PathBuf = PathBuf::from(arguments.file);

    // Shared, never written by a step: the loop hands it over at once and the text is made off its thread.
    ConsoleReply::Later(Pending::new(
      game.snapshot(|stepper| Arc::clone(&stepper.get_state().static_data)),
      move |data: Arc<GameStaticData>| Self::write(&file, &data),
      ConsoleReply::LOST,
    ))
  }
}

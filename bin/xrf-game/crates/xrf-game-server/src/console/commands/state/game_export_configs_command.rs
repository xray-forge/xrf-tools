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

/// Arguments of `export_configs`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameExportConfigsArguments {
  /// Text file to write; an existing file is replaced
  #[argument(rest)]
  pub(crate) file: String,
}

/// `export_configs <file>`: writes every value the running game read from its configs and definitions, one per line,
/// sorted by path. The files of two builds on one tree differ only in the values a code change affected. Development
/// runs only.
pub(crate) struct GameExportConfigsCommand;

impl GameExportConfigsCommand {
  /// Writes the values of `data` to `file` and answers with their count.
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
  const ABOUT: &'static str = "writes every value the game read from the tree's configs and definitions to a text \
    file, one on each line, sorted. Compare the files of two builds to see what a change to a reader affects";

  type Availability = Development;
  type Arguments = GameExportConfigsArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameExportConfigsCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameExportConfigsArguments) -> ConsoleReply {
    let Some(game) = line.get_loop() else {
      return ConsoleReply::Now(ConsoleAnswer::fail(GameServerLine::NO_GAME));
    };
    let file: PathBuf = PathBuf::from(arguments.file);

    // No step writes the shared data, so the loop returns it at once and the text is built off its thread.
    ConsoleReply::Later(Pending::new(
      game.snapshot(|stepper| Arc::clone(&stepper.get_state().static_data)),
      move |data: Arc<GameStaticData>| Self::write(&file, &data),
      ConsoleReply::LOST,
    ))
  }
}

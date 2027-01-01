use std::io::{self, Write};

use xrf_error::XrfResult;
use xrf_game_server::{GameFileSystem, GameTimeToKill};
use xrf_game_state::{TimeToKillRequest, TimeToKillTable};
use xrf_job::ExecutionRequest;
use xrf_terminal::StandardStream;

use crate::launch::game_tree_options::GameTreeOptions;
use crate::run::game_exit::GameExit;

/// Shots and seconds that a tree's guns take to kill, with no game (`time-to-kill`).
pub(crate) struct GameRunTimeToKill;

impl GameRunTimeToKill {
  /// Weighs what `request` asks for by the definitions of `tree`, and prints only the report on standard output, as
  /// JSON when `is_json`.
  ///
  /// # Errors
  ///
  /// Returns an error for a tree that does not mount, as [`GameTimeToKill::read`] does, and for an output that cannot
  /// be written.
  pub(crate) fn run(tree: &GameTreeOptions, request: &TimeToKillRequest, is_json: bool) -> XrfResult<GameExit> {
    let files: GameFileSystem = GameFileSystem::mount(&tree.read_root()?)?;
    let table: TimeToKillTable = ExecutionRequest::Auto
      .resolve()
      .build_pool()?
      .install(|| GameTimeToKill::read(&files, request))?;

    Self::write_report(&table, &mut StandardStream::stdout(), is_json)?;

    Ok(GameExit::new(GameExit::SUCCESS_CODE, "the time to kill is written"))
  }

  /// Writes `table` to `output`, as JSON when `is_json`, else as text.
  ///
  /// # Errors
  ///
  /// Returns an error when the output cannot be written.
  pub(crate) fn write_report(table: &TimeToKillTable, output: &mut impl Write, is_json: bool) -> io::Result<()> {
    if is_json {
      serde_json::to_writer_pretty(&mut *output, table)?;

      writeln!(output)
    } else {
      writeln!(output, "{}", table.describe())
    }
  }
}

use std::time::{Duration, Instant};

use xrf_error::{XrfError, XrfResult};
use xrf_game_config::ConfigFile;
use xrf_game_definition::{DefinitionIssue, DefinitionIssues, DefinitionLoader};
use xrf_game_state::GameDefinitions;
use xrf_report::Severity;

use crate::host::game_file_system::GameFileSystem;

/// Definition files of a tree as read, with their issues.
#[derive(Debug)]
pub(crate) struct GameDefinitionFiles {
  /// Definitions as read. A game may take them only through [`Self::into_definitions`].
  pub(crate) definitions: GameDefinitions,
  pub(crate) issues: DefinitionIssues,
  /// Duration of the read.
  pub(crate) elapsed: Duration,
}

impl GameDefinitionFiles {
  /// Reads the definitions of `files` for the sections of `system`, the tree's `system.ltx`; `None` when it does not
  /// resolve.
  ///
  /// # Errors
  ///
  /// Returns an error when a file cannot be read.
  pub(crate) fn read(files: &GameFileSystem, system: Option<&ConfigFile>) -> XrfResult<Self> {
    let started: Instant = Instant::now();
    let mut loader: DefinitionLoader =
      DefinitionLoader::new(GameDefinitions::list_kinds(), &[files.read_definitions()?]);
    let definitions: GameDefinitions = GameDefinitions::read(&mut loader, system);

    Ok(Self {
      definitions,
      issues: loader.finish(),
      elapsed: started.elapsed(),
    })
  }

  /// Returns the definitions for a game, and logs the warnings.
  ///
  /// # Errors
  ///
  /// Returns an error naming every failure with its file and line.
  pub(crate) fn into_definitions(self) -> XrfResult<GameDefinitions> {
    let (failures, warnings): (Vec<&DefinitionIssue>, Vec<&DefinitionIssue>) = self
      .issues
      .iter()
      .partition(|issue| issue.severity == Severity::Failure);

    for warning in warnings {
      log::warn!("Definitions: {warning}");
    }

    if failures.is_empty() {
      return Ok(self.definitions);
    }

    let lines: Vec<String> = failures.iter().map(ToString::to_string).collect();

    Err(XrfError::invalid(format!(
      "the definition files do not load:\n{}",
      lines.join("\n")
    )))
  }
}

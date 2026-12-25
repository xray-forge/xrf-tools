use std::time::{Duration, Instant};

use xrf_error::{XrfError, XrfResult};
use xrf_game_config::ConfigFile;
use xrf_game_definition::{DefinitionIssue, DefinitionIssues, DefinitionLoader};
use xrf_game_state::GameDefinitions;
use xrf_report::Severity;

use crate::host::game_file_system::GameFileSystem;

/// A tree's definition files as read, with everything wrong or odd in them: a check reports the issues, a game's start
/// takes the definitions.
#[derive(Debug)]
pub(crate) struct GameDefinitionFiles {
  /// What read. A game may take it only through [`Self::into_definitions`].
  pub(crate) definitions: GameDefinitions,
  pub(crate) issues: DefinitionIssues,
  /// How long the read took.
  pub(crate) elapsed: Duration,
}

impl GameDefinitionFiles {
  /// Reads the definitions of `files` and checks them against `system`, the tree's resolved `system.ltx`; `None` where
  /// it does not resolve, which leaves that check out.
  ///
  /// # Errors
  ///
  /// Returns an error when a file cannot be read.
  pub(crate) fn read(files: &GameFileSystem, system: Option<&ConfigFile>) -> XrfResult<Self> {
    let started: Instant = Instant::now();
    let mut loader: DefinitionLoader = DefinitionLoader::new(&[files.read_definitions()?]);
    let definitions: GameDefinitions = GameDefinitions::read(&mut loader);

    if let Some(system) = system {
      definitions.check(system, &mut loader);
    }

    Ok(Self {
      definitions,
      issues: loader.finish(),
      elapsed: started.elapsed(),
    })
  }

  /// Returns the definitions for a game, logging what is odd in them and passes.
  ///
  /// # Errors
  ///
  /// Returns an error naming every failure with its file and line: a game never plays on around a definition that is
  /// wrong.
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

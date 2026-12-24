use xrf_error::{XrfError, XrfResult};
use xrf_game_definition::{DefinitionIssue, DefinitionIssues, DefinitionLoader};
use xrf_report::Severity;

use crate::host::game_file_system::GameFileSystem;

/// The tree's definition files, loaded one way for a game's start and for a check with no game.
pub(crate) struct GameDefinitions;

impl GameDefinitions {
  /// Loads the definitions of `files` for a game, logging what is odd in them and passes.
  ///
  /// # Errors
  ///
  /// Returns an error naming every failure with its file and line: a game never plays on around a definition that is
  /// wrong. Returns the tree's own error when a file cannot be read.
  pub(crate) fn load(files: &GameFileSystem) -> XrfResult {
    let issues: DefinitionIssues = Self::check(files)?;
    let (failures, warnings): (Vec<&DefinitionIssue>, Vec<&DefinitionIssue>) =
      issues.iter().partition(|issue| issue.severity == Severity::Failure);

    for warning in warnings {
      log::warn!("Definitions: {warning}");
    }

    if failures.is_empty() {
      return Ok(());
    }

    let lines: Vec<String> = failures.iter().map(ToString::to_string).collect();

    Err(XrfError::invalid(format!(
      "the definition files do not load:\n{}",
      lines.join("\n")
    )))
  }

  /// Loads the definitions of `files` for their issues alone. Each kind is read here by the type its system declares;
  /// no system declares one yet, so every definition is told as read by nothing.
  ///
  /// # Errors
  ///
  /// Returns an error when a file cannot be read.
  pub(crate) fn check(files: &GameFileSystem) -> XrfResult<DefinitionIssues> {
    Ok(DefinitionLoader::new(&[files.read_definitions()?]).finish())
  }
}

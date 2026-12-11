use std::fmt::Display;

use xrf_asset_pipeline::AssetRefusal;
use xrf_cli_core::command::{CommandError, CommandResult};
use xrf_cli_core::terminal::SourceReachability;
use xrf_output::OutputOptions;

/// Prints the files a run leaves somebody to look at, each kind of them under what it means.
pub(crate) struct FindingsPrinter;

impl FindingsPrinter {
  /// The most files of one kind printed before the rest are counted: the report names them all.
  const PRINT_LIMIT: usize = SourceReachability::PRINT_LIMIT;

  /// Prints `files` under `what` they are, or nothing where there are none.
  pub(crate) fn print<T: Display>(output: &OutputOptions, what: &str, files: &[T]) {
    if files.is_empty() {
      return;
    }

    xrf_output::failure!(output, "{} file(s) {what}:", files.len());

    for file in files.iter().take(Self::PRINT_LIMIT) {
      xrf_output::failure!(output, "  {file}");
    }

    if files.len() > Self::PRINT_LIMIT {
      xrf_output::failure!(output, "  ... {} more not printed", files.len() - Self::PRINT_LIMIT);
    }
  }

  /// The outcome of a run that left `findings` files to look at.
  ///
  /// # Errors
  ///
  /// Returns a check failure counting them, where there are any.
  pub(crate) fn conclude(findings: usize) -> CommandResult {
    match findings {
      0 => Ok(()),
      findings => Err(CommandError::new_check_failed(findings)),
    }
  }

  pub(crate) fn print_refusals(output: &OutputOptions, refused: &[AssetRefusal]) {
    Self::print(output, "refused", refused);
  }
}

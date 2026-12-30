use std::fmt::Display;

use xray_asset_pipeline::AssetRefusal;
use xrf_cli_core::command::{CommandError, CommandResult};
use xrf_cli_core::terminal::SourceReachability;
use xrf_output::OutputOptions;

/// Printer of the files a run leaves for review, grouped by kind.
pub(crate) struct FindingsPrinter;

impl FindingsPrinter {
  /// Number of files of one kind printed before the rest are counted; the report names them all.
  const PRINT_LIMIT: usize = SourceReachability::PRINT_LIMIT;

  /// Prints `files` under the heading `what`, or nothing when there are none.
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

  /// Returns the outcome of a run that left `findings` files for review.
  ///
  /// # Errors
  ///
  /// Returns a check failure with their count when there are any.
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

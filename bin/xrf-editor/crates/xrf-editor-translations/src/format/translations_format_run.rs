use std::path::PathBuf;
use std::str::FromStr;

use xrf_editor_core::TauriResult;
use xrf_job::JobHandle;
use xrf_text::LineEndings;
use xrf_translation::{TranslationFormatOptions, TranslationFormatResult, TranslationFormatter};

/// Normalizes the JSON translation sources under a directory, or checks that they are normalized.
pub struct TranslationsFormatRun;

impl TranslationsFormatRun {
  /// Rewrites every source under `directory` that is not normalized; `line_endings` of `None` keeps each file's own.
  ///
  /// # Errors
  ///
  /// Returns an error when the line endings are unknown or the walk fails.
  pub fn format(
    job: JobHandle,
    directory: PathBuf,
    line_endings: Option<String>,
  ) -> TauriResult<TranslationFormatResult> {
    TranslationFormatter::format_opt(&[directory], Self::parse_options(job, line_endings)?).map_err(String::from)
  }

  /// Reports which sources under `directory` are not normalized, writing nothing.
  ///
  /// # Errors
  ///
  /// Returns an error as [`Self::format`] does.
  pub fn check(
    job: JobHandle,
    directory: PathBuf,
    line_endings: Option<String>,
  ) -> TauriResult<TranslationFormatResult> {
    TranslationFormatter::check_format_opt(&[directory], Self::parse_options(job, line_endings)?).map_err(String::from)
  }

  fn parse_options(job: JobHandle, line_endings: Option<String>) -> TauriResult<TranslationFormatOptions> {
    let line_endings: Option<LineEndings> = line_endings.as_deref().map(LineEndings::from_str).transpose()?;

    Ok(
      TranslationFormatOptions::default()
        .with_job(job)
        .with_line_endings(line_endings),
    )
  }
}

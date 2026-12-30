use xrf_job::JobHandle;
use xrf_text::LineEndings;

use crate::project::events::translation_listener::TranslationListener;

/// Reporting, cancellation and line endings of one format run.
///
/// The caller passes the paths separately, and chooses between writing and checking by calling
/// [`TranslationFormatter::format_opt`] or [`TranslationFormatter::check_format_opt`].
///
/// [`TranslationFormatter::format_opt`]: crate::TranslationFormatter::format_opt
/// [`TranslationFormatter::check_format_opt`]: crate::TranslationFormatter::check_format_opt
#[derive(Default)]
pub struct TranslationFormatOptions {
  /// Job that receives progress and can cancel the run.
  pub job: JobHandle,
  /// Listener that receives the run's events, if any.
  pub listener: Option<TranslationListener>,
  /// Line endings to write, or `None` to keep each file's own.
  ///
  /// A check reports a file with other line endings than these. Without a choice it ignores line endings, which are
  /// then left to `.gitattributes`.
  pub line_endings: Option<LineEndings>,
}

impl TranslationFormatOptions {
  /// Sets the job that receives progress and can cancel the run.
  #[must_use]
  pub fn with_job(mut self, job: JobHandle) -> Self {
    self.job = job;
    self
  }

  /// Sets the line endings to write and check, or `None` to keep each file's own.
  #[must_use]
  pub fn with_line_endings(mut self, line_endings: Option<LineEndings>) -> Self {
    self.line_endings = line_endings;
    self
  }

  /// Sets the listener that receives the run's events, or none.
  #[must_use]
  pub fn with_listener(mut self, listener: Option<TranslationListener>) -> Self {
    self.listener = listener;
    self
  }
}

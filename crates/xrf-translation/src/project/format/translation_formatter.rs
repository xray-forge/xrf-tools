use std::path::{Path, PathBuf};

use xrf_error::XrfResult;
use xrf_fs::format_path;
use xrf_job::{JobOutcome, JobScope};

use crate::json::translation_json_canon::TranslationJsonCanon;
use crate::json::translation_json_reader::TranslationJsonReader;
use crate::json::translation_json_render::TranslationJsonRender;
use crate::project::events::translation_emitter::TranslationEmitter;
use crate::project::events::translation_event::TranslationEvent;
use crate::project::format::translation_format_options::TranslationFormatOptions;
use crate::project::format::translation_format_result::TranslationFormatResult;
use crate::project::format::translation_source_selection::TranslationSourceSelection;
use crate::text::translation_json::TranslationJson;

/// Formatter of multi-language JSON translation sources.
pub struct TranslationFormatter;

impl TranslationFormatter {
  /// Job phase of a format run.
  pub const PHASE: &str = "format";

  /// Rewrites every source under `paths` that is not canonical, with default options.
  ///
  /// # Errors
  ///
  /// Returns an error whenever [`Self::format_opt`] does.
  pub fn format(paths: &[PathBuf]) -> XrfResult<TranslationFormatResult> {
    Self::format_opt(paths, TranslationFormatOptions::default())
  }

  /// Reports the sources under `paths` that are not canonical, with default options.
  ///
  /// # Errors
  ///
  /// Returns an error whenever [`Self::check_format_opt`] does.
  pub fn check_format(paths: &[PathBuf]) -> XrfResult<TranslationFormatResult> {
    Self::check_format_opt(paths, TranslationFormatOptions::default())
  }

  /// Rewrites every source under `paths` that is not canonical.
  ///
  /// A canonical source is not written, so its modification time stays. Each rewrite replaces the whole file through a
  /// staged write, so a failed or cancelled run leaves no file half-written.
  ///
  /// # Errors
  ///
  /// Returns an error when a path does not exist, the paths select nothing, or a source cannot be read or replaced.
  pub fn format_opt(paths: &[PathBuf], options: TranslationFormatOptions) -> XrfResult<TranslationFormatResult> {
    Self::run(paths, &options, false)
  }

  /// Reports the sources under `paths` that are not canonical, by the comparison [`Self::format_opt`] makes and without
  /// writing.
  ///
  /// # Errors
  ///
  /// Returns an error when a path does not exist, the paths select nothing, or a source cannot be read.
  pub fn check_format_opt(paths: &[PathBuf], options: TranslationFormatOptions) -> XrfResult<TranslationFormatResult> {
    Self::run(paths, &options, true)
  }

  /// Formats the sources under `paths`, or only checks them when `is_check`.
  fn run(paths: &[PathBuf], options: &TranslationFormatOptions, is_check: bool) -> XrfResult<TranslationFormatResult> {
    let mut result: TranslationFormatResult = TranslationFormatResult::new();

    // Selected inside the measured time, because walking a large tree is part of the wait.
    let files: Vec<PathBuf> = TranslationSourceSelection::select(paths)?;

    result.startup_duration = options.job.elapsed();

    TranslationEmitter::of(options.listener.as_ref()).emit(TranslationEvent::FormatStarted {
      files: files.len(),
      is_check,
    });

    let formatting: JobScope = options.job.enter(Self::PHASE, Some(files.len() as u64));

    for file in &files {
      // Never inside a file. The outcome tells that a cancelled check covers only part of the files.
      if options.job.is_cancelled() {
        result.outcome = JobOutcome::Cancelled;

        break;
      }

      // Files run one after another, so the detail names the one being formatted.
      options.job.set_detail(Some(format_path(file).to_string()));

      Self::format_source(file, options, is_check, &mut result)?;

      formatting.advance();
    }

    options.job.set_detail(None);

    result.duration = options.job.elapsed();

    Ok(result)
  }

  /// Checks one source, and rewrites it unless this is a check.
  fn format_source(
    path: &Path,
    options: &TranslationFormatOptions,
    is_check: bool,
    result: &mut TranslationFormatResult,
  ) -> XrfResult {
    let mut parsed: TranslationJson = TranslationJsonReader::read(path)?;

    TranslationJsonCanon::sort(&mut parsed);

    let render: TranslationJsonRender = TranslationJsonRender::render(path, &parsed, options.line_endings)?;
    let is_changed: bool = render.is_changed();

    result.record(path.to_path_buf(), is_changed);

    // Written before the event, so a failed write is never reported as done.
    if is_changed && !is_check {
      render.write(path)?;
    }

    TranslationEmitter::of(options.listener.as_ref()).emit(TranslationEvent::SourceFormatted {
      path,
      is_changed,
      is_check,
    });

    Ok(())
  }
}

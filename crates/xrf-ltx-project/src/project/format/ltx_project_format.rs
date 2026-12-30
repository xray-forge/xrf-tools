use std::path::PathBuf;

use xrf_error::XrfResult;
use xrf_fs::format_path;
use xrf_job::{JobOutcome, JobScope};
use xrf_ltx::Ltx;
use xrf_text::XrayEncoding;
use xrf_vfs::{XrayLogicalPath, XrayTransaction, require_writable_path};

use crate::project::format::ltx_format_failures::LtxFormatFailures;
use crate::project::{LtxFormatOptions, LtxProject, LtxProjectFormatResult};

impl LtxProject {
  /// Formats every project LTX file, rewriting the unformatted ones in one commit, so either all of them change or
  /// none.
  ///
  /// # Errors
  ///
  /// Returns an error for what [`Self::format_all_files_with`] refuses, or when the rewrite cannot be committed.
  pub fn format_all_files_opt(&self, options: LtxFormatOptions) -> XrfResult<LtxProjectFormatResult> {
    self.format_all_files_with(options, |rewrites| {
      let transaction: XrayTransaction = rewrites
        .into_iter()
        .fold(XrayTransaction::new(self.search()), |transaction, (file, bytes)| {
          transaction.with_file_write(file, bytes)
        });

      self.search().get_vfs().commit(&transaction).map(drop)
    })
  }

  /// Formats every project LTX file, passing the rewrites to `write` at once when there are any.
  ///
  /// Each rewrite is a file with its formatted bytes, for a caller that commits the run as its own change. A cancelled
  /// run passes what it formatted before it stopped.
  ///
  /// # Errors
  ///
  /// Returns an error, without calling `write`, when a config is archived or, naming each, when some cannot be read or
  /// do not parse; or the error `write` returns.
  pub fn format_all_files_with(
    &self,
    options: LtxFormatOptions,
    write: impl FnOnce(Vec<(PathBuf, Vec<u8>)>) -> XrfResult,
  ) -> XrfResult<LtxProjectFormatResult> {
    let files: Vec<PathBuf> = self.writable_files()?;
    let mut result: LtxProjectFormatResult = LtxProjectFormatResult::new();
    let mut failures: LtxFormatFailures = LtxFormatFailures::default();
    let mut rewrites: Vec<(PathBuf, Vec<u8>)> = Vec::new();

    result.startup_duration = options.job.elapsed();

    let formatting: JobScope = options
      .job
      .enter(LtxFormatOptions::PHASE_FORMAT, Some(files.len() as u64));

    for (logical_path, file) in self.ltx_files.iter().zip(files) {
      // Cancelled between files, never inside one.
      if options.job.is_cancelled() {
        result.outcome = JobOutcome::Cancelled;

        break;
      }

      options.job.set_detail(Some(format_path(&file).to_string()));

      let formatted: XrfResult<Option<Vec<u8>>> = self
        .read_counted_bytes(logical_path)
        .and_then(|bytes| Ltx::format_bytes(&bytes));

      if let Some(rewrite) = failures.take(&file, formatted) {
        result.record_checked(file.clone(), rewrite.is_none());
        rewrites.extend(rewrite.map(|bytes| (file, bytes)));
      }

      formatting.advance();
    }

    options.job.set_detail(None);
    failures.ensure_none()?;

    if !rewrites.is_empty() {
      write(rewrites)?;
    }

    result.duration = options.job.elapsed();

    Ok(result)
  }

  /// Checks every project LTX file, archived ones included, without rewriting any.
  ///
  /// The result names the loose path where there is one and the logical path otherwise.
  ///
  /// # Errors
  ///
  /// Returns an error that names every config which cannot be read or parsed.
  pub fn check_format_all_files_opt(&self, options: LtxFormatOptions) -> XrfResult<LtxProjectFormatResult> {
    let mut result: LtxProjectFormatResult = LtxProjectFormatResult::new();
    let mut failures: LtxFormatFailures = LtxFormatFailures::default();

    // Not `LtxFilesFormatter::check_format_opt`, which reads host files rather than the project's VFS.
    result.startup_duration = options.job.elapsed();

    let checking: JobScope = options
      .job
      .enter(LtxFormatOptions::PHASE_CHECK, Some(self.ltx_files.len() as u64));

    for logical_path in &self.ltx_files {
      // The outcome tells a partial result from a complete one.
      if options.job.is_cancelled() {
        result.outcome = JobOutcome::Cancelled;

        break;
      }

      let path: PathBuf = self.path_of(logical_path);

      if let Some(is_formatted) = failures.take(&path, self.is_config_formatted(logical_path)) {
        result.record_checked(path, is_formatted);
      }

      checking.advance();
    }

    failures.ensure_none()?;

    result.duration = options.job.elapsed();

    Ok(result)
  }

  /// Returns whether a config's authored bytes match its rendering, which comes from the document the project already
  /// holds.
  fn is_config_formatted(&self, logical_path: &XrayLogicalPath) -> XrfResult<bool> {
    let contents: Vec<u8> = self.read_counted_bytes(logical_path)?;

    Ok(XrayEncoding::WINDOWS_1251.decode(&contents)? == self.read_document(logical_path)?.to_formatted()?)
  }

  /// Returns the physical paths of all project files, in `ltx_files` order, refusing when one is archived.
  fn writable_files(&self) -> XrfResult<Vec<PathBuf>> {
    let mut writable: Vec<PathBuf> = Vec::with_capacity(self.ltx_files.len());

    for logical_path in &self.ltx_files {
      writable.push(require_writable_path(
        logical_path.as_str(),
        self.physical_path_of(logical_path),
      )?);
    }

    Ok(writable)
  }

  /// Formats every project LTX file with default options.
  pub fn format_all_files(&self) -> XrfResult<LtxProjectFormatResult> {
    self.format_all_files_opt(LtxFormatOptions::default())
  }

  /// Checks every project LTX file with default options.
  pub fn check_format_all_files(&self) -> XrfResult<LtxProjectFormatResult> {
    self.check_format_all_files_opt(LtxFormatOptions::default())
  }
}

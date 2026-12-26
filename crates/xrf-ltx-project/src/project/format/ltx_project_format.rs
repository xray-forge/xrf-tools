use std::path::PathBuf;

use xrf_error::XrfResult;
use xrf_fs::format_path;
use xrf_job::{JobOutcome, JobScope};
use xrf_ltx::Ltx;
use xrf_text::XrayEncoding;
use xrf_vfs::{XrayTransaction, require_writable_path};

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
  /// Returns an error, without calling `write`, when any config is archived, cannot be read or does not parse; or the
  /// error `write` returns.
  pub fn format_all_files_with(
    &self,
    options: LtxFormatOptions,
    write: impl FnOnce(Vec<(PathBuf, Vec<u8>)>) -> XrfResult,
  ) -> XrfResult<LtxProjectFormatResult> {
    let files: Vec<PathBuf> = self.writable_files()?;
    let mut result: LtxProjectFormatResult = LtxProjectFormatResult::new();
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

      let existing: String = XrayEncoding::WINDOWS_1251.decode(&self.read_counted_bytes(logical_path)?)?;
      let formatted: String = Ltx::format_from_str(&existing)?;

      if existing == formatted {
        result.valid_files += 1;
      } else {
        result.invalid_files += 1;
        result.to_format.push(file.clone());
        // Encoded back to the Windows-1251 it was read in.
        rewrites.push((file, XrayEncoding::WINDOWS_1251.encode(&formatted)?));
      }

      result.total_files += 1;
      formatting.advance();
    }

    options.job.set_detail(None);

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
  /// Returns an error when a config cannot be read or parsed.
  pub fn check_format_all_files_opt(&self, options: LtxFormatOptions) -> XrfResult<LtxProjectFormatResult> {
    let mut result: LtxProjectFormatResult = LtxProjectFormatResult::new();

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

      // Formatting is checked on the authored bytes, while the rendering comes from the document the project already
      // holds.
      let contents: Vec<u8> = self.read_counted_bytes(logical_path)?;
      let formatted: bool =
        XrayEncoding::WINDOWS_1251.decode(&contents)? == self.read_document(logical_path)?.to_formatted()?;

      result.record_checked(self.path_of(logical_path), formatted);
      checking.advance();
    }

    result.duration = options.job.elapsed();

    Ok(result)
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

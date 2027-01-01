use std::path::PathBuf;

use xrf_error::{XrfError, XrfResult};
use xrf_fs::{StagedFile, format_path, resolve_file_link};
use xrf_job::{JobOutcome, JobScope};
use xrf_ltx::Ltx;

use crate::project::format::ltx_format_failures::LtxFormatFailures;
use crate::project::{LtxFormatOptions, LtxProjectFormatResult};

/// Formatter of a list of LTX files on disk.
pub struct LtxFilesFormatter {}

impl LtxFilesFormatter {
  /// Formats the given LTX files, rewriting the ones that are not formatted yet once every one is read.
  ///
  /// # Errors
  ///
  /// Returns an error that names every file which cannot be read or parsed, with no file changed, or the error of a
  /// rewrite.
  pub fn format_opt(files: &[PathBuf], options: LtxFormatOptions) -> XrfResult<LtxProjectFormatResult> {
    let mut result: LtxProjectFormatResult = LtxProjectFormatResult::new();
    let mut failures: LtxFormatFailures = LtxFormatFailures::default();
    let mut rewrites: Vec<(&PathBuf, Vec<u8>)> = Vec::new();

    result.startup_duration = options.job.elapsed();

    let formatting: JobScope = options
      .job
      .enter(LtxFormatOptions::PHASE_FORMAT, Some(files.len() as u64));

    for file in files {
      // Cancelled between files, never inside one.
      if options.job.is_cancelled() {
        result.outcome = JobOutcome::Cancelled;

        break;
      }

      options.job.set_detail(Some(format_path(file).to_string()));

      let formatted: XrfResult<Option<Vec<u8>>> = xrf_fs::read(file)
        .map_err(XrfError::from)
        .and_then(|bytes| Ltx::format_bytes(&bytes));

      if let Some(rewrite) = failures.take(file, formatted) {
        result.record_checked(file.clone(), rewrite.is_none());
        rewrites.extend(rewrite.map(|bytes| (file, bytes)));
      }

      formatting.advance();
    }

    options.job.set_detail(None);
    failures.ensure_none()?;

    for (file, bytes) in rewrites {
      // Staged, so a failed write leaves the file unchanged.
      StagedFile::write(&resolve_file_link(file)?, &bytes)?;
    }

    result.duration = options.job.elapsed();

    Ok(result)
  }

  /// Checks the format of the given LTX files without rewriting any of them.
  ///
  /// # Errors
  ///
  /// Returns an error that names every file which cannot be read or parsed.
  pub fn check_format_opt(files: &[PathBuf], options: LtxFormatOptions) -> XrfResult<LtxProjectFormatResult> {
    let mut result: LtxProjectFormatResult = LtxProjectFormatResult::new();
    let mut failures: LtxFormatFailures = LtxFormatFailures::default();

    result.startup_duration = options.job.elapsed();

    let checking: JobScope = options
      .job
      .enter(LtxFormatOptions::PHASE_CHECK, Some(files.len() as u64));

    for file in files {
      // The outcome tells a partial result from a complete one.
      if options.job.is_cancelled() {
        result.outcome = JobOutcome::Cancelled;

        break;
      }

      let is_formatted: XrfResult<bool> = xrf_fs::read(file)
        .map_err(XrfError::from)
        .and_then(|bytes| Ltx::is_formatted(&bytes));

      if let Some(is_formatted) = failures.take(file, is_formatted) {
        result.record_checked(file.clone(), is_formatted);
      }

      checking.advance();
    }

    failures.ensure_none()?;

    result.duration = options.job.elapsed();

    Ok(result)
  }

  /// Formats the given LTX files with default options.
  pub fn format(files: &[PathBuf]) -> XrfResult<LtxProjectFormatResult> {
    Self::format_opt(files, LtxFormatOptions::default())
  }

  /// Checks the format of the given LTX files with default options.
  pub fn check_format(files: &[PathBuf]) -> XrfResult<LtxProjectFormatResult> {
    Self::check_format_opt(files, LtxFormatOptions::default())
  }
}

#[cfg(test)]
mod tests {
  use std::path::PathBuf;

  use xrf_error::XrfResult;
  use xrf_testing::GeneratedResources;

  use crate::project::{LtxFilesFormatter, LtxProjectFormatResult};

  fn create_root(name: &str) -> XrfResult<PathBuf> {
    Ok(GeneratedResources::create_dir(&format!("format/{name}"))?)
  }

  #[test]
  fn formats_only_provided_files() -> XrfResult {
    let root: PathBuf = create_root("provided")?;
    let first: PathBuf = root.join("first.ltx");
    let second: PathBuf = root.join("second.ltx");

    xrf_fs::write(&first, "[a]\nkey=value\n")?;
    xrf_fs::write(&second, "[b]\nkey=value\n")?;

    let result: LtxProjectFormatResult = LtxFilesFormatter::format(std::slice::from_ref(&first))?;

    assert_eq!(result.total_files, 1);
    assert_eq!(result.invalid_files, 1);
    assert_eq!(result.to_format, vec![first.clone()]);

    assert_eq!(xrf_fs::read_to_string(&first)?, "[a]\r\nkey = value\r\n");
    assert_eq!(xrf_fs::read_to_string(&second)?, "[b]\nkey=value\n");

    xrf_fs::remove_dir_all(root)?;

    Ok(())
  }

  #[cfg(unix)]
  #[test]
  fn formats_the_file_that_a_link_leads_to_and_keeps_the_link() -> XrfResult {
    let root: PathBuf = create_root("linked")?;
    let file: PathBuf = root.join("file.txt");
    let link: PathBuf = root.join("link.ltx");

    xrf_fs::write(&file, "[a]\nkey=value\n")?;
    std::os::unix::fs::symlink("file.txt", &link)?;

    LtxFilesFormatter::format(std::slice::from_ref(&link))?;

    assert!(xrf_fs::symlink_metadata(&link)?.is_symlink());
    assert_eq!(xrf_fs::read_to_string(&file)?, "[a]\r\nkey = value\r\n");

    Ok(())
  }

  #[test]
  fn reports_already_formatted_files_as_valid() -> XrfResult {
    let root: PathBuf = create_root("valid")?;
    let file: PathBuf = root.join("formatted.ltx");

    xrf_fs::write(&file, "[a]\r\nkey = value\r\n")?;

    let result: LtxProjectFormatResult = LtxFilesFormatter::format(&[file])?;

    assert_eq!(result.total_files, 1);
    assert_eq!(result.valid_files, 1);
    assert_eq!(result.invalid_files, 0);
    assert!(result.to_format.is_empty());

    xrf_fs::remove_dir_all(root)?;

    Ok(())
  }

  #[test]
  fn names_every_broken_file_and_changes_none() -> XrfResult {
    let root: PathBuf = create_root("broken")?;
    let files: Vec<PathBuf> = ["first.ltx", "second.ltx", "third.ltx"]
      .map(|name| root.join(name))
      .to_vec();

    xrf_fs::write(&files[0], "[a]\nkey=value\n")?;
    xrf_fs::write(&files[1], "[b\n")?;
    xrf_fs::write(&files[2], "[c]\nkey=value\n[d\n")?;

    for result in [
      LtxFilesFormatter::format(&files),
      LtxFilesFormatter::check_format(&files),
    ] {
      let error: String = result.expect_err("broken files to be refused").to_string();

      assert!(error.contains("2 file(s)"), "{error}");
      assert!(error.contains("second.ltx: Syntax error: 1:1"), "{error}");
      assert!(error.contains("third.ltx: Syntax error: 3:1"), "{error}");
      assert!(!error.contains("first.ltx"), "{error}");
    }

    assert_eq!(xrf_fs::read_to_string(&files[0])?, "[a]\nkey=value\n");

    xrf_fs::remove_dir_all(root)?;

    Ok(())
  }

  #[test]
  fn check_does_not_write_files() -> XrfResult {
    let root: PathBuf = create_root("check")?;
    let file: PathBuf = root.join("unformatted.ltx");

    xrf_fs::write(&file, "[a]\nkey=value\n")?;

    let result: LtxProjectFormatResult = LtxFilesFormatter::check_format(std::slice::from_ref(&file))?;

    assert_eq!(result.total_files, 1);
    assert_eq!(result.invalid_files, 1);
    assert_eq!(result.to_format, vec![file.clone()]);
    assert_eq!(xrf_fs::read_to_string(&file)?, "[a]\nkey=value\n");

    xrf_fs::remove_dir_all(root)?;

    Ok(())
  }

  #[test]
  fn formats_file_with_unresolvable_inherit_and_include() -> XrfResult {
    let root: PathBuf = create_root("standalone")?;
    let file: PathBuf = root.join("standalone.ltx");

    xrf_fs::write(
      &file,
      "#include \"missing\\absent.ltx\"\n[af_custom]:af_base\ncost=100\n",
    )?;

    let result: LtxProjectFormatResult = LtxFilesFormatter::format(std::slice::from_ref(&file))?;

    assert_eq!(result.total_files, 1);
    assert_eq!(
      xrf_fs::read_to_string(&file)?,
      "#include \"missing\\absent.ltx\"\r\n\r\n[af_custom]:af_base\r\ncost = 100\r\n"
    );

    xrf_fs::remove_dir_all(root)?;

    Ok(())
  }

  #[test]
  fn handles_empty_file_list() -> XrfResult {
    let result: LtxProjectFormatResult = LtxFilesFormatter::format(&[])?;

    assert_eq!(result.total_files, 0);
    assert_eq!(result.invalid_files, 0);
    assert!(result.to_format.is_empty());

    Ok(())
  }
}

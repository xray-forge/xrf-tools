use std::path::{Path, PathBuf};
use std::sync::Arc;

use xrf_collections::OrderedSet;
use xrf_error::XrfResult;
use xrf_fs::format_path;
use xrf_job::parallel::prelude::*;
use xrf_job::{JobOutcome, JobScope};
use xrf_ltx::{Ltx, LtxResolution};
use xrf_vfs::XrayLogicalPath;

use crate::finding::LtxFinding;
use crate::project::{
  LtxEntryVerification, LtxProject, LtxProjectVerifyResult, LtxVerifyEvent, LtxVerifyListener, LtxVerifyOptions,
};
use crate::schema::ltx_section_check::LtxSectionCheck;
use crate::schema::ltx_section_checker::LtxSectionChecker;
use crate::source::LtxVfsSource;

impl LtxProject {
  /// Verifies every entry point of the project: each must resolve, and its sections must follow their schemas. Every
  /// `#include` must also name a file that is no schema file, whichever entry point reads it.
  ///
  /// Entry points are verified in parallel on the pool installed around the caller. With a listener they go one after
  /// another, and it receives each field checked against a schema as [`LtxVerifyEvent::FieldChecked`].
  pub fn verify_entries_opt(&self, options: LtxVerifyOptions) -> XrfResult<LtxProjectVerifyResult> {
    let mut result: LtxProjectVerifyResult = LtxProjectVerifyResult {
      // Startup covers the work before this point: mounting, indexing and assembling the project.
      startup_duration: options.job.elapsed(),
      ..LtxProjectVerifyResult::default()
    };

    result
      .findings
      .extend(self.get_schemas().issues.iter().map(LtxFinding::from_schema_issue));

    let verifying: JobScope = options
      .job
      .enter(LtxVerifyOptions::PHASE_VERIFY, Some(self.ltx_file_entries.len() as u64));

    // First, since a section of a missing file is what later findings report as unknown.
    result.findings.extend(self.find_wrong_includes());

    let verify = |entry: &XrayLogicalPath| -> Option<LtxEntryVerification> {
      if options.job.is_cancelled() {
        return None;
      }

      let found: LtxEntryVerification = self.verify_entry(entry, options.listener.as_ref());

      verifying.advance();

      Some(found)
    };
    let verified: Vec<Option<LtxEntryVerification>> = if options.listener.is_some() {
      // One after another, since a listener prints the fields in the order of the entry points.
      self.ltx_file_entries.iter().map(verify).collect()
    } else {
      self
        .ltx_file_entries
        .par_iter()
        // A few entry points, `system.ltx` among them, take most of the time and may stand beside each other.
        .with_max_len(1)
        .map(verify)
        .collect()
    };

    for found in verified {
      match found {
        Some(found) => result.absorb(found),
        // The outcome tells a partial result from a complete one.
        None => result.outcome = JobOutcome::Cancelled,
      }
    }

    result.duration = options.job.elapsed();

    Ok(result)
  }

  /// Resolves and verifies one entry point, passing each field checked against a schema to `listener`.
  fn verify_entry(&self, entry: &XrayLogicalPath, listener: Option<&LtxVerifyListener>) -> LtxEntryVerification {
    let resolved: Arc<LtxResolution> = match self.read_resolution(entry) {
      Ok(resolved) => resolved,
      // One unreadable config must not end the run.
      Err(error) => {
        return LtxEntryVerification {
          findings: vec![LtxFinding::new_unreadable(entry.as_str(), error.to_string())],
          ..LtxEntryVerification::default()
        };
      }
    };

    match listener {
      Some(listener) => {
        let path: PathBuf = self.path_of(entry);

        self.verify_resolved_traced(entry, &resolved, &mut |entry, section, field| {
          listener(&LtxVerifyEvent::FieldChecked {
            entry,
            path: &path,
            section,
            field,
          });
        })
      }
      None => self.verify_resolved(entry, &resolved),
    }
  }

  /// Returns the finding with its paths as files on disk where they are loose, and logical where they are archived.
  pub fn with_reported_paths(&self, finding: &LtxFinding) -> LtxFinding {
    LtxFinding {
      entry: self.report_path(&finding.entry),
      file: finding.file.as_deref().map(|file| self.report_path(file)),
      ..finding.clone()
    }
  }

  /// Verifies one resolved entry point: its sections against their schemas, and the diagnostics of its dialect.
  ///
  /// [`Self::verify_entries_opt`] runs the same check for every entry point.
  pub fn verify_resolved(&self, entry: &XrayLogicalPath, resolution: &LtxResolution) -> LtxEntryVerification {
    self.verify_resolved_traced(entry, resolution, &mut |_, _, _| {})
  }

  /// Verifies as [`Self::verify_resolved`] does, calling `on_field_checked` for each field checked against a schema.
  fn verify_resolved_traced(
    &self,
    entry: &XrayLogicalPath,
    resolution: &LtxResolution,
    on_field_checked: &mut dyn FnMut(&XrayLogicalPath, &str, &str),
  ) -> LtxEntryVerification {
    let ltx: &Ltx = &resolution.ltx;
    let checker: LtxSectionChecker<'_> = LtxSectionChecker::new(&self.get_schemas().schemas, ltx);
    let mut found: LtxEntryVerification = LtxEntryVerification::default();

    for (name, section) in ltx {
      found.total_sections += 1;

      let Some(check): Option<LtxSectionCheck<'_>> = checker.check(name, section) else {
        found.skipped_sections += 1;

        continue;
      };

      found.checked_sections += 1;
      found.checked_fields += check.checked_fields.len();

      for field in check.checked_fields {
        on_field_checked(entry, name, field);
      }

      if check.issues.is_empty() {
        found.valid_sections += 1;
      } else {
        found.invalid_sections += 1;
      }

      // File that declares the section, reported beside the entry point.
      let declared_in: Option<&str> = section.get_origin();

      found.findings.extend(check.issues.into_iter().map(|issue| {
        LtxFinding::new_schema(
          entry.as_str(),
          declared_in.map(String::from),
          name,
          issue.field.as_deref(),
          issue.message,
        )
      }));
    }

    // Each diagnostic is a statement the game loads and then silently ignores.
    for diagnostic in &resolution.diagnostics {
      let declared_in: Option<&str> = ltx
        .section(&diagnostic.section)
        .and_then(|section| section.get_origin());

      found
        .findings
        .push(LtxFinding::from_diagnostic(entry.as_str(), diagnostic, declared_in));
    }

    match self
      .get_dialect()
      .find_late_parents(entry.as_str(), &self.document_source())
    {
      Ok(late_parents) => found.findings.extend(
        late_parents
          .into_iter()
          .map(|late| LtxFinding::new_late_parent(entry.as_str(), late)),
      ),
      Err(error) => found
        .findings
        .push(LtxFinding::new_unreadable(entry.as_str(), error.to_string())),
    }

    found
  }

  /// Returns a finding for each `#include` in the project that names a missing file or reaches a schema file, in the
  /// order of the files.
  fn find_wrong_includes(&self) -> Vec<LtxFinding> {
    let source: LtxVfsSource<'_> = self.source();

    self
      .ltx_files
      .par_iter()
      // One in a schema file is an issue of that file.
      .filter(|file| !Self::is_schema_path(file))
      .flat_map_iter(|file| {
        let file: &str = file.as_str();
        // A config that cannot be read is reported when its entry resolves.
        let statements: OrderedSet<String> = source.read_included(file).unwrap_or_default().into_iter().collect();

        statements
          .into_iter()
          .filter_map(|statement| LtxFinding::find_include(&source, file, file, &statement))
          .collect::<Vec<LtxFinding>>()
      })
      .collect()
  }

  /// Returns the path to show for a logical one, unchanged when it is not a valid logical path.
  fn report_path(&self, logical: &str) -> String {
    match XrayLogicalPath::new(logical) {
      Ok(logical) => format_path(&self.path_of(&logical)).to_string(),
      Err(_) => String::from(logical),
    }
  }

  /// Verifies every entry point of the project with default options.
  pub fn verify_entries(&self) -> XrfResult<LtxProjectVerifyResult> {
    self.verify_entries_opt(Default::default())
  }

  /// Checks that a config on the filesystem resolves under standard rules, its includes and inheritance included.
  ///
  /// # Errors
  ///
  /// Returns the error that stops the resolution.
  pub fn verify_file<P: AsRef<Path>>(path: P) -> XrfResult<()> {
    Ltx::read_from_file_standard(path)?;

    Ok(())
  }
}

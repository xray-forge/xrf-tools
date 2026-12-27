use std::path::{Path, PathBuf};
use std::sync::Arc;

use xrf_collections::OrderedSet;
use xrf_error::XrfResult;
use xrf_fs::format_path;
use xrf_job::{JobOutcome, JobScope};
use xrf_ltx::{LTX_SCHEME_FIELD, LTX_SYMBOL_ANY, Ltx, LtxResolution};
use xrf_vfs::XrayLogicalPath;

use crate::finding::LtxFinding;
use crate::project::{LtxEntryVerification, LtxProject, LtxProjectVerifyResult, LtxVerifyEvent, LtxVerifyOptions};

impl LtxProject {
  /// Verifies every entry point of the project: each must resolve, and its sections must follow their schemes.
  ///
  /// Each field checked against a scheme goes to the options' listener as [`LtxVerifyEvent::FieldChecked`].
  pub fn verify_entries_opt(&self, options: LtxVerifyOptions) -> XrfResult<LtxProjectVerifyResult> {
    let mut result: LtxProjectVerifyResult = LtxProjectVerifyResult::new();

    // Startup covers the work before this point: mounting, indexing and assembling the project.
    result.startup_duration = options.job.elapsed();

    let verifying: JobScope = options
      .job
      .enter(LtxVerifyOptions::PHASE_VERIFY, Some(self.ltx_file_entries.len() as u64));

    for entry in &self.ltx_file_entries {
      // The outcome tells a partial result from a complete one.
      if options.job.is_cancelled() {
        result.outcome = JobOutcome::Cancelled;

        break;
      }

      verifying.advance();

      // Scheme files have no schemes of their own.
      if Self::is_ltx_scheme_path(entry) {
        continue;
      }
      result.total_files += 1;

      // One unreadable config must not end the run.
      let resolved: Arc<LtxResolution> = match self.read_resolution(entry) {
        Ok(resolved) => resolved,
        Err(error) => {
          result
            .findings
            .push(LtxFinding::new_unreadable(entry.as_str(), error.to_string()));

          continue;
        }
      };

      let verification: LtxEntryVerification = match &options.listener {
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
        None => self.verify_resolved_traced(entry, &resolved, &mut |_, _, _| {}),
      };

      result.absorb(verification);
    }

    result.duration = options.job.elapsed();

    Ok(result)
  }

  /// Returns the finding with its paths as files on disk where they are loose, and logical where they are archived.
  pub fn with_reported_paths(&self, finding: &LtxFinding) -> LtxFinding {
    LtxFinding {
      entry: self.report_path(&finding.entry),
      file: finding.file.as_deref().map(|file| self.report_path(file)),
      ..finding.clone()
    }
  }

  /// Verifies one resolved entry point: its sections against their schemes, and the diagnostics of its dialect.
  ///
  /// [`Self::verify_entries_opt`] runs the same check for every entry point.
  pub fn verify_resolved(&self, entry: &XrayLogicalPath, resolution: &LtxResolution) -> LtxEntryVerification {
    self.verify_resolved_traced(entry, resolution, &mut |_, _, _| {})
  }

  /// Verifies as [`Self::verify_resolved`] does, calling `on_field_checked` for each field checked against a scheme.
  fn verify_resolved_traced(
    &self,
    entry: &XrayLogicalPath,
    resolution: &LtxResolution,
    on_field_checked: &mut dyn FnMut(&XrayLogicalPath, &str, &str),
  ) -> LtxEntryVerification {
    let ltx: &Ltx = &resolution.ltx;
    let mut found: LtxEntryVerification = LtxEntryVerification::default();

    for (section_name, section) in ltx {
      found.total_sections += 1;

      // File that declares the section, reported beside the entry point.
      let declared_in: Option<&str> = section.get_origin();

      let Some(scheme_name) = section.get(LTX_SCHEME_FIELD) else {
        found.skipped_sections += 1;

        continue;
      };

      let mut section_has_error: bool = false;

      found.checked_sections += 1;

      if let Some(scheme_definition) = self.ltx_scheme_declarations.get(scheme_name) {
        let mut validated: OrderedSet<String> = Default::default();

        for (field_name, value) in section {
          validated.insert(field_name.into());

          // A `*` field in a scheme covers every field without its own definition.
          if let Some(field_definition) = scheme_definition
            .fields
            .get(field_name)
            .or_else(|| scheme_definition.fields.get(LTX_SYMBOL_ANY))
          {
            on_field_checked(entry, section_name, field_name);

            found.checked_fields += 1;

            if let Err(message) = field_definition.validate_value(ltx, value) {
              section_has_error = true;

              found.findings.push(LtxFinding::new_scheme(
                entry.as_str(),
                declared_in.map(String::from),
                section_name,
                Some(field_name),
                message,
              ));
            }
          } else if scheme_definition.is_strict {
            section_has_error = true;

            found.findings.push(LtxFinding::new_scheme(
              entry.as_str(),
              declared_in.map(String::from),
              section_name,
              Some(field_name),
              "Unexpected field, definition is required in strict mode",
            ));
          }
        }

        if scheme_definition.is_strict {
          for (field_name, definition) in &scheme_definition.fields {
            if !definition.is_optional && field_name != LTX_SYMBOL_ANY && !validated.contains(field_name) {
              section_has_error = true;

              found.findings.push(LtxFinding::new_scheme(
                entry.as_str(),
                declared_in.map(String::from),
                section_name,
                Some(field_name),
                "Required field was not provided",
              ));
            }
          }
        }
      } else {
        section_has_error = true;

        found.findings.push(LtxFinding::new_scheme(
          entry.as_str(),
          declared_in.map(String::from),
          section_name,
          None,
          format!("Required schema '{scheme_name}' definition is not found"),
        ));
      }

      if section_has_error {
        found.invalid_sections += 1;
      } else {
        found.valid_sections += 1;
      }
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

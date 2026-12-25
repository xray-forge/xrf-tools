use std::time::{Duration, Instant};

use xrf_error::{XrfError, XrfResult};
use xrf_game_config::{ConfigIssue, ConfigSource, Severity};
use xrf_game_state::GameConfigCheck;
use xrf_ltx::{LtxResolution, SYSTEM_LTX_LOGICAL_PATH};
use xrf_ltx_inspect::{LtxRootReader, LtxSourceLocation};
use xrf_ltx_project::LtxProject;
use xrf_report::{CheckId, CheckReport, Finding, Report, RuleId};
use xrf_vfs::XrayLogicalPath;

use crate::host::game_configs::GameConfigs;
use crate::host::game_definition_files::GameDefinitionFiles;
use crate::host::game_file_system::GameFileSystem;
use crate::validation::game_tree_visual_source::GameTreeVisualSource;

/// Checks a tree's configs with no game running: `system.ltx` resolved in the tree's dialect, then each kind of
/// definition read by the reader a new game reads it with, and the definition files loaded as a start loads them. Every
/// issue is a finding placed at the file and line that writes the value.
pub struct GameConfigsValidator;

impl GameConfigsValidator {
  /// The check that `system.ltx` resolves, which every other check reads.
  const RESOLVE_CHECK: &'static str = "configs";

  /// The check of the definition files.
  const DEFINITIONS_CHECK: &'static str = "definitions";

  /// Checks the configs of `files`. Configs that do not resolve are the report's one failure, as nothing after them can
  /// be read.
  ///
  /// # Errors
  ///
  /// Returns an error when the tree holds no `system.ltx`, or a file cannot be read from the disk.
  pub fn validate(files: &GameFileSystem) -> XrfResult<Report> {
    let started: Instant = Instant::now();

    if files.search()?.find(SYSTEM_LTX_LOGICAL_PATH)?.is_none() {
      return Err(XrfError::not_found(format!(
        "the tree holds no {SYSTEM_LTX_LOGICAL_PATH}"
      )));
    }

    let configs: GameConfigs = match files.open_configs() {
      Ok(configs) => configs,
      Err(error @ (XrfError::Syntax { .. } | XrfError::Invalid { .. } | XrfError::NotFound { .. })) => {
        let refusal: Finding = Finding::failure(Self::create_rule(Self::RESOLVE_CHECK)?, None, error.to_string());

        return Ok(Report::new(vec![
          Self::judge(Self::RESOLVE_CHECK, started.elapsed(), vec![refusal])?,
          Self::report_definitions(&GameDefinitionFiles::read(files, None)?)?,
        ]));
      }
      Err(error) => return Err(error),
    };
    let resolved: CheckReport = Self::judge(Self::RESOLVE_CHECK, started.elapsed(), Vec::new())?;
    let definitions: GameDefinitionFiles = GameDefinitionFiles::read(files, Some(configs.get_system()))?;
    let checks: Vec<GameConfigCheck> = GameConfigCheck::run_all(
      &configs,
      &GameTreeVisualSource::new(files.search()?),
      &definitions.definitions,
    );

    let mut reports: Vec<CheckReport> = vec![resolved];

    reports.extend(Self::report_checks(&configs, &checks)?);
    reports.push(Self::report_definitions(&definitions)?);

    Ok(Report::new(reports))
  }

  /// Reports the definition files as a start loads them. They stand apart from the configs, so either tells its issues
  /// whatever the other holds.
  fn report_definitions(definitions: &GameDefinitionFiles) -> XrfResult<CheckReport> {
    let rule: RuleId = Self::create_rule(Self::DEFINITIONS_CHECK)?;
    let findings: Vec<Finding> = definitions
      .issues
      .iter()
      .map(|issue| {
        let create = match issue.severity {
          Severity::Failure => Finding::failure,
          Severity::Warning => Finding::warning,
        };

        create(rule.clone(), Some(issue.location.to_string()), issue.describe())
      })
      .collect();

    Self::judge(Self::DEFINITIONS_CHECK, definitions.elapsed, findings)
  }

  /// Reports each of `checks` with its issues placed. `system.ltx` is resolved again, recording where each value comes
  /// from, only when there is an issue to place.
  fn report_checks(configs: &GameConfigs, checks: &[GameConfigCheck]) -> XrfResult<Vec<CheckReport>> {
    if checks.iter().all(|check| check.issues.is_empty()) {
      return checks
        .iter()
        .map(|check| Self::judge(check.name, check.elapsed, Vec::new()))
        .collect();
    }

    let project: &LtxProject = configs.get_project();
    let entry: XrayLogicalPath = project.system_ltx_path()?;
    let resolution: LtxResolution = project.resolve_explained(&entry)?;
    let source = project.document_source();
    let reader: LtxRootReader<'_> =
      LtxRootReader::new(entry.as_str(), project.get_dialect().get_name(), &resolution, &source);

    checks
      .iter()
      .map(|check| {
        let findings: Vec<Finding> = check
          .issues
          .iter()
          .map(|issue| {
            let location: Option<LtxSourceLocation> = match &issue.section {
              Some(section) if issue.file == configs.get_system().get_path() => {
                reader.find_location(section, issue.key.as_deref())?
              }
              _ => None,
            };

            Self::create_finding(check.name, issue, location)
          })
          .collect::<XrfResult<Vec<Finding>>>()?;

        Self::judge(check.name, check.elapsed, findings)
      })
      .collect()
  }

  /// Creates the finding of `issue` for the check `name`: its subject `file:line` where `location` is known, else the
  /// file the issue names.
  fn create_finding(name: &str, issue: &ConfigIssue, location: Option<LtxSourceLocation>) -> XrfResult<Finding> {
    let subject: String = location.map_or_else(
      || issue.file.clone(),
      |LtxSourceLocation { file, line }| format!("{file}:{line}"),
    );
    let place: String = match (&issue.section, &issue.key) {
      (Some(section), Some(key)) => format!("[{section}] {key}: "),
      (Some(section), None) => format!("[{section}]: "),
      (None, Some(key)) => format!("{key}: "),
      (None, None) => String::new(),
    };
    let message: String = format!("{place}{}", issue.message);
    let rule: RuleId = Self::create_rule(name)?;

    Ok(match issue.severity {
      Severity::Failure => Finding::failure(rule, Some(subject), message),
      Severity::Warning => Finding::warning(rule, Some(subject), message),
    })
  }

  /// Judges the check `name`, which took `elapsed`, by its `findings`.
  fn judge(name: &str, elapsed: Duration, findings: Vec<Finding>) -> XrfResult<CheckReport> {
    Ok(CheckReport::judge(CheckId::new(name)?, Some(elapsed), findings))
  }

  /// The one rule of the check `name`: that its configs read.
  fn create_rule(name: &str) -> XrfResult<RuleId> {
    Ok(RuleId::new(format!("{name}.read"))?)
  }
}

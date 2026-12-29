use std::time::{Duration, Instant};

use xrf_collections::BTreeSet;
use xrf_error::{XrfError, XrfResult};
use xrf_game_config::{ConfigIssue, ConfigSource, Severity};
use xrf_game_state::{GameConfigCheck, GameDefinitions, GamePlacements, GameSpawnStart};
use xrf_game_volumes::SpawnVolumes;
use xrf_game_xray_definition_import::XraySectionCheck;
use xrf_ltx::{LtxResolution, SYSTEM_LTX_LOGICAL_PATH};
use xrf_ltx_inspect::{LtxRootReader, LtxSourceLocation};
use xrf_ltx_project::LtxProject;
use xrf_report::{CheckId, CheckReport, Finding, Report, RuleId, Status};
use xrf_vfs::XrayLogicalPath;

use crate::host::game_configs::GameConfigs;
use crate::host::game_definition_files::GameDefinitionFiles;
use crate::host::game_file_system::GameFileSystem;
use crate::validation::game_tree_visual_source::GameTreeVisualSource;

/// Validator of a tree's configs without a running game. It resolves `system.ltx`, reads each kind of config with
/// the reader a new game uses, loads the definition files and tells what they leave out. Each issue is a finding at the
/// file and line of the value.
pub struct GameConfigsValidator;

impl GameConfigsValidator {
  /// Name of the check that `system.ltx` resolves, which every other check of the configs needs.
  const RESOLVE_CHECK: &'static str = "configs";

  /// Name of the check of the definition files.
  const DEFINITIONS_CHECK: &'static str = "definitions";

  /// Name of the check that definitions cover the sections of X-Ray's configs.
  const XRAY_SECTIONS_CHECK: &'static str = "xray sections";

  /// Name of the check of the volumes that definitions name.
  const VOLUMES_CHECK: &'static str = "volumes";

  /// Checks the configs of `files`. When `system.ltx` does not resolve, only the checks that need no config follow.
  ///
  /// # Errors
  ///
  /// Returns an error when the tree has no `system.ltx`, or a file cannot be read from the disk.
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
        let definitions: GameDefinitionFiles = GameDefinitionFiles::read(files, None)?;
        let refusal: Finding = Finding::failure(Self::create_rule(Self::RESOLVE_CHECK)?, None, error.to_string());

        return Ok(Report::new(vec![
          Self::judge(Self::RESOLVE_CHECK, started.elapsed(), vec![refusal])?,
          Self::report_definitions(&definitions)?,
          Self::report_volumes(files, &definitions.definitions, None)?,
        ]));
      }
      Err(error) => return Err(error),
    };
    let resolved: CheckReport = Self::judge(Self::RESOLVE_CHECK, started.elapsed(), Vec::new())?;
    let definitions: GameDefinitionFiles = GameDefinitionFiles::read(files, Some(configs.get_system()))?;
    let mut checks: Vec<GameConfigCheck> = GameConfigCheck::run_all(
      &configs,
      &GameTreeVisualSource::new(files.search()?),
      &definitions.definitions,
    );

    checks.push(GameConfigCheck::run(Self::XRAY_SECTIONS_CHECK, |issues| {
      XraySectionCheck::run(configs.get_system(), &definitions.definitions.entities, issues);
    }));

    let mut reports: Vec<CheckReport> = vec![resolved];

    reports.extend(Self::report_checks(&configs, &checks)?);
    reports.push(Self::report_definitions(&definitions)?);
    reports.push(Self::report_volumes(files, &definitions.definitions, Some(&configs))?);

    Ok(Report::new(reports))
  }

  /// Reports the definition files. They do not depend on the configs, so each reports its issues even when the other
  /// fails.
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

  /// Reports the volumes that rules and state machines name and no placement has, the placements and patrols of
  /// `definitions` on a level that a spawn lacks, and why a new game cannot start there. `configs` are `None` when they
  /// do not resolve, and then no game does. The check is skipped, with a warning, for a tree that has no spawn.
  ///
  /// The placements are of one world. So a spawn that no new game starts in is only warned of when it is of another.
  fn report_volumes(
    files: &GameFileSystem,
    definitions: &GameDefinitions,
    configs: Option<&GameConfigs>,
  ) -> XrfResult<CheckReport> {
    let started: Instant = Instant::now();
    let rule: RuleId = Self::create_rule(Self::VOLUMES_CHECK)?;
    let spawns: Vec<String> = files.list_spawns()?;
    let played: BTreeSet<String> = definitions.new_games.list_spawns();
    let is_only: bool = spawns.len() == 1;
    let mut findings: Vec<Finding> = Vec::new();

    if spawns.is_empty() {
      let left_out: Finding = Finding::warning(
        rule,
        None,
        "the tree has no spawn, so the volumes that rules and state machines name are not checked, nor placements",
      );

      return Ok(CheckReport::new(
        CheckId::new(Self::VOLUMES_CHECK)?,
        Status::Skipped,
        None,
        vec![left_out],
      ));
    }

    for name in spawns {
      let subject: Option<String> = Some(GameFileSystem::get_spawn_path(&name));

      match files.read_spawn(&name) {
        Ok(spawn) => {
          let GamePlacements {
            placements,
            parts,
            left_out,
            ..
          } = definitions.place(&spawn.graph);
          let volumes: SpawnVolumes = SpawnVolumes::of_placements(&placements, &parts.volumes);

          if let Some(configs) = configs
            && let Err(refusal) = GameSpawnStart::of_spawn(&name, spawn, definitions, configs)
          {
            if !is_only && !played.contains(&name) {
              findings.push(Finding::warning(rule.clone(), subject, refusal.to_string()));

              continue;
            }

            findings.push(Finding::failure(rule.clone(), subject.clone(), refusal.to_string()));
          }

          findings.extend(
            definitions
              .list_unknown_volumes(volumes.get_names())
              .into_iter()
              .chain(left_out)
              .map(|issue| Finding::warning(rule.clone(), subject.clone(), issue)),
          );
        }
        Err(error) => findings.push(Finding::failure(
          rule.clone(),
          subject,
          format!("does not read: {error}"),
        )),
      }
    }

    Self::judge(Self::VOLUMES_CHECK, started.elapsed(), findings)
  }

  /// Reports `checks` with the location of each issue. `system.ltx` is resolved again with the source of each value,
  /// but only when there is an issue.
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

  /// Creates the finding of `issue` for the check `name`. Its subject is `file:line` when `location` is known, else the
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

  /// Creates the report of the check `name` from its `findings` and `elapsed` time.
  fn judge(name: &str, elapsed: Duration, findings: Vec<Finding>) -> XrfResult<CheckReport> {
    Ok(CheckReport::judge(CheckId::new(name)?, Some(elapsed), findings))
  }

  /// Creates the only rule of the check `name`: its configs must read.
  fn create_rule(name: &str) -> XrfResult<RuleId> {
    Ok(RuleId::new(format!("{name}.read"))?)
  }
}

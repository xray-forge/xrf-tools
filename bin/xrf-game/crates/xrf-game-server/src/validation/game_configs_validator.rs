use std::time::{Duration, Instant};

use xrf_collections::BTreeMap;
use xrf_definition::{DefinitionIssue, DefinitionIssues};
use xrf_error::{XrfError, XrfResult};
use xrf_game_config::{ConfigIssue, ConfigSource, Severity};
use xrf_game_state::{GameConfigCheck, GameDefinitions, GameWorldStart, LevelContents};
use xrf_game_xray_definition_import::XraySectionCheck;
use xrf_ltx::{LtxResolution, SYSTEM_LTX_LOGICAL_PATH};
use xrf_ltx_inspect::{LtxRootReader, LtxSourceLocation};
use xrf_ltx_project::LtxProject;
use xrf_model_definition::ModelDefinitions;
use xrf_report::{CheckId, CheckReport, Finding, Report, RuleId, Status};
use xrf_sound_definition::SoundDefinitions;
use xrf_vfs::XrayLogicalPath;

use crate::host::game_configs::GameConfigs;
use crate::host::game_definition_files::GameDefinitionFiles;
use crate::host::game_file_system::GameFileSystem;
use crate::validation::game_model_check::GameModelCheck;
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

  /// Name of the check of the models that definitions name.
  const MODELS_CHECK: &'static str = "models";

  /// Name of the check that definitions cover the sections of X-Ray's configs.
  const XRAY_SECTIONS_CHECK: &'static str = "xray sections";

  /// Name of the check that the factions of X-Ray's characters are declared.
  const FACTIONS_CHECK: &'static str = "factions";

  /// Name of the check of the world: its levels, what is placed there and the start of a new game.
  const WORLD_CHECK: &'static str = "world";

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
        let sounds: GameDefinitionFiles<SoundDefinitions> = GameDefinitionFiles::read_sounds(files)?;
        let definitions: GameDefinitionFiles<GameDefinitions> =
          GameDefinitionFiles::read(files, None, &sounds.definitions)?;
        let models: GameDefinitionFiles<ModelDefinitions> = GameDefinitionFiles::read_models(files)?;
        let levels: GameDefinitionFiles<BTreeMap<String, LevelContents>> =
          GameDefinitionFiles::read_levels(files, &definitions.definitions)?;
        let refusal: Finding = Finding::failure(Self::create_rule(Self::RESOLVE_CHECK)?, None, error.to_string());

        return Ok(Report::new(vec![
          Self::judge(Self::RESOLVE_CHECK, started.elapsed(), vec![refusal])?,
          Self::report_definitions(files, &definitions, &sounds, &models, &levels)?,
          Self::report_models(files, &definitions.definitions)?,
          Self::report_world(files, &definitions.definitions, &levels.definitions, None)?,
        ]));
      }
      Err(error) => return Err(error),
    };
    let resolved: CheckReport = Self::judge(Self::RESOLVE_CHECK, started.elapsed(), Vec::new())?;
    let sounds: GameDefinitionFiles<SoundDefinitions> = GameDefinitionFiles::read_sounds(files)?;
    let definitions: GameDefinitionFiles<GameDefinitions> =
      GameDefinitionFiles::read(files, Some(configs.get_system()), &sounds.definitions)?;
    let models: GameDefinitionFiles<ModelDefinitions> = GameDefinitionFiles::read_models(files)?;
    let levels: GameDefinitionFiles<BTreeMap<String, LevelContents>> =
      GameDefinitionFiles::read_levels(files, &definitions.definitions)?;
    let mut checks: Vec<GameConfigCheck> = GameConfigCheck::run_all(
      &configs,
      &GameTreeVisualSource::new(files.search()?),
      &definitions.definitions,
    );

    checks.push(GameConfigCheck::run(Self::XRAY_SECTIONS_CHECK, |issues| {
      XraySectionCheck::run(configs.get_system(), &definitions.definitions.entities, issues);
    }));
    checks.push(GameConfigCheck::run(Self::FACTIONS_CHECK, |issues| {
      // A faction that fails to load is left out, and would be told of again for each of its characters.
      if definitions
        .issues
        .iter()
        .all(|issue| issue.severity != Severity::Failure)
      {
        definitions
          .definitions
          .check_characters(&configs.read_characters().characters, issues);
      }
    }));

    let mut reports: Vec<CheckReport> = vec![resolved];

    reports.extend(Self::report_checks(&configs, &checks)?);
    reports.push(Self::report_definitions(
      files,
      &definitions,
      &sounds,
      &models,
      &levels,
    )?);
    reports.push(Self::report_models(files, &definitions.definitions)?);
    reports.push(Self::report_world(
      files,
      &definitions.definitions,
      &levels.definitions,
      Some(&configs),
    )?);

    Ok(Report::new(reports))
  }

  /// Reports the definition files, those of the sounds, the models and every level too, and the directories of levels
  /// that nothing declares. They do not depend on the configs or the levels' graphs, so each reports its issues even
  /// when another fails.
  fn report_definitions(
    files: &GameFileSystem,
    definitions: &GameDefinitionFiles<GameDefinitions>,
    sounds: &GameDefinitionFiles<SoundDefinitions>,
    models: &GameDefinitionFiles<ModelDefinitions>,
    levels: &GameDefinitionFiles<BTreeMap<String, LevelContents>>,
  ) -> XrfResult<CheckReport> {
    let unread: Vec<String> = files.list_unread_levels(&definitions.definitions.levels)?;
    let rule: RuleId = Self::create_rule(Self::DEFINITIONS_CHECK)?;
    let findings: Vec<Finding> = definitions
      .issues
      .iter()
      .chain(&sounds.issues)
      .chain(&models.issues)
      .chain(&levels.issues)
      .map(|issue| Self::create_definition_finding(&rule, issue))
      .chain(
        unread
          .into_iter()
          .map(|line| Finding::warning(rule.clone(), None, line)),
      )
      .collect();

    let elapsed: Duration = definitions.elapsed + sounds.elapsed + models.elapsed + levels.elapsed;

    Self::judge(Self::DEFINITIONS_CHECK, elapsed, findings)
  }

  /// Reports the models that the definition files name, those of every level of `definitions` too.
  fn report_models(files: &GameFileSystem, definitions: &GameDefinitions) -> XrfResult<CheckReport> {
    let started: Instant = Instant::now();
    let rule: RuleId = Self::create_rule(Self::MODELS_CHECK)?;
    let issues: DefinitionIssues = GameModelCheck::run(files, &definitions.levels)?;
    let findings: Vec<Finding> = issues
      .iter()
      .map(|issue| Self::create_definition_finding(&rule, issue))
      .collect();

    Self::judge(Self::MODELS_CHECK, started.elapsed(), findings)
  }

  /// Reports the world: the graphs of its levels, why a new game cannot start in it, the placements of `definitions` on
  /// a level that it lacks, and the volumes that rules and state machines name and neither those nor the `contents` of
  /// its levels have. `configs` are `None` when they do not resolve, and then no game starts.
  fn report_world(
    files: &GameFileSystem,
    definitions: &GameDefinitions,
    contents: &BTreeMap<String, LevelContents>,
    configs: Option<&GameConfigs>,
  ) -> XrfResult<CheckReport> {
    let started: Instant = Instant::now();
    let rule: RuleId = Self::create_rule(Self::WORLD_CHECK)?;
    let mut findings: Vec<Finding> = Vec::new();

    if definitions.levels.is_empty() {
      let left_out: Finding = Finding::warning(
        rule,
        None,
        "the definitions declare no level, so no game starts in the tree, and what they place is not checked",
      );

      return Ok(CheckReport::new(
        CheckId::new(Self::WORLD_CHECK)?,
        Status::Skipped,
        None,
        vec![left_out],
      ));
    }

    match files.read_world_graph(&definitions.levels) {
      Ok(graph) => {
        let left_out: Vec<String> = definitions.place(&graph).left_out;

        if let Some(configs) = configs
          && let Err(refusal) = GameWorldStart::place(graph, BTreeMap::new(), definitions, configs, None)
        {
          findings.push(Finding::failure(rule.clone(), None, refusal.to_string()));
        }

        findings.extend(
          definitions
            .list_unknown_volumes(contents.values())
            .into_iter()
            .chain(left_out)
            .map(|issue| Finding::warning(rule.clone(), None, issue)),
        );
      }
      Err(error) => findings.push(Finding::failure(rule, None, error.to_string())),
    }

    Self::judge(Self::WORLD_CHECK, started.elapsed(), findings)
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

  /// Creates the finding of `issue`, which a definition file has, for `rule`.
  fn create_definition_finding(rule: &RuleId, issue: &DefinitionIssue) -> Finding {
    let create = match issue.severity {
      Severity::Failure => Finding::failure,
      Severity::Warning => Finding::warning,
    };

    create(rule.clone(), Some(issue.location.to_string()), issue.describe())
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

use std::path::Path;
use std::time::Instant;

use xrf_error::XrfResult;
use xrf_level::LevelAiFile;
use xrf_ltx_project::{LtxProject, LtxProjectOptions};
use xrf_report::{CheckId, CheckReport, Finding, RuleId, Status};
use xrf_spawn::{AlifeObject, LevelSpawnFile, SpawnSectionClasses};
use xrf_spawn_builder::{SpawnAiMap, SpawnSeparatorCheck, SpawnSeparatorCut};

use crate::level_assets::LevelAssets;

/// Checks that no space restrictor of a level's `level.spawn` cuts its AI map apart: xrAI's separator check, run on
/// the level alone ([`SpawnSeparatorCheck`]).
///
/// Every cut is a warning, since GSC built every shipped level without the check and each has cuts. The check is
/// skipped for a level shipping no AI map or no spawn list, and for an AI map that does not read, which
/// `level.ai.read` reports. An object that does not read as its section's class is left out with a warning.
pub(crate) struct LevelSeparatorVerifier;

impl LevelSeparatorVerifier {
  const CHECK: &'static str = "level.spawn.separators";
  /// Where an installation keeps the configs that give each section its class.
  const CONFIGS: &'static str = "configs";

  /// Checks the level `assets` names.
  pub(crate) fn verify(assets: &LevelAssets) -> CheckReport {
    let started: Instant = Instant::now();
    let subject: String = assets.describe_file(LevelSpawnFile::FILE_NAME);
    let findings: XrfResult<Option<Vec<Finding>>> = Self::find(assets, &subject);
    let check: CheckId = CheckId::of_static(Self::CHECK);

    match findings {
      Ok(Some(findings)) => CheckReport::judge(check, Some(started.elapsed()), findings),
      Ok(None) => CheckReport::new(check, Status::Skipped, Some(started.elapsed()), Vec::new()),
      Err(error) => CheckReport::judge(
        check,
        Some(started.elapsed()),
        vec![Finding::failure(
          RuleId::of_static("level.spawn.read"),
          Some(subject),
          error.to_string(),
        )],
      ),
    }
  }

  /// The findings over the level's map and spawn list, `None` where either is missing or the map does not read.
  fn find(assets: &LevelAssets, subject: &str) -> XrfResult<Option<Vec<Finding>>> {
    let Some(map) = Self::read_map(assets) else {
      return Ok(None);
    };
    let Some(bytes) = assets.read(LevelSpawnFile::FILE_NAME)? else {
      return Ok(None);
    };
    let spawn: LevelSpawnFile = LevelSpawnFile::read_from_bytes(bytes)?;
    let classes: SpawnSectionClasses = Self::read_classes(assets);
    let mut objects: Vec<AlifeObject> = Vec::with_capacity(spawn.objects.len());
    let mut unread: usize = 0;
    let mut first_unread: Option<String> = None;

    for object in &spawn.objects {
      match object.read_alife_object_by(&classes) {
        Ok(typed) => objects.push(typed),
        Err(error) => {
          unread += 1;
          first_unread.get_or_insert_with(|| format!("object {} of section {}: {error}", object.name, object.section));
        }
      }
    }

    let cuts: Vec<SpawnSeparatorCut> = SpawnSeparatorCheck::new(&map).find_cuts(subject, &objects);
    let mut findings: Vec<Finding> = cuts
      .iter()
      .map(|cut| Self::new_warning("level.spawn.separator-cut", subject, cut.describe()))
      .collect();

    if let Some(first) = first_unread {
      findings.push(Self::new_warning(
        "level.spawn.unread",
        subject,
        match unread {
          1 => format!("Left out of the check, as it does not read as its section's class: {first}"),
          unread => format!(
            "Left {unread} objects out of the check, as they do not read as their sections' classes. The first is \
             {first}"
          ),
        },
      ));
    }

    Ok(Some(findings))
  }

  /// The level's AI map, `None` where it ships none or it does not read.
  fn read_map(assets: &LevelAssets) -> Option<SpawnAiMap> {
    let bytes: Vec<u8> = assets.read(LevelAiFile::FILE_NAME).ok()??;
    let (file, nodes) = LevelAiFile::read_with_nodes_from_bytes(bytes).ok()?;

    SpawnAiMap::new(file.header, &nodes).ok()
  }

  /// The class each object section is read as: the one the installation's configs declare for a level named among
  /// mounted roots, else the built-in table of vanilla sections. Configs that do not read leave the table, as they do
  /// for `spawn build`.
  fn read_classes(assets: &LevelAssets) -> SpawnSectionClasses {
    let LevelAssets::Asset { search, .. } = assets else {
      return SpawnSectionClasses::default();
    };

    LtxProject::open_lean_at_search_opt(
      Path::new(Self::CONFIGS),
      search,
      Some(Self::CONFIGS),
      LtxProjectOptions::default(),
    )
    .and_then(|project| project.system_ltx())
    .map(|system| SpawnSectionClasses::from_configs(&system.ltx))
    .unwrap_or_default()
  }

  fn new_warning(rule: &'static str, subject: &str, message: String) -> Finding {
    Finding::warning(RuleId::of_static(rule), Some(subject.to_owned()), message)
  }
}

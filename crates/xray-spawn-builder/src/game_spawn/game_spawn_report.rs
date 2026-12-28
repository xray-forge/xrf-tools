use std::time::Duration;

use xray_spawn::SpawnSectionClasses;
use xrf_error::XrfError;
use xrf_report::{CheckId, CheckReport, Finding, RuleId};

use crate::game_spawn::game_spawn_level::GameSpawnLevel;
use crate::merge::spawn_skipped_connection::SpawnSkippedConnection;
use crate::separator::spawn_separator_cut::SpawnSeparatorCut;

/// Creates the checks of the game spawn build's report; every finding is a warning.
pub(crate) struct GameSpawnReport;

impl GameSpawnReport {
  /// Creates `spawn.graph-points`: graph points left out of each level's graph.
  pub(crate) fn get_graph_points(levels: &[&GameSpawnLevel<'_>]) -> CheckReport {
    Self::new_check(
      "spawn.graph-points",
      None,
      levels
        .iter()
        .flat_map(|level| {
          level.removed.iter().map(|point| {
            Self::new_finding(
              "spawn.graph-point.removed",
              &level.merge.name,
              format!(
                "Graph point {} is left out of the game graph, {}",
                point.name, point.removal
              ),
            )
          })
        })
        .collect(),
    )
  }

  /// Creates `spawn.configs`: warns when the game's configs could not be read, so classes came from the built-in table
  /// alone.
  pub(crate) fn get_configs(unread: Option<&XrfError>) -> CheckReport {
    Self::new_check(
      "spawn.configs",
      None,
      unread
        .map(|error| {
          Finding::warning(
            RuleId::of_static("spawn.configs.unread"),
            Some(String::from(SpawnSectionClasses::SYSTEM_LTX_PATH)),
            format!("{error}; each section's class comes from the built-in table of the games' sections"),
          )
        })
        .into_iter()
        .collect(),
    )
  }

  /// Creates `spawn.connections`: connections to levels outside the build, which the merge skipped.
  pub(crate) fn get_connections(skipped: &[SpawnSkippedConnection]) -> CheckReport {
    Self::new_check(
      "spawn.connections",
      None,
      skipped
        .iter()
        .map(|connection| {
          Self::new_finding(
            "spawn.connection.skipped",
            &connection.level,
            format!(
              "Graph point {} connects to level {}, which is not built; the connection is left out",
              connection.point, connection.target_level
            ),
          )
        })
        .collect(),
    )
  }

  /// Creates `spawn.separators`: restrictors that cut an AI map apart, with the check's duration `took`.
  pub(crate) fn get_separators(cuts: &[SpawnSeparatorCut], took: Duration) -> CheckReport {
    Self::new_check(
      "spawn.separators",
      Some(took),
      cuts
        .iter()
        .map(|cut| Self::new_finding("spawn.separator.cut", &cut.level, cut.describe()))
        .collect(),
    )
  }

  /// Creates a check with warnings only, which passes unless the run is strict.
  fn new_check(id: &'static str, took: Option<Duration>, findings: Vec<Finding>) -> CheckReport {
    CheckReport::judge(CheckId::of_static(id), took, findings)
  }

  fn new_finding(rule: &'static str, level: &str, message: String) -> Finding {
    Finding::warning(RuleId::of_static(rule), Some(level.to_owned()), message)
  }
}

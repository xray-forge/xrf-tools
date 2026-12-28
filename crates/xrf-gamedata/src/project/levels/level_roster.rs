use xray_chunk::ChunkReader;
use xray_spawn::{SpawnFile, SpawnGraphsChunk};
use xrf_collections::BTreeSet;
use xrf_error::{XrfError, XrfResult};
use xrf_job::JobHandle;
use xrf_report::Finding;

use crate::project::gamedata_finding_factory::GamedataFindingFactory;
use crate::project::gamedata_project::GamedataProject;
use crate::project::gamedata_verification_rule::GamedataVerificationRule;
use crate::project::levels::roster_level::RosterLevel;

/// Levels that the game graph declares, merged from every spawn file with a graph.
pub(crate) struct LevelRoster {
  pub(crate) levels: Vec<RosterLevel>,
  pub(crate) findings: Vec<Finding>,
  pub(crate) sources_count: u32,
}

impl LevelRoster {
  /// Reads the levels from every spawn file with a game graph.
  pub(crate) fn read(project: &GamedataProject, job: &JobHandle) -> XrfResult<Self> {
    job.check_cancelled()?;
    let mut roster: Self = Self {
      levels: Vec::new(),
      findings: Vec::new(),
      sources_count: 0,
    };

    let sources: Vec<String> = project.spawn_paths();

    for source in &sources {
      job.check_cancelled()?;
      let path: &String = source;

      // Only the graphs chunk is read: a shipped spawn file reaches 97 MB, and parsing it whole would cost more than
      // all other level checks together.
      let graphs: SpawnGraphsChunk = project
        .read_bytes(path)
        .and_then(ChunkReader::from_vec)
        .and_then(|mut chunk| SpawnFile::read_graphs_from_chunk(&mut chunk))
        .map_err(|error| XrfError::invalid(format!("Failed to read level roster from spawn file {source}: {error}")))?;

      roster.sources_count += 1;
      roster.add_graph(source, &graphs);
    }

    roster
      .findings
      .sort_by(GamedataFindingFactory::cmp_by_asset_path_rule_and_message);

    job.check_cancelled()?;

    Ok(roster)
  }

  /// Returns whether any spawn file has a game graph.
  pub(crate) fn has_source(&self) -> bool {
    self.sources_count > 0
  }

  pub(crate) fn find(&self, name: &str) -> Option<&RosterLevel> {
    self.levels.iter().find(|level| level.name == name)
  }

  pub(crate) fn names(&self) -> BTreeSet<&str> {
    self.levels.iter().map(|level| level.name.as_str()).collect()
  }

  fn add_graph(&mut self, source: &str, graphs: &SpawnGraphsChunk) {
    self.report_graph_duplicates(source, graphs);

    for (level, cross_table) in graphs.get_ranked_levels() {
      let name: String = level.name.to_lowercase();

      if let Some(existing) = self.levels.iter().find(|it| it.name == name) {
        // A name repeated inside one graph is a duplicate declaration, not a conflict between graphs.
        if existing.source != source && (existing.guid != level.guid || existing.id != level.id) {
          self.findings.push(GamedataFindingFactory::for_asset(
            GamedataVerificationRule::LevelsRosterConflict,
            source,
            format!(
              "Level [{name}] is declared by [{}] with id {} guid {} and by [{source}] with id {} guid {}",
              existing.source, existing.id, existing.guid, level.id, level.guid
            ),
          ));
        }

        continue;
      }

      self.levels.push(RosterLevel {
        name,
        id: level.id,
        guid: level.guid,
        graph_guid: graphs.header.guid,
        source: String::from(source),
        cross_table_level_guid: cross_table.map(|it| it.level_guid),
        cross_table_game_guid: cross_table.map(|it| it.game_guid),
        cross_table_nodes_count: cross_table.map(|it| it.nodes_count),
      });
    }
  }

  fn report_graph_duplicates(&mut self, source: &str, graphs: &SpawnGraphsChunk) {
    let mut seen_names: BTreeSet<String> = BTreeSet::new();
    let mut seen_ids: BTreeSet<u8> = BTreeSet::new();

    for level in &graphs.levels {
      let name: String = level.name.to_lowercase();

      if !seen_names.insert(name.clone()) {
        self.findings.push(GamedataFindingFactory::for_asset(
          GamedataVerificationRule::LevelsGraphDuplicate,
          source,
          format!("Game graph declares level name [{name}] more than once"),
        ));
      }

      if !seen_ids.insert(level.id) {
        self.findings.push(GamedataFindingFactory::for_asset(
          GamedataVerificationRule::LevelsGraphDuplicate,
          source,
          format!(
            "Game graph declares level id [{}] more than once, latest is [{name}]",
            level.id
          ),
        ));
      }
    }
  }
}

use std::time::Instant;

use xrf_collections::BTreeMap;
use xrf_error::{XrfError, XrfResult};
use xrf_game_graph::{LevelId, WorldGraph};
use xrf_game_state::{GameDefinitions, GameWorldStart, LevelContents};

use crate::host::game_configs::GameConfigs;
use crate::host::game_definition_files::GameDefinitionFiles;
use crate::host::game_file_system::GameFileSystem;
use crate::host::game_host::GameHost;
use crate::session::game_session_request::GameSessionRequest;

/// World as read from a tree's files: the graph of its levels, and what each contains.
#[derive(Clone, Debug)]
pub(crate) struct GameWorldFiles {
  pub(crate) graph: WorldGraph,
  pub(crate) contents: BTreeMap<LevelId, LevelContents>,
}

impl GameWorldFiles {
  /// Reads the world that `definitions` make of the levels of `tree`, on the installed pool, logging how long it took
  /// and the directories of levels that nothing declares.
  ///
  /// # Errors
  ///
  /// Returns an error when a level's graph is missing or does not read, the graphs do not join, or a level's own
  /// definitions have a failure.
  pub(crate) fn read(tree: &GameFileSystem, definitions: &GameDefinitions) -> XrfResult<Self> {
    let started: Instant = Instant::now();
    let graph: WorldGraph = tree.read_world_graph(&definitions.levels)?;
    let mut levels: BTreeMap<String, LevelContents> =
      GameDefinitionFiles::read_levels(tree, definitions)?.into_definitions()?;
    let contents: BTreeMap<LevelId, LevelContents> = graph
      .get_levels()
      .iter()
      .map(|level| {
        let contents: LevelContents = levels
          .remove(&level.name)
          .ok_or_else(|| XrfError::internal(format!("the contents of the level '{}' were not read", level.name)))?;

        Ok((level.id, contents))
      })
      .collect::<XrfResult<_>>()?;

    for line in tree.list_unread_levels(&definitions.levels)? {
      log::warn!("World: {line}");
    }

    log::info!(
      "World of {} levels read in {:.1?}",
      graph.get_levels().len(),
      started.elapsed()
    );

    Ok(Self { graph, contents })
  }

  /// Creates the start of the game of `request` in the world, by the definitions of `host`.
  ///
  /// # Errors
  ///
  /// Returns an error as [`GameWorldStart::place`] and [`GameWorldStart::set_actor`] do.
  pub(crate) fn create_start(self, request: &GameSessionRequest, host: &GameHost) -> XrfResult<GameWorldStart> {
    let definitions: &GameDefinitions = host.get_definitions();
    let configs: &GameConfigs = host.get_configs();
    let mut start: GameWorldStart = GameWorldStart::place(
      self.graph,
      self.contents,
      definitions,
      configs,
      request.level.as_deref(),
    )?;

    if let Some(actor) = &request.game.actor {
      start.set_actor(actor, definitions, configs)?;
    }

    Ok(start)
  }
}

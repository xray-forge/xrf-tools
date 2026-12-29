use xrf_collections::{BTreeMap, BTreeSet};
use xrf_error::{XrfError, XrfResult};
use xrf_game_definition::DefinitionLoader;
use xrf_game_graph::{GraphEdge, GraphVertexId, LevelGraph, LevelId, WorldGraph, WorldGraphBuilder};
use xrf_math::glam::Vec3;

use crate::spawn::level::level_definition::LevelDefinition;

/// Levels of a tree's definitions, by name.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LevelDefinitions {
  levels: BTreeMap<String, LevelDefinition>,
  /// Names of the levels declared, those whose definition does not read too.
  names: BTreeSet<String>,
}

impl LevelDefinitions {
  /// Reads every level of `loader`.
  pub(crate) fn read(loader: &mut DefinitionLoader) -> Self {
    let levels: BTreeMap<String, LevelDefinition> = loader.read();

    for (name, level) in &levels {
      if name.contains('.') {
        loader.push_definition_failure::<LevelDefinition>(
          name,
          "is no name of a level, as [level.zaton] is: a dot parts a level from what is on it",
        );
      }

      for (number, link) in (1_u32..).zip(&level.links) {
        if link.level.get_name() == name {
          loader.push_failure::<LevelDefinition>(name, &format!("links.{number}.level"), "leads to the level itself");
        }
      }
    }

    Self {
      levels,
      names: loader.list_names::<LevelDefinition>().map(String::from).collect(),
    }
  }

  /// Returns whether no level is declared, and so no game can start.
  pub fn is_empty(&self) -> bool {
    self.levels.is_empty()
  }

  /// Lists the names of the levels declared, in order. One whose definition does not read is among them, so that a
  /// check of the files goes on to those of the level.
  pub fn list_names(&self) -> impl Iterator<Item = &str> {
    self.names.iter().map(String::as_str)
  }

  /// Joins the levels' graphs, each given by `read` for the level's name, into the graph of the world.
  ///
  /// # Errors
  ///
  /// Returns the error of `read`, or an invalid error when no level is declared, for a graph that contradicts itself
  /// and for a link from or to a level whose graph has no vertex.
  pub fn create_graph(&self, mut read: impl FnMut(&str) -> XrfResult<LevelGraph>) -> XrfResult<WorldGraph> {
    if self.is_empty() {
      return Err(XrfError::invalid(
        "the definitions declare no level, so the world has none; 'xrf-game import-xray-definitions' writes the levels \
         of an X-Ray spawn",
      ));
    }

    let mut builder: WorldGraphBuilder = WorldGraphBuilder::default();
    let mut ids: BTreeMap<&str, LevelId> = BTreeMap::new();

    for (name, level) in &self.levels {
      let id: LevelId = builder.add_level_graph(name, level.offset.unwrap_or(Vec3::ZERO), &read(name)?)?;

      ids.insert(name, id);
    }

    for (name, level) in &self.levels {
      for (number, link) in (1_u32..).zip(&level.links) {
        let find = |level: &str, position: Vec3| -> XrfResult<GraphVertexId> {
          ids
            .get(level)
            .and_then(|id| builder.find_nearest_on_level(*id, position))
            .ok_or_else(|| {
              XrfError::invalid(format!(
                "[level.{name}] links.{number} joins no vertex on '{level}': the level's graph has none"
              ))
            })
        };
        let from: GraphVertexId = find(name, link.position)?;
        let to: GraphVertexId = find(link.level.get_name(), link.arrival)?;

        builder.add_edge(
          from,
          GraphEdge {
            to,
            distance: link.distance,
          },
        );
      }
    }

    builder.build()
  }
}

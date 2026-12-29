use xrf_collections::BTreeMap;
use xrf_game_definition::{DefinitionKind, DefinitionType};
use xrf_game_graph::{GraphLevel, WorldGraph};
use xrf_game_objects::EntityName;
use xrf_text::EditDistance;

/// Levels of a world graph as definitions name them, for a kind whose names are `<level>.<name>`. Counts what it finds
/// no level for.
pub(crate) struct DefinitionLevels<'a> {
  graph: &'a WorldGraph,
  levels: BTreeMap<String, &'a GraphLevel>,
  /// Number of definitions on each level that the graph lacks.
  unknown: BTreeMap<String, usize>,
}

impl<'a> DefinitionLevels<'a> {
  pub(crate) fn new(graph: &'a WorldGraph) -> Self {
    Self {
      graph,
      levels: graph
        .get_levels()
        .iter()
        .map(|level| (String::from(EntityName::new(&level.name).as_str()), level))
        .collect(),
      unknown: BTreeMap::new(),
    }
  }

  /// Splits the `name` of a definition into its level's and its own; `None` when it is not of those two.
  pub(crate) fn split_name(name: &str) -> Option<(&str, &str)> {
    name.split_once('.').filter(|(_, own_name)| !own_name.contains('.'))
  }

  /// Returns the level that a definition calls `name`, or counts the definition as on none.
  pub(crate) fn find(&mut self, name: &str) -> Option<&'a GraphLevel> {
    let level: Option<&'a GraphLevel> = self.levels.get(name).copied();

    if level.is_none() {
      *self.unknown.entry(String::from(name)).or_default() += 1;
    }

    level
  }

  /// Describes the definitions `T` that no level was found for, a line for each level that the graph lacks.
  pub(crate) fn describe_unknown<T: DefinitionType>(&self) -> impl Iterator<Item = String> {
    self.unknown.iter().map(|(level, count)| {
      let closest: String =
        EditDistance::find_closest(level, self.graph.get_levels().iter().map(|known| known.name.as_str()))
          .map(|closest| format!("; did you mean '{closest}'?"))
          .unwrap_or_default();

      format!(
        "[{}.{level}.*] is left out, {count} in all: the world graph has no level '{level}'{closest}",
        T::Kind::NAME
      )
    })
  }
}

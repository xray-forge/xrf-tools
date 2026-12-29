use xrf_collections::BTreeMap;
use xrf_error::XrfResult;
use xrf_game_definition::DefinitionLoader;
use xrf_game_graph::{GraphLevel, WorldGraph};
use xrf_game_objects::{EntityName, Placement, PlacementKey};
use xrf_text::EditDistance;

use crate::spawn::entity::entity_definition::EntityDefinition;
use crate::spawn::entity::game_entities::GameEntities;
use crate::spawn::game_spawn::GameSpawn;
use crate::spawn::placement::placement_definition::PlacementDefinition;
use crate::spawn::placement::placement_report::PlacementReport;

/// Objects that a tree's definitions place beside those of its spawns, by name.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlacementDefinitions {
  placements: BTreeMap<String, PlacementDefinition>,
}

impl PlacementDefinitions {
  /// Reads every placement of `loader`, of one of `entities` each.
  pub(crate) fn read(loader: &mut DefinitionLoader, entities: &GameEntities) -> Self {
    let placements: BTreeMap<String, PlacementDefinition> = loader.read();
    let mut story_ids: BTreeMap<&str, &str> = BTreeMap::new();

    for (name, placement) in &placements {
      if Self::split_name(name).is_none() {
        loader.push_definition_failure::<PlacementDefinition>(
          name,
          "is not named by its level and one name of its own, as [placement.zaton.old_camp] is",
        );
      }

      if let Some(story_id) = placement.story_id.as_deref().map(str::trim)
        && let Some(other) = story_ids.insert(story_id, name)
      {
        loader.push_failure::<PlacementDefinition>(
          name,
          "story_id",
          format!("'{story_id}' is the story id of [placement.{other}] too"),
        );
      }

      Self::check_entity(loader, name, placement, entities);
      Self::check_shapes(loader, name, placement);
    }

    Self { placements }
  }

  /// Adds the placements to `spawn` and returns those that do not fit it, which it goes without.
  pub fn place_in(&self, spawn: &mut GameSpawn) -> PlacementReport {
    let mut report: PlacementReport = PlacementReport::default();

    for (name, definition) in &self.placements {
      let Some((level, own_name)) = Self::split_name(name) else {
        continue;
      };
      let Some(level) = Self::find_level(&spawn.graph, level) else {
        report
          .left_out
          .push(Self::describe_unknown_level(&spawn.graph, name, level));

        continue;
      };
      let placed: XrfResult<PlacementKey> =
        definition
          .create_placement(own_name, level, &spawn.graph)
          .and_then(|placement: Placement| {
            let key: PlacementKey = placement.key.clone();

            spawn.placements.add(placement).map(|()| key)
          });

      match (placed, &definition.volume) {
        (Ok(key), Some(volume)) => {
          spawn.parts.volumes.insert(key, volume.create_part());
        }
        (Ok(_), None) => {}
        (Err(error), _) => report.refused.push(format!("[placement.{name}] is refused: {error}")),
      }
    }

    report
  }

  /// Splits the `name` of a placement into its level's and its own; `None` when it is not of those two.
  fn split_name(name: &str) -> Option<(&str, &str)> {
    name.split_once('.').filter(|(_, own_name)| !own_name.contains('.'))
  }

  /// Returns the level of `graph` whose name a definition spells `name`.
  fn find_level<'a>(graph: &'a WorldGraph, name: &str) -> Option<&'a GraphLevel> {
    graph
      .get_levels()
      .iter()
      .find(|level| EntityName::new(&level.name).as_str() == name)
  }

  fn describe_unknown_level(graph: &WorldGraph, name: &str, level: &str) -> String {
    let closest: String = EditDistance::find_closest(level, graph.get_levels().iter().map(|known| known.name.as_str()))
      .map(|closest| format!("; did you mean '{closest}'?"))
      .unwrap_or_default();

    format!("[placement.{name}] is left out: the spawn has no level '{level}'{closest}")
  }

  /// Reports a placement of an entity that needs more than a definition gives, and of one that does nothing.
  fn check_entity(loader: &mut DefinitionLoader, name: &str, placement: &PlacementDefinition, entities: &GameEntities) {
    let Some(entity): Option<&EntityDefinition> = entities.get(&EntityName::new(placement.entity.get_name())) else {
      return;
    };
    let refused: Option<&str> = if entity.creature.is_some() {
      Some("a creature")
    } else if entity.is_smart_terrain {
      Some("a smart terrain")
    } else {
      None
    };

    if let Some(refused) = refused {
      loader.push_failure::<PlacementDefinition>(
        name,
        "entity",
        format!(
          "'{}' is {refused}, and only a spawn places one",
          placement.entity.get_name()
        ),
      );
    } else if entity.item.is_none() && placement.volume.as_ref().is_none_or(|volume| volume.shapes.is_empty()) {
      loader
        .push_warning::<PlacementDefinition>(name, "places neither an item nor a volume, so its object does nothing");
    }
  }

  /// Reports each shape that is not one of a ball and a box.
  fn check_shapes(loader: &mut DefinitionLoader, name: &str, placement: &PlacementDefinition) {
    let shapes = placement.volume.iter().flat_map(|volume| &volume.shapes);

    for (number, shape) in (1..).zip(shapes) {
      if shape.create_shape().is_none() {
        loader.push_failure::<PlacementDefinition>(
          name,
          &format!("volume.shapes.{number}"),
          "takes either a radius or a size",
        );
      }
    }
  }
}

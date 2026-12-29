use xrf_collections::BTreeMap;
use xrf_error::XrfResult;
use xrf_game_definition::DefinitionLoader;
use xrf_game_graph::{GraphLevel, WorldGraph};

use crate::spawn::definition_levels::DefinitionLevels;
use crate::spawn::game_placements::GamePlacements;
use crate::spawn::patrol::patrol_definition::PatrolDefinition;

/// Patrol paths that a tree's definitions lay in the levels, by name.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PatrolDefinitions {
  patrols: BTreeMap<String, PatrolDefinition>,
}

impl PatrolDefinitions {
  /// Reads every patrol of `loader`.
  pub(crate) fn read(loader: &mut DefinitionLoader) -> Self {
    let patrols: BTreeMap<String, PatrolDefinition> = loader.read();
    let mut own_names: BTreeMap<&str, &str> = BTreeMap::new();

    for (name, patrol) in &patrols {
      match DefinitionLevels::split_name(name) {
        Some((_, own_name)) => {
          if let Some(other) = own_names.insert(own_name, name) {
            loader.push_definition_failure::<PatrolDefinition>(
              name,
              format!("has the name of [patrol.{other}], and what uses a patrol asks for it without its level"),
            );
          }
        }
        None => loader.push_definition_failure::<PatrolDefinition>(
          name,
          "is not named by its level and one name of its own, as [patrol.zaton.old_camp_walk] is",
        ),
      }

      Self::check_points(loader, name, patrol);
    }

    Self { patrols }
  }

  /// Adds the patrols on the levels of `graph` to `placed`. Those on a level that it lacks are left out, with a line
  /// for the level.
  pub(crate) fn place(&self, graph: &WorldGraph, placed: &mut GamePlacements) {
    let mut levels: DefinitionLevels<'_> = DefinitionLevels::new(graph);

    for (name, patrol) in &self.patrols {
      let Some((level_name, own_name)) = DefinitionLevels::split_name(name) else {
        continue;
      };
      let Some(level): Option<&GraphLevel> = levels.find(level_name) else {
        continue;
      };
      let added: XrfResult = placed
        .patrols
        .add(String::from(own_name), patrol.create_patrol(level.id));

      if let Err(error) = added {
        placed.left_out.push(format!("[patrol.{name}] is left out: {error}"));
      }
    }

    placed.left_out.extend(levels.describe_unknown::<PatrolDefinition>());
  }

  /// Reports a patrol without points, each link to a point that `patrol` lacks or to its own, and weights that do not
  /// match the links.
  fn check_points(loader: &mut DefinitionLoader, name: &str, patrol: &PatrolDefinition) {
    let count: usize = patrol.points.len();

    if count == 0 {
      loader.push_failure::<PatrolDefinition>(name, "points", "has none, and a patrol needs at least one");
    }

    for (number, point) in (1_u32..).zip(&patrol.points) {
      for link in &point.links {
        if *link == number {
          loader.push_failure::<PatrolDefinition>(name, &format!("points.{number}.links"), "leads to the point itself");
        } else if *link == 0 || *link as usize > count {
          loader.push_failure::<PatrolDefinition>(
            name,
            &format!("points.{number}.links"),
            format!("leads to the point {link}, and the patrol has the points 1 to {count}"),
          );
        }
      }

      if !point.link_weights.is_empty() && point.link_weights.len() != point.links.len() {
        loader.push_failure::<PatrolDefinition>(
          name,
          &format!("points.{number}.link_weights"),
          format!(
            "gives {} weights for {} links",
            point.link_weights.len(),
            point.links.len()
          ),
        );
      }
    }
  }
}

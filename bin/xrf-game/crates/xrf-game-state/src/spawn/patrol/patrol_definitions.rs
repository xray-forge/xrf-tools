use xrf_collections::BTreeMap;
use xrf_game_definition::DefinitionLoader;
use xrf_game_graph::GamePatrols;

use crate::spawn::definition_levels::DefinitionLevels;
use crate::spawn::patrol::patrol_definition::PatrolDefinition;

/// Reader of the patrol paths that definitions lay in a level.
pub(crate) struct PatrolDefinitions;

impl PatrolDefinitions {
  /// Reads the patrols of `level` from `loader`, by their own names. One of another level is a failure.
  pub(crate) fn read_level(loader: &mut DefinitionLoader, level: &str) -> GamePatrols {
    let definitions: BTreeMap<String, PatrolDefinition> = loader.read();
    let mut patrols: GamePatrols = GamePatrols::default();

    for (name, patrol) in &definitions {
      let is_sound: bool = Self::check_points(loader, name, patrol);

      match DefinitionLevels::split_name(name) {
        Some((on, own_name)) if on == level => {
          if is_sound && let Err(error) = patrols.add(String::from(own_name), patrol.create_patrol()) {
            loader.push_definition_failure::<PatrolDefinition>(name, error.to_string());
          }
        }
        Some((on, _)) => loader.push_definition_failure::<PatrolDefinition>(
          name,
          format!("is on the level '{on}', but stands in the files of '{level}'"),
        ),
        None => loader.push_definition_failure::<PatrolDefinition>(
          name,
          "is not named by its level and one name of its own, as [patrol.zaton.old_camp_walk] is",
        ),
      }
    }

    patrols
  }

  /// Reports a patrol without points, each link to a point that `patrol` lacks or to its own, and weights that do not
  /// match the links. Returns whether there was none of these.
  fn check_points(loader: &mut DefinitionLoader, name: &str, patrol: &PatrolDefinition) -> bool {
    let mut is_sound: bool = true;
    let count: usize = patrol.points.len();

    if count == 0 {
      is_sound = false;
      loader.push_failure::<PatrolDefinition>(name, "points", "has none, and a patrol needs at least one");
    }

    for (number, point) in (1_u32..).zip(&patrol.points) {
      for link in &point.links {
        if *link == number {
          is_sound = false;
          loader.push_failure::<PatrolDefinition>(name, &format!("points.{number}.links"), "leads to the point itself");
        } else if *link == 0 || *link as usize > count {
          is_sound = false;
          loader.push_failure::<PatrolDefinition>(
            name,
            &format!("points.{number}.links"),
            format!("leads to the point {link}, and the patrol has the points 1 to {count}"),
          );
        }
      }

      if !point.link_weights.is_empty() && point.link_weights.len() != point.links.len() {
        is_sound = false;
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

    is_sound
  }
}

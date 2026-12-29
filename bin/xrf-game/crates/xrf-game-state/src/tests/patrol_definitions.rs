//! Patrols that definitions lay in the levels.

use xrf_game_definition::{DefinitionLayer, DefinitionLoader, DefinitionSource};
use xrf_game_graph::{GamePatrol, GamePatrolLink, GraphLevel, WorldGraph};
use xrf_math::glam::Vec3;

use crate::fixtures::definition_fixtures::read_definitions;
use crate::fixtures::fixture_states::graph_named;
use crate::spawn::game_definitions::GameDefinitions;
use crate::spawn::game_placements::GamePlacements;

const WALK: &str = "\
[patrol.zaton.camp_walk]
points.1 = { position = [1, 2, 3], links = [2, 3], link_weights = [1, 0.5] }
points.2 = { position = [4, 5, 6], links = [1], name = \"wp01|a=guard\", flags = [0, 31] }
points.3.position = 7, 8, 9
";

fn list_issues(text: &str) -> Vec<String> {
  let mut loader: DefinitionLoader = DefinitionLoader::new(
    GameDefinitions::list_kinds(),
    &[DefinitionLayer {
      files: vec![DefinitionSource {
        path: String::from("patrols.ltx"),
        bytes: text.as_bytes().to_vec(),
      }],
    }],
  );

  GameDefinitions::read(&mut loader, None);
  loader.finish().iter().map(ToString::to_string).collect()
}

#[test]
fn lays_a_patrol_on_the_level_its_name_gives() {
  let graph: WorldGraph = graph_named("Zaton", "jupiter");
  let placed: GamePlacements = read_definitions(WALK).place(&graph);
  let level: &GraphLevel = graph.find_level("zaton").expect("the level");
  let patrol: &GamePatrol = placed.patrols.get("camp_walk").expect("the patrol by its own name");

  assert!(placed.left_out.is_empty(), "{:?}", placed.left_out);
  assert_eq!(patrol.get_level(), level.id);
  assert_eq!(patrol.get_points().len(), 3);
  assert_eq!(patrol.get_points()[1].position, Vec3::new(4.0, 5.0, 6.0));
  assert_eq!(patrol.get_points()[1].name.as_deref(), Some("wp01|a=guard"));
  assert_eq!(patrol.get_points()[1].flags, (1 << 31) | 1);
  assert_eq!(patrol.get_points()[0].flags, 0);
  assert_eq!(
    patrol.get_links(0),
    [
      GamePatrolLink { to: 1, weight: 1.0 },
      GamePatrolLink { to: 2, weight: 0.5 }
    ]
  );
  assert_eq!(patrol.get_links(1), [GamePatrolLink { to: 0, weight: 1.0 }]);
  assert!(patrol.get_links(2).is_empty());
}

#[test]
fn leaves_out_the_patrols_of_a_level_the_graph_lacks() {
  let placed: GamePlacements = read_definitions(WALK).place(&graph_named("jupiter", "zatom"));

  assert!(placed.patrols.is_empty());
  assert_eq!(
    placed.left_out,
    ["[patrol.zaton.*] is left out, 1 in all: the world graph has no level 'zaton'; did you mean 'zatom'?"]
  );
}

#[test]
fn refuses_a_patrol_that_nothing_could_walk_or_find() {
  for (text, issue) in [
    (
      "[patrol.walk]\npoints.1.position = 0, 0, 0\n",
      "is not named by its level",
    ),
    (
      "[patrol.zaton.walk]\npoints.1.position = 0, 0, 0\n[patrol.jupiter.walk]\npoints.1.position = 0, 0, 0\n",
      "has the name of [patrol.jupiter.walk]",
    ),
    (
      "[patrol.zaton.walk]\npoints.1 = { position = [0, 0, 0], links = [1] }\n",
      "leads to the point itself",
    ),
    (
      "[patrol.zaton.walk]\npoints.1 = { position = [0, 0, 0], links = [2] }\n",
      "leads to the point 2, and the patrol has the points 1 to 1",
    ),
    (
      "[patrol.zaton.walk]\npoints.1 = { position = [0, 0, 0], links = [0] }\n",
      "leads to the point 0",
    ),
    (
      "[patrol.zaton.walk]\npoints.1 = { position = [0, 0, 0], links = [2], link_weights = [1, 1] }\npoints.2.position = \
       1, 0, 0\n",
      "gives 2 weights for 1 links",
    ),
    (
      "[patrol.zaton.walk]\npoints.1 = { position = [0, 0, 0], flags = [32] }\n",
      "flags",
    ),
  ] {
    let issues: Vec<String> = list_issues(text);

    assert!(issues.iter().any(|line| line.contains(issue)), "{issue}: {issues:?}");
  }
}

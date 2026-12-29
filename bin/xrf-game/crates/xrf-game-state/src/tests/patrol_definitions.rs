//! Patrols that the definitions of a level lay in it.

use xrf_game_definition::{DefinitionLayer, DefinitionLoader, DefinitionSource};
use xrf_game_graph::{GamePatrol, GamePatrolLink};
use xrf_math::glam::Vec3;

use crate::spawn::game_definitions::GameDefinitions;
use crate::spawn::level::level_contents::LevelContents;

const WALK: &str = "\
[patrol.zaton.camp_walk]
points.1 = { position = [1, 2, 3], links = [2, 3], link_weights = [1, 0.5] }
points.2 = { position = [4, 5, 6], links = [1], name = \"wp01|a=guard\", flags = [0, 31] }
points.3.position = 7, 8, 9
";

fn create_loader(text: &str) -> DefinitionLoader {
  DefinitionLoader::new(
    GameDefinitions::list_kinds(),
    &[DefinitionLayer {
      files: vec![DefinitionSource {
        path: String::from("patrols.ltx"),
        bytes: text.as_bytes().to_vec(),
      }],
    }],
  )
}

/// Reads `text` as the definitions of the level `zaton`, with the issues found.
fn read_level(text: &str) -> (LevelContents, Vec<String>) {
  let mut loader: DefinitionLoader = create_loader(text);
  let contents: LevelContents = LevelContents::read(&mut loader, "zaton");

  (contents, loader.finish().iter().map(ToString::to_string).collect())
}

#[test]
fn lays_a_patrol_on_its_level_by_its_own_name() {
  let (contents, issues) = read_level(WALK);
  let patrol: &GamePatrol = contents.patrols.get("camp_walk").expect("the patrol by its own name");

  assert!(issues.is_empty(), "{issues:?}");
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
fn refuses_a_patrol_among_the_definitions_of_the_whole_game() {
  let mut loader: DefinitionLoader = create_loader(WALK);

  GameDefinitions::read(&mut loader, None);

  let issues: Vec<String> = loader.finish().iter().map(ToString::to_string).collect();

  assert_eq!(issues.len(), 1, "{issues:?}");
  assert!(
    issues[0].contains("[patrol.zaton.camp_walk]") && issues[0].contains("definitions\\levels\\<level>\\"),
    "{issues:?}"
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
      "[patrol.jupiter.walk]\npoints.1.position = 0, 0, 0\n",
      "is on the level 'jupiter', but stands in the files of 'zaton'",
    ),
    (
      "[level.zaton]\n",
      "is not read here: the files of the level 'zaton' hold only definitions of the kind 'patrol'",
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
    let (_, issues): (LevelContents, Vec<String>) = read_level(text);

    assert!(issues.iter().any(|line| line.contains(issue)), "{issue}: {issues:?}");
  }
}

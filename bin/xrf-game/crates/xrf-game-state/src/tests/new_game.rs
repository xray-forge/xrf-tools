//! New games settled from their definitions and what a start chooses, and the creature the player plays.

use xrf_collections::BTreeMap;
use xrf_game_contract::Difficulty;
use xrf_game_definition::{DefinitionIssues, DefinitionLayer, DefinitionLoader, DefinitionSource};
use xrf_game_inventory::LoadoutChoice;
use xrf_game_objects::{EntityName, ObjectVisual};

use crate::fixtures::definition_fixtures::read_definitions;
use crate::fixtures::fixture_starts::{SPAWN_GUID, spawn_start};
use crate::fixtures::text_config_source::TextConfigSource;
use crate::spawn::game_definitions::GameDefinitions;
use crate::spawn::game_spawn_start::GameSpawnStart;
use crate::spawn::new_game::new_game::NewGame;
use crate::spawn::new_game::new_game_options::NewGameOptions;
use crate::state::game_rules::GameRules;

/// Two creatures to play and a wolf, with a default new game and one for bandits.
const GAMES: &str = "\
[entity.actor]
creature = actor
inventory = human

[entity.bandit]
creature = bandit
inventory = human

[entity.wolf]
creature = wolf

[creature_inventory.human]
max_weight = 50

[creature.actor]
type = actor

[creature.bandit]
type = actor

[creature.wolf]
type = monster

[loadout.rich]

[fact.hired]
type = boolean

[fact.level]
type = integer
default = 1

[new_game.default]
difficulty = veteran
facts.hired.fact = hired

[new_game.bandits]
spawn = camp
actor = bandit
loadout = rich
facts.level = { fact = level, value = 3 }
";

const SYSTEM: &str = "\
[actor]
visual = actors\\stalker

[bandit]
visual = actors\\bandit

[wolf]
visual = monsters\\wolf
";

fn resolve(definitions: &GameDefinitions, options: NewGameOptions) -> NewGame {
  definitions
    .new_games
    .resolve(NewGameOptions {
      seed: Some(7),
      ..options
    })
    .expect("the new game settles")
}

fn text(text: &str) -> Option<String> {
  Some(String::from(text))
}

/// Returns the issues of `definitions`, each as a line.
fn list_issues(definitions: &str) -> Vec<String> {
  let mut loader: DefinitionLoader = DefinitionLoader::new(
    GameDefinitions::list_kinds(),
    &[DefinitionLayer {
      files: vec![DefinitionSource {
        path: String::from("definitions.ltx"),
        bytes: definitions.as_bytes().to_vec(),
      }],
    }],
  );

  GameDefinitions::read(&mut loader, None);

  let issues: DefinitionIssues = loader.finish();

  issues.iter().map(ToString::to_string).collect()
}

#[test]
fn settles_a_new_game_of_nothing_chosen_and_nothing_defined_as_the_usual_one() {
  assert_eq!(
    resolve(&GameDefinitions::default(), NewGameOptions::default()),
    NewGame {
      spawn: String::from("all"),
      seed: 7,
      rules: GameRules::default(),
      actor: None,
      loadout: None,
      facts: BTreeMap::new(),
    }
  );
}

#[test]
fn gives_what_a_start_leaves_out_as_the_default_or_the_named_definition_has_it() {
  let definitions: GameDefinitions = read_definitions(GAMES);

  assert_eq!(
    resolve(&definitions, NewGameOptions::default()),
    NewGame {
      spawn: String::from("all"),
      seed: 7,
      rules: GameRules {
        difficulty: Difficulty::Veteran
      },
      actor: None,
      loadout: None,
      facts: BTreeMap::from([(String::from("hired"), String::from("true"))]),
    }
  );
  assert_eq!(
    resolve(
      &definitions,
      NewGameOptions {
        game: text("bandits"),
        ..NewGameOptions::default()
      }
    ),
    NewGame {
      spawn: String::from("camp"),
      seed: 7,
      rules: GameRules::default(),
      actor: Some(EntityName::new("bandit")),
      loadout: Some(LoadoutChoice::Named(String::from("rich"))),
      facts: BTreeMap::from([(String::from("level"), String::from("3"))]),
    }
  );
}

#[test]
fn prefers_what_a_start_chooses_over_the_definition_and_adds_its_facts() {
  let game: NewGame = resolve(
    &read_definitions(GAMES),
    NewGameOptions {
      game: text("bandits"),
      spawn: text("all"),
      difficulty: Some(Difficulty::Master),
      actor: Some(EntityName::new("actor")),
      loadout: Some(LoadoutChoice::Items(Vec::new())),
      facts: BTreeMap::from([
        (String::from("hired"), String::from("true")),
        (String::from("level"), String::from("5")),
      ]),
      ..NewGameOptions::default()
    },
  );

  assert_eq!(
    game,
    NewGame {
      spawn: String::from("all"),
      seed: 7,
      rules: GameRules {
        difficulty: Difficulty::Master
      },
      actor: Some(EntityName::new("actor")),
      loadout: Some(LoadoutChoice::Items(Vec::new())),
      facts: BTreeMap::from([
        (String::from("hired"), String::from("true")),
        (String::from("level"), String::from("5")),
      ]),
    }
  );
  assert_eq!(
    resolve(&read_definitions(GAMES), NewGameOptions::from(game.clone())),
    NewGame {
      facts: game.facts.clone(),
      ..game
    },
    "a settled game stays as it is"
  );
}

#[test]
fn refuses_a_new_game_that_no_definition_declares_naming_the_closest() {
  let refusal: String = read_definitions(GAMES)
    .new_games
    .resolve(NewGameOptions {
      game: text("bandit"),
      ..NewGameOptions::default()
    })
    .expect_err("no such game")
    .to_string();

  assert!(
    refusal.contains("no definition declares the new game 'bandit'; did you mean 'bandits'?"),
    "{refusal}"
  );
}

#[test]
fn reports_a_definition_that_plays_no_actor_or_gives_a_fact_a_value_it_does_not_take() {
  let issues: Vec<String> = list_issues(
    &GAMES
      .replace("actor = bandit", "actor = wolf")
      .replace("value = 3", "value = many"),
  );

  assert_eq!(issues.len(), 2, "{issues:?}");
  assert!(
    issues
      .iter()
      .any(|issue| issue.contains("'wolf' is no creature of the type 'actor'")),
    "{issues:?}"
  );
  assert!(issues.iter().any(|issue| issue.contains("fact 'level'")), "{issues:?}");
}

#[test]
fn plays_another_actor_on_the_place_of_the_spawns_own_and_refuses_what_is_none() {
  let definitions: GameDefinitions = read_definitions(GAMES);
  let configs: TextConfigSource = TextConfigSource::new(SYSTEM, &[]);
  let mut start: GameSpawnStart = spawn_start(SPAWN_GUID);
  let place = start
    .objects
    .get_records()
    .get(start.player)
    .expect("the actor")
    .position;

  start
    .set_actor(&EntityName::new("bandit"), &definitions, &configs)
    .expect("a bandit plays");

  assert_eq!(start.objects.get_entity(start.player), Some(&EntityName::new("bandit")));
  assert_eq!(
    start
      .objects
      .get_records()
      .get(start.player)
      .expect("the bandit")
      .position,
    place
  );
  assert_eq!(
    start
      .objects
      .get_visuals()
      .get(start.player)
      .map(|ObjectVisual { name, .. }| &**name),
    Some("actors\\bandit")
  );

  for (actor, refusal) in [
    (
      "wolf",
      "the player cannot be 'wolf': no entity of that name is a creature of the type 'actor'",
    ),
    (
      "nobody",
      "the player cannot be 'nobody': no entity of that name is a creature of the type 'actor'",
    ),
  ] {
    let error: String = start
      .set_actor(&EntityName::new(actor), &definitions, &configs)
      .expect_err("refused")
      .to_string();

    assert!(error.contains(refusal), "{error}");
  }

  let error: String = spawn_start(SPAWN_GUID)
    .set_actor(
      &EntityName::new("bandit"),
      &definitions,
      &TextConfigSource::new("[actor]\n", &[]),
    )
    .expect_err("no section")
    .to_string();

  assert!(error.contains("system.ltx has no section of that name"), "{error}");
}

#[test]
fn lists_the_spawns_that_new_games_start_in() {
  let list = |text: &str| {
    read_definitions(text)
      .new_games
      .list_spawns()
      .into_iter()
      .collect::<Vec<String>>()
  };

  assert_eq!(list(""), ["all"]);
  assert_eq!(list("[new_game.arena]\nspawn = pit\n"), ["all", "pit"]);
  assert_eq!(list("[new_game.default]\nspawn = pit\n"), ["pit"]);
}

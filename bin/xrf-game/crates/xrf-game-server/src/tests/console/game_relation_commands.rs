use std::sync::Arc;

use xrf_game_console::ConsoleAnswer;
use xrf_game_objects::{EntityName, ObjectId, ObjectTrader};
use xrf_game_relations::{CreatureSpecies, Relation};
use xrf_game_state::GameState;
use xrf_game_state::fixtures::definition_fixtures::read_definitions;
use xrf_game_state::fixtures::fixture_states::{player_id, state, static_data_mut};

use crate::fixtures::fixture_server::wait_line;
use crate::read::relations::game_relation_reading::GameRelationReading;
use crate::tests::fixtures::ServerConsole;

const RELATIONS: &str = "\
[relation_scale.faction]
levels.enemy = { attitude = hostile }
levels.neutral = { from = -400, attitude = neutral }
levels.friend = { from = 500, attitude = friendly }

[relation_scale.species]
levels.enemy = { attitude = hostile }
levels.friend = { from = 1, attitude = friendly }

[faction.dolg]
regards = { dolg = 5000, freedom = -5000 }

[faction.freedom]
regards = { dolg = -450.5 }

[faction.military]
from_others = -500

[species.dog]
regards.dog = 1
";

#[test]
fn shows_relations_both_ways_with_what_decides_each() {
  let mut game: GameState = state();

  static_data_mut(&mut game).relations = read_definitions(RELATIONS).relations;

  let mut console: ServerConsole = ServerConsole::over(game);
  let mut answer = |line: &str| -> ConsoleAnswer { wait_line(&mut console.ask(line)) };

  assert_eq!(
    answer("relations faction dolg").lines,
    [
      "          dolg regards it                   it regards dolg",
      "dolg      5000 friend (friendly)            5000 friend (friendly)",
      "freedom   -5000 enemy (hostile)             -450.5 enemy (hostile)",
      "military  -500 enemy (hostile), by default  0 neutral (neutral), by default",
    ]
  );
  assert_eq!(
    answer("relations faction dolg military").lines,
    [
      "dolg regards military: -500 enemy (hostile), by default, [faction.military] from_others",
      "military regards dolg: 0 neutral (neutral), as no field decides",
    ]
  );
  assert_eq!(
    answer("relations faction dolg freedom").lines[0],
    "dolg regards freedom: -5000 enemy (hostile), by [faction.dolg] regards.freedom"
  );
  assert_eq!(
    answer("relations species dog dog").lines,
    ["dog regards dog: 1 friend (friendly), by [species.dog] regards.dog"]
  );
}

#[test]
fn refuses_a_name_that_nothing_declares() {
  let mut game: GameState = state();

  static_data_mut(&mut game).relations = read_definitions(RELATIONS).relations;

  let mut console: ServerConsole = ServerConsole::over(game);
  let mut answer = |line: &str| -> ConsoleAnswer { wait_line(&mut console.ask(line)) };

  for (line, problem) in [
    (
      "relations faction dolgg",
      "Nothing declares [faction.dolgg]; did you mean 'dolg'?",
    ),
    (
      "relations faction dolg fredom",
      "Nothing declares [faction.fredom]; did you mean 'freedom'?",
    ),
    ("relations species cat dog", "Nothing declares [species.cat]"),
  ] {
    assert_eq!(answer(line), ConsoleAnswer::fail(problem), "{line}");
  }
}

#[test]
fn shows_how_two_objects_regard_each_other_with_what_decides_it() {
  let mut game: GameState = state();
  let relations = read_definitions(RELATIONS).relations;
  let [first, second, third]: [ObjectId; 3] = [1, 2, 3].map(ObjectId::of_index);

  for (id, name) in [(first, "dolg"), (second, "freedom"), (player_id(), "military")] {
    let faction = relations.factions.find(name).expect("a faction");

    game.world.stores.factions.insert(id, faction, 0);
  }

  let entity: EntityName = game.world.objects.get_entity(third).expect("an entity").clone();
  let data = static_data_mut(&mut game);

  data.creature_species = Arc::new(CreatureSpecies::new(
    &relations.species,
    [(entity, String::from("dog"))],
  ));
  data.relations = relations;

  let mut console: ServerConsole = ServerConsole::over(game);
  let mut answer = |line: &str| -> ConsoleAnswer { wait_line(&mut console.ask(line)) };

  assert_eq!(
    answer("relations object 1 2").lines,
    [
      "1 stalker_1: faction dolg, species dog",
      "2 stalker_2: faction freedom, species dog",
      "stalker_1 regards stalker_2: -5000 enemy (hostile), by [faction.dolg] regards.freedom",
      "stalker_2 regards stalker_1: -450.5 enemy (hostile), by [faction.freedom] regards.dolg",
    ]
  );
  assert_eq!(
    answer("relations object 1").lines[2],
    "stalker_1 regards actor: -500 enemy (hostile), by default, [faction.military] from_others",
    "the player without another"
  );
  assert_eq!(
    answer("relations object 3 1").lines[2],
    "stalker_3 regards stalker_1: 1 friend (friendly), by [species.dog] regards.dog"
  );
  assert_eq!(
    answer("relations object 3").lines[2],
    "stalker_3 regards actor: nothing tells, without a faction or a species for both"
  );
  assert_eq!(
    answer("relations object 9999"),
    ConsoleAnswer::fail("No object 9999: the registry holds none by that id, or let it go")
  );
}

#[test]
fn shows_what_the_game_judges_by_where_a_person_has_no_faction() {
  let mut game: GameState = state();
  let relations = read_definitions(RELATIONS).relations;
  let [guard, stray]: [ObjectId; 2] = [1, 2].map(ObjectId::of_index);
  let entity: EntityName = game.world.objects.get_entity(stray).expect("an entity").clone();

  assert!(game.world.objects.set_trader(
    stray,
    ObjectTrader {
      profile: String::from("default"),
      character: None,
      rank: None,
      reputation: None,
      is_infinite_ammo: false,
    }
  ));
  game
    .world
    .stores
    .factions
    .insert(guard, relations.factions.find("dolg").expect("a faction"), 0);

  let data = static_data_mut(&mut game);

  data.creature_species = Arc::new(CreatureSpecies::new(
    &relations.species,
    [(entity, String::from("dog"))],
  ));
  data.relations = relations;

  let judged: Relation<'_> = game.get_relations().find(guard, stray).expect("a relation");
  let reading: GameRelationReading =
    GameRelationReading::of_objects(&game.get_relations(), guard, stray).expect("a reading");

  assert_eq!((reading.value, &reading.level), (judged.value, &judged.level.name));

  let mut console: ServerConsole = ServerConsole::over(game);

  assert_eq!(
    wait_line(&mut console.ask("relations object 1 2")).lines[2..],
    [
      "stalker_1 regards stalker_2: 0 neutral (neutral), as no field decides",
      "stalker_2 regards stalker_1: 0 neutral (neutral), as no field decides",
    ]
  );
}

use xrf_game_console::ConsoleAnswer;
use xrf_game_state::GameState;
use xrf_game_state::fixtures::definition_fixtures::read_definitions;
use xrf_game_state::fixtures::fixture_states::{state, static_data_mut};

use crate::fixtures::fixture_server::wait_line;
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

use std::fmt::Write;

use xrf_game_console::ConsoleAnswer;
use xrf_game_state::GameState;
use xrf_game_state::fixtures::combat_fixtures::armed_state;
use xrf_game_state::fixtures::definition_fixtures::read_definitions;
use xrf_game_state::fixtures::fixture_states::{state, static_data_mut};

use crate::fixtures::fixture_server::wait_line;
use crate::tests::fixtures::ServerConsole;

#[test]
fn sets_facts_by_console_lines_and_lists_them_by_change_and_by_name() {
  let mut definitions: String = String::from("[fact.brought]\ntype = integer\ndefault = 2\n\n[fact.robbed]\n");

  for index in 0..60 {
    let _ = writeln!(definitions, "\n[fact.visited_{index:02}]");
  }

  let mut game: GameState = state();

  static_data_mut(&mut game).facts = read_definitions(&definitions).facts;

  let mut console: ServerConsole = ServerConsole::over(game);
  let mut answer = |line: &str| -> ConsoleAnswer { wait_line(&mut console.ask(line)) };

  assert_eq!(answer("facts list").lines, ["None of the 62 declared facts"]);
  assert_eq!(answer("action set_fact robbed").lines, ["Action set_fact is done"]);
  assert_eq!(answer("action set_fact brought 5").lines, ["Action set_fact is done"]);
  assert_eq!(
    answer("action set_fact brought five"),
    ConsoleAnswer::fail(
      "Not taken: cannot set the fact 'brought': 'five' is no whole number from -2147483648 to 2147483647"
    )
  );
  assert_eq!(
    answer("action set_fact brougt 5"),
    ConsoleAnswer::fail("Not taken: parameter 'fact': nothing declares [fact.brougt]; did you mean 'brought'?")
  );
  assert_eq!(
    answer("facts list").lines,
    ["brought  5, by default 2", "robbed   true, by default false"]
  );
  assert_eq!(
    answer("action set_fact robbed false").lines,
    ["Action set_fact is done"]
  );
  assert_eq!(answer("facts list robbed").lines, ["robbed  false, by default false"]);
  assert_eq!(answer("facts list ed_0").lines.len(), 10);

  let visited: Vec<String> = answer("facts list visited").lines;

  assert_eq!(visited.len(), 51);
  assert_eq!(visited[0], "visited_00  false");
  assert_eq!(visited[50], "10 more facts");
}

#[test]
fn tests_a_condition_over_the_facts_with_the_value_of_each_term() {
  let mut game: GameState = state();

  static_data_mut(&mut game).facts =
    read_definitions("[fact.brought]\ntype = integer\ndefault = 2\n\n[fact.robbed]\n").facts;

  let mut console: ServerConsole = ServerConsole::over(game);
  let mut answer = |line: &str| -> ConsoleAnswer { wait_line(&mut console.ask(line)) };
  let condition: &str = "facts test fact.robbed and not (fact.brought >= 3)";

  assert_eq!(
    answer(condition).lines,
    [
      "Does not hold",
      "fact.robbed            false, reads false",
      "not fact.brought >= 3  true, reads 2",
    ]
  );
  assert_eq!(answer("action set_fact robbed").lines, ["Action set_fact is done"]);
  assert_eq!(answer(condition).lines[0], "Holds");
  assert_eq!(answer("facts test true").lines, ["Holds"]);
  assert_eq!(
    answer("facts test fact.robed or fact.brought"),
    ConsoleAnswer::fail(
      "Not a condition: no definition declares a fact 'robed'; did you mean 'fact.robbed'? (character 1); \
       'fact.brought' is an integer: compare it, as in 'fact.brought > 0' (character 15)"
    )
  );
}

#[test]
fn tests_a_condition_that_asks_functions_of_the_actor() {
  let mut console: ServerConsole = ServerConsole::over(armed_state());
  let mut answer = |line: &str| -> ConsoleAnswer { wait_line(&mut console.ask(line)) };

  assert_eq!(
    answer("facts test is_alive(actor) and health(actor) < 0.5").lines,
    [
      "Does not hold",
      "is_alive(actor)      true, reads true",
      "health(actor) < 0.5  false, reads 1",
    ]
  );
  assert_eq!(
    answer("facts test is_alive(event.subject)"),
    ConsoleAnswer::fail(
      "Not a condition: 'event.subject' is known only to what waits for an event that has one (character 10)"
    )
  );
}

use std::fmt::Write;

use xrf_game_console::ConsoleAnswer;
use xrf_game_state::GameState;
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
  assert_eq!(answer("facts set robbed").lines, ["Fact 'robbed' is true"]);
  assert_eq!(answer("facts set brought 5").lines, ["Fact 'brought' is 5"]);
  assert_eq!(
    answer("facts set brought five"),
    ConsoleAnswer::fail("Not taken: fact 'brought': 'five' is no whole number from -2147483648 to 2147483647")
  );
  assert_eq!(
    answer("facts set brougt 5"),
    ConsoleAnswer::fail("Not taken: no definition declares a fact 'brougt'; did you mean 'brought'?")
  );
  assert_eq!(
    answer("facts list").lines,
    ["brought  5, by default 2", "robbed   true, by default false"]
  );
  assert_eq!(answer("facts set robbed false").lines, ["Fact 'robbed' is false"]);
  assert_eq!(answer("facts list robbed").lines, ["robbed  false, by default false"]);
  assert_eq!(answer("facts list ed_0").lines.len(), 10);

  let visited: Vec<String> = answer("facts list visited").lines;

  assert_eq!(visited.len(), 51);
  assert_eq!(visited[0], "visited_00  false");
  assert_eq!(visited[50], "10 more facts");
}

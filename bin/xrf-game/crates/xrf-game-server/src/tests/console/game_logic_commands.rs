use xrf_game_console::ConsoleAnswer;
use xrf_game_expression::ExpressionRoles;
use xrf_game_objects::ObjectId;
use xrf_game_state::fixtures::definition_fixtures::read_definitions;
use xrf_game_state::fixtures::fixture_states::{state, static_data_mut};
use xrf_game_state::{GameDefinitions, GameState};

use crate::fixtures::fixture_server::wait_line;
use crate::read::logic::game_rule_text::GameRuleText;
use crate::tests::fixtures::ServerConsole;

#[test]
fn lists_the_world_s_rules_and_shows_why_each_fired() {
  let GameDefinitions { facts, rules, .. } = read_definitions(
    "\
[fact.guide]
type = entity

[fact.robbed]

[rule.guide_cured]
if = robbed or guide != none
once = true
do.1 = { action = set_fact, fact = robbed, value = false }
do.2 = { action = set_health, entity = guide, health = 1 }

[rule.mourning]
when.event = death
do.1 = { action = set_fact, fact = robbed }

[rule.night]
when.every = 86400
if = robbed
do.1 = { action = set_fact, fact = robbed }
",
  );
  let mut game: GameState = state();
  let data = static_data_mut(&mut game);

  data.facts = facts;
  data.world_rules = rules;

  let mut console: ServerConsole = ServerConsole::over(game);
  let mut answer = |line: &str| -> ConsoleAnswer { wait_line(&mut console.ask(line)) };

  assert_eq!(answer("logic trace").lines, ["No such rule has fired lately"]);
  assert_eq!(answer("logic rules unknown").lines, ["None of the 3 declared rules"]);
  assert_eq!(answer("facts set robbed").lines, ["Fact 'robbed' is true"]);

  let trace: Vec<String> = answer("logic trace guide").lines;
  let (tick, woken) = trace[0].split_once(": ").expect("a firing");

  assert_eq!(woken, "guide_cured, robbed changed");
  assert_eq!(
    trace[1..],
    [
      "  if robbed: true, reads true",
      "  if guide != none: false, reads none",
      "  do action = set_fact, fact = robbed, value = false: done",
      "  do action = set_health, entity = guide, health = 1: not taken",
    ]
  );
  assert_eq!(
    answer("logic rules").lines,
    [
      format!(
        "guide_cured  when guide or robbed changes, if robbed or guide != none; once, spent; fired at {}",
        tick.to_lowercase()
      ),
      String::from("mourning     at each death"),
      String::from("night        every 86400 s, if robbed"),
    ]
  );
}

#[test]
fn names_everyone_an_event_concerns() {
  let death: ExpressionRoles = ExpressionRoles {
    subject: Some(ObjectId::of_index(7)),
    killer: Some(ObjectId::of_index(3)),
    ..ExpressionRoles::default()
  };

  assert_eq!(GameRuleText::describe_roles(&death), " of 7, killer 3");
  assert_eq!(GameRuleText::describe_roles(&ExpressionRoles::default()), "");
}

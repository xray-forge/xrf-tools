//! `damage events` and `damage table` over a test game.

use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::LoopSession;
use xrf_game_state::fixtures::combat_fixtures::armed_state;
use xrf_game_state::fixtures::fixture_states::player_id;

use crate::fixtures::fixture_damage_history::damage_history;
use crate::fixtures::fixture_server::wait_line;
use crate::read::events::game_damage_events_reading::GameDamageEventsReading;
use crate::tests::fixtures::ServerConsole;

#[test]
fn lists_the_hits_counted_of_one_creature() {
  let mut played: ServerConsole = ServerConsole::running(LoopSession::default());

  played.server.histories.damage = damage_history();

  assert_eq!(played.run("damage events").lines.len(), 3, "of every creature");
  assert_eq!(played.run("damage events 50 1").lines.len(), 2);
  assert_eq!(
    played.run("damage events 987654"),
    ConsoleAnswer::succeed(vec![String::from(GameDamageEventsReading::NOTHING_MATCHED)]),
    "a number past the count's bounds is a creature"
  );
}

#[test]
fn weighs_a_hit_of_every_damage_type_on_the_player_and_hits_nobody() {
  let mut played: ServerConsole = ServerConsole::over(armed_state());
  let mut read = |line: &str| -> ConsoleAnswer { wait_line(&mut played.ask(line)) };
  let whole: ConsoleAnswer = read("damage table");
  let half: ConsoleAnswer = read(&format!("damage table {} head 0.5 0.2", player_id()));

  assert!(!whole.is_failed, "{whole:?}");
  assert!(
    whole.lines[0].ends_with("at health 1.000, by one hit on no bone of power 1.000 and piercing 0.000"),
    "{whole:?}"
  );
  assert_eq!(
    whole.lines.len(),
    1 + armed_state().static_data.damage_types.get_names().iter().count(),
    "a line a type"
  );
  assert!(
    half.lines[0].ends_with("by one hit on head (head) of power 0.500 and piercing 0.200"),
    "{half:?}"
  );
  assert_eq!(read("damage table"), whole, "the hits were only weighed");
}

#[test]
fn refuses_a_table_of_no_creature_of_a_bone_its_body_lacks_and_of_no_power() {
  let mut played: ServerConsole = ServerConsole::over(armed_state());

  for (line, reason) in [
    (String::from("damage table 987654321"), "No such creature"),
    (String::from("damage table tail"), "has no bone 'tail'"),
  ] {
    let answer: ConsoleAnswer = wait_line(&mut played.ask(&line));

    assert!(
      answer.is_failed && answer.lines[0].contains(reason),
      "{line}: {answer:?}"
    );
  }

  assert!(played.run(&format!("damage table {} head -1", player_id())).is_failed);
}

use xrf_game_devtools::DevtoolsTable;
use xrf_game_server::{GameStateMachineListRow, GameStateMachineReading, GameTransitionReading};

use crate::devtools::game_state_machines_panel::GameStateMachinesPanel;

#[test]
fn shows_a_long_condition_whole_in_rows_that_never_widen_the_panel() {
  let condition: String = ["first", "second", "third", "fourth"]
    .map(|name| format!("in_state(quest.{name}_scanner, read)"))
    .join(" and ");
  let reading: GameStateMachineReading = GameStateMachineReading {
    row: GameStateMachineListRow {
      is_quest: false,
      name: String::from("quest"),
      subject: None,
      subjects: None,
      state: Some(String::from("placing")),
      is_finished: false,
      in_state_s: Some(1.0),
    },
    initial: String::from("placing"),
    is_autostart: true,
    states: Vec::new(),
    transitions: vec![GameTransitionReading {
      name: String::from("found"),
      from: Some(String::from("placing")),
      to: String::from("done"),
      waits: Some(String::from("after 5 s")),
      condition: Some(condition.clone()),
      actions: Vec::new(),
      is_waiting: true,
      due_in_s: Some(4.0),
      failing: vec![String::from("in_state(quest.first_scanner, read) reads false")],
      failed: None,
    }],
    reads: Vec::new(),
    starts: Vec::new(),
  };
  let transitions: DevtoolsTable = GameStateMachinesPanel::create_transitions(&reading);
  let taken: Vec<&str> = transitions.get_rows().iter().map(|row| row[3].as_str()).collect();

  assert_eq!(taken.join(" "), format!("after 5 s, if {condition}"));
  assert!(
    taken
      .iter()
      .all(|line| line.chars().count() <= GameStateMachinesPanel::LINE_CHARS),
    "{taken:?}"
  );
  assert_eq!(
    GameStateMachinesPanel::create_missing(&reading).get_rows(),
    [
      ["1", "due in 4.0 s"],
      ["1", "in_state(quest.first_scanner, read) reads false"]
    ]
  );
}

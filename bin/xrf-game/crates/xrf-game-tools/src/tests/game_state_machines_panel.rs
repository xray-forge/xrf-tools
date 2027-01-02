use xrf_game_devtools::DevtoolsTable;
use xrf_game_server::{
  GameQuestObjectiveReading, GameQuestTargetReading, GameStateMachineListRow, GameStateMachineReading,
  GameStateReading, GameTransitionReading,
};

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
      objectives: Some(1),
      objectives_done: Some(0),
    },
    initial: String::from("placing"),
    is_autostart: true,
    states: vec![GameStateReading {
      name: String::from("placing"),
      is_final: false,
      is_current: true,
      rewards: Vec::new(),
      enter: Vec::new(),
      target: None,
      objectives: vec![GameQuestObjectiveReading {
        name: String::from("scanner"),
        target: Some(GameQuestTargetReading {
          name: String::from("zat_place"),
          object: Some(7),
        }),
        is_done: false,
        completion: GameTransitionReading {
          name: String::from("scanner"),
          from: Some(String::from("placing")),
          to: String::from("placing"),
          waits: None,
          condition: Some(String::from("placed")),
          rewards: Vec::new(),
          actions: Vec::new(),
          is_waiting: true,
          due_in_s: None,
          failing: vec![String::from("placed reads false")],
          failed: None,
        },
      }],
    }],
    transitions: vec![GameTransitionReading {
      name: String::from("found"),
      from: Some(String::from("placing")),
      to: String::from("done"),
      waits: Some(String::from("after 5 s")),
      condition: Some(condition.clone()),
      rewards: vec![String::from("30 money")],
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
  assert_eq!(transitions.get_rows()[0][4], "30 money");

  let taken: Vec<&str> = transitions.get_rows().iter().map(|row| row[3].as_str()).collect();

  assert_eq!(taken.join(" "), format!("after 5 s, if {condition}"));
  assert!(
    taken
      .iter()
      .all(|line| line.chars().count() <= GameStateMachinesPanel::LINE_CHARS),
    "{taken:?}"
  );
  assert_eq!(
    GameStateMachinesPanel::create_objectives(&reading).get_rows(),
    [["scanner", "", "zat_place, object 7", "if placed", "placed reads false"]]
  );
  assert_eq!(
    GameStateMachinesPanel::create_missing(&reading).get_rows(),
    [
      ["1", "due in 4.0 s"],
      ["1", "in_state(quest.first_scanner, read) reads false"]
    ]
  );
}

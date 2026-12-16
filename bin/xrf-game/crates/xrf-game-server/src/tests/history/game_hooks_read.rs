use std::sync::Arc;
use std::time::Duration;

use xrf_game_alife::{AlifeEvent, AlifeListener};
use xrf_game_console::ConsoleAnswer;
use xrf_game_hooks::{HookKind, HookListing};
use xrf_game_loop::LoopStepper;
use xrf_game_objects::ObjectRegistry;
use xrf_game_state::GameState;
use xrf_game_state::fixtures::fixture_states::hooked_state;

use crate::read::game_read::GameRead;
use crate::read::hooks::game_hooks_read::GameHooksRead;

/// Splits each line of `answer` into words: point name, kind and default state.
fn split_lines(answer: &ConsoleAnswer) -> Vec<Vec<String>> {
  answer
    .lines
    .iter()
    .map(|line| line.split_whitespace().map(str::to_owned).collect())
    .collect()
}

#[test]
fn says_a_point_a_script_replaced() {
  let mut state: GameState = hooked_state();

  state
    .hooks
    .alife
    .on_switched
    .replace(Arc::new(|_: &ObjectRegistry, _: &AlifeEvent| {}) as Arc<AlifeListener>);

  let stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), state);
  let listed: Vec<HookListing> = GameHooksRead.read(&stepper);
  let replaced: Vec<&str> = listed
    .iter()
    .filter(|listing| !listing.is_default)
    .map(|listing| listing.name.as_str())
    .collect();

  let switched: usize = listed
    .iter()
    .position(|listing| listing.name == "alife.on_switched")
    .expect("the switch point listed");

  assert_eq!(replaced, ["alife.on_switched"]);
  assert_eq!(listed[switched].kind, HookKind::Event);
  assert_eq!(
    split_lines(&GameHooksRead::describe(listed))[switched],
    ["alife.on_switched", "event", "replaced"]
  );
  assert_eq!(GameHooksRead::describe(Vec::new()).lines, ["No hook is resolved"]);
}

use std::sync::Arc;
use std::time::Duration;

use xrf_game_alife::{AlifeEvent, AlifeListener};
use xrf_game_console::{ConsoleAnswer, ConsoleReply};
use xrf_game_hooks::{HookKind, HookListing};
use xrf_game_loop::{GameLoop, LoopSession, LoopStepper};
use xrf_game_objects::ObjectRegistry;

use crate::read::game_read::GameRead;
use crate::read::hooks::game_hooks_read::GameHooksRead;
use crate::spawn::game_start::GameStart;
use crate::state::game_state::GameState;
use crate::tests::fixture_states::{start_loop, state};
use crate::tests::fixtures::{console, run_line, wait_line};
use crate::view::game_camera_manager::GameCameraManager;

/// Creates the test game with every hook the game resolves at start.
fn hooked() -> GameState {
  GameState {
    hooks: GameStart::create_hooks().expect("the game's hooks"),
    ..state()
  }
}

/// Splits each line of `answer` into words: point name, kind and default state.
fn split_lines(answer: &ConsoleAnswer) -> Vec<Vec<String>> {
  answer
    .lines
    .iter()
    .map(|line| line.split_whitespace().map(str::to_owned).collect())
    .collect()
}

#[test]
fn lists_every_point_the_game_registers_in_name_order_with_its_kind() {
  let game: GameLoop<GameState> = start_loop(hooked(), LoopSession::default());
  let camera_manager: Arc<GameCameraManager> = Arc::new(GameCameraManager::default());
  let answer: ConsoleAnswer = wait_line(&mut run_line(&mut console(), Some(&game), &camera_manager, "hooks"));
  let registered: Vec<HookListing> = GameStart::create_hooks().expect("the game's hooks").list();

  assert!(!answer.is_failed, "{answer:?}");
  assert_eq!(
    split_lines(&answer),
    [
      ["CAI_Stalker__BeforeHitCallback", "guard", "default"],
      ["CActor__BeforeHitCallback", "guard", "default"],
      ["CActor_on_jump", "event", "default"],
      ["CActor_on_land", "event", "default"],
      ["CBaseMonster__BeforeHitCallback", "guard", "default"],
      ["alife.can_switch_offline", "guard", "default"],
      ["alife.can_switch_online", "guard", "default"],
      ["alife.on_switched", "event", "default"],
      ["death.can_release", "guard", "default"],
      ["death.loot", "modifier", "default"],
      ["health.hit", "modifier", "default"],
      ["inventory.search", "guard", "default"],
      ["inventory.use", "guard", "default"],
      ["simulation.choose_character", "modifier", "default"],
      ["sound.footstep", "modifier", "default"],
      ["sound.jump", "modifier", "default"],
      ["sound.landing", "modifier", "default"],
      ["weapon.misfire", "modifier", "default"],
    ]
  );
  assert_eq!(answer.lines.len(), registered.len(), "a line a point");
  assert!(
    answer.lines.iter().all(|line| line.len() == answer.lines[0].len()),
    "in columns as wide as their widest: {:?}",
    answer.lines
  );
}

#[test]
fn says_a_point_a_script_replaced() {
  let mut state: GameState = hooked();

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

#[test]
fn answers_no_game_runs_while_the_level_opens() {
  let camera_manager: Arc<GameCameraManager> = Arc::new(GameCameraManager::default());
  let mut reply: ConsoleReply = run_line(&mut console(), None, &camera_manager, "hooks");

  assert!(wait_line(&mut reply).is_failed);
}

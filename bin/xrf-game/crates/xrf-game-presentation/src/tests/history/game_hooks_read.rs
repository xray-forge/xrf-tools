use std::sync::Arc;

use xrf_game_console::{ConsoleAnswer, ConsoleReply};
use xrf_game_hooks::HookListing;
use xrf_game_loop::{GameLoop, LoopSession};
use xrf_game_state::GameState;
use xrf_game_state::fixtures::fixture_states::{hooked_state, resolved_hooks, start_loop};

use crate::fixtures::fixture_console::{run_line, wait_line};
use crate::tests::fixtures::console;
use crate::view::game_camera_manager::GameCameraManager;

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
  let game: GameLoop<GameState> = start_loop(hooked_state(), LoopSession::default());
  let camera_manager: Arc<GameCameraManager> = Arc::new(GameCameraManager::default());
  let answer: ConsoleAnswer = wait_line(&mut run_line(&mut console(), Some(&game), &camera_manager, "hooks"));
  let registered: Vec<HookListing> = resolved_hooks().list();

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
fn answers_no_game_runs_while_the_level_opens() {
  let camera_manager: Arc<GameCameraManager> = Arc::new(GameCameraManager::default());
  let mut reply: ConsoleReply = run_line(&mut console(), None, &camera_manager, "hooks");

  assert!(wait_line(&mut reply).is_failed);
}

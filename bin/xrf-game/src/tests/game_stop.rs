use std::sync::{Arc, Weak};

use xrf_game_loop::{GameLoop, LoopSession, LoopSnapshots};
use xrf_world::WorldHostCamera;

use crate::state::game_frame::GameFrame;
use crate::state::game_state::GameState;
use crate::tests::fixture_states::{start_loop, state};
use crate::view::game_camera_manager::GameCameraManager;
use crate::view::game_view_provider::GameViewProvider;

/// Starts a game loop and returns it with a weak handle on the frames it publishes.
fn start() -> (GameLoop<GameState>, Weak<LoopSnapshots<GameFrame>>) {
  let game_loop: GameLoop<GameState> = start_loop(state(), LoopSession::default());
  let frames: Weak<LoopSnapshots<GameFrame>> = Arc::downgrade(game_loop.get_snapshots());

  (game_loop, frames)
}

#[test]
fn a_stopped_games_loop_ends_its_thread_and_lets_go_of_its_frames() {
  let (game_loop, frames) = start();

  drop(game_loop);

  assert!(
    frames.upgrade().is_none(),
    "the loop thread and the frames it published are gone once the loop drops"
  );
}

#[test]
fn a_view_provider_kept_past_its_game_keeps_the_games_frames_until_it_is_let_go() {
  let (game_loop, frames) = start();
  let provider: GameViewProvider = GameViewProvider::new(
    Arc::clone(game_loop.get_snapshots()),
    Arc::new(GameCameraManager::default()),
    WorldHostCamera::default(),
  );

  drop(game_loop);

  assert!(
    frames.upgrade().is_some(),
    "a provider the world still holds keeps a stopped game's frames, so stopping releases it"
  );

  drop(provider);

  assert!(frames.upgrade().is_none());
}

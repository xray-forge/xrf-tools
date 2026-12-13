//! A save-load round trip puts back everything a save keeps, the view's recoil among it, runs at the ticks it is due
//! to the replay's end, and keeps a failed one's save beside the recording.

use std::path::PathBuf;
use std::sync::Arc;

use xrf_game_combat::ViewState;
use xrf_game_loop::LoopRoundTrip;

use crate::record::game_state_digest::GameStateDigest;
use crate::save::game_save_context::GameSaveContext;
use crate::save::game_save_round_trip::GameSaveRoundTrip;
use crate::state::game_state::GameState;
use crate::tests::fixtures::{player_id, walking_state};

/// A round trip of `state` every `every` ticks to `until`, replaying `recording`.
fn round_trip(state: &GameState, every: u64, until: u64) -> GameSaveRoundTrip {
  GameSaveRoundTrip {
    every,
    until,
    context: Arc::new(GameSaveContext::new(String::from("all"), &state.static_data)),
    level: String::from("floor"),
    recording: PathBuf::from("records").join("walk.jsonl"),
  }
}

#[test]
fn keeps_the_recoil_the_view_was_saved_with() {
  let mut state: GameState = walking_state();

  state
    .world
    .stores
    .views
    .get_mut(player_id(), 0)
    .expect("the player's view")
    .kick((0.05, -0.02));

  let saved: GameStateDigest = GameStateDigest::of(1, &state);

  round_trip(&state, 1, 1)
    .round_trip(1, &mut state)
    .expect("the load puts back the state saved");

  assert_eq!(
    state.world.stores.views.get(player_id()).copied(),
    Some(ViewState {
      pitch: 0.05,
      yaw: -0.02,
    })
  );
  assert_eq!(GameStateDigest::of(1, &state), saved);
}

#[test]
fn runs_at_each_tick_it_is_due_to_the_replays_end_and_keeps_a_failed_save_beside_the_recording() {
  let state: GameState = walking_state();
  let checks: GameSaveRoundTrip = round_trip(&state, 100, 10_725);

  assert_eq!(checks.count(), 107);
  assert_eq!(round_trip(&state, 7, 10_725).count(), 1_532);
  assert_eq!(round_trip(&state, 10_726, 10_725).count(), 0);
  assert_eq!(
    checks.get_kept_path(3_100),
    PathBuf::from("records").join("walk.tick-3100.xrfgs")
  );
}

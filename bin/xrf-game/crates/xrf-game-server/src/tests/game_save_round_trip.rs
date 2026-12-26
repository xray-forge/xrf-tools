//! Save-load round trips of a replay, and the save a failure keeps.

use std::ops::Range;
use std::path::PathBuf;
use std::sync::Arc;

use xrf_game_contract::ViewState;
use xrf_game_loop::LoopRoundTrip;
use xrf_game_state::fixtures::fixture_states::{player_id, walking_state};
use xrf_game_state::{GameState, GameStateDigest};

use crate::fixtures::fixture_saves::save_context;
use crate::save::file::game_save_codec::GameSaveCodec;
use crate::save::file::game_save_round_trip::GameSaveRoundTrip;

fn round_trip(state: &GameState, every: u64, parts: &[Range<u64>]) -> GameSaveRoundTrip {
  GameSaveRoundTrip::new(
    every,
    parts,
    GameSaveCodec {
      context: Arc::new(save_context(&state.static_data)),
    },
    PathBuf::from("records").join("walk.jsonl"),
  )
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
    .kick(0.05, -0.02);

  let saved: GameStateDigest = GameStateDigest::of(1, &state);

  round_trip(&state, 1, &[Range { start: 0, end: 1 }])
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
fn runs_at_each_tick_it_is_due_through_each_part_of_the_replay_and_keeps_a_failed_save_beside_the_recording() {
  let state: GameState = walking_state();
  let checks: GameSaveRoundTrip = round_trip(&state, 100, &[Range { start: 0, end: 10_725 }]);

  assert_eq!(checks.count(), 107);
  assert_eq!(round_trip(&state, 7, &[Range { start: 0, end: 10_725 }]).count(), 1_532);
  assert_eq!(
    round_trip(&state, 10_726, &[Range { start: 0, end: 10_725 }]).count(),
    0
  );
  // The load from tick 5000 back to 3000 repeats the ticks 3001 to 5000 with their round trips.
  assert_eq!(round_trip(&state, 100, &[0..5_000, 3_000..10_725]).count(), 127);
  assert_eq!(
    checks.get_kept_path(3_100),
    PathBuf::from("records").join("walk.tick-3100.xrfgs")
  );
}

//! A save-load round trip puts back everything a save keeps, the view's recoil among it, runs at the ticks it is due
//! through each part of the replay, and keeps a failed one's save beside the recording.

use std::ops::Range;
use std::path::PathBuf;
use std::sync::Arc;

use xrf_build_info::build_info;
use xrf_game_combat::ViewState;
use xrf_game_loop::LoopRoundTrip;

use crate::record::game_state_digest::GameStateDigest;
use crate::save::game_save_codec::GameSaveCodec;
use crate::save::game_save_context::GameSaveContext;
use crate::save::game_save_round_trip::GameSaveRoundTrip;
use crate::state::game_state::GameState;
use crate::tests::fixtures::{player_id, walking_state};

/// A round trip of `state` every `every` ticks over a replay whose parts step over `parts`.
fn round_trip(state: &GameState, every: u64, parts: &[Range<u64>]) -> GameSaveRoundTrip {
  GameSaveRoundTrip::new(
    every,
    parts,
    GameSaveCodec {
      context: Arc::new(GameSaveContext::new(
        String::from("all"),
        &state.static_data,
        &build_info!(),
      )),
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
    .kick((0.05, -0.02));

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
  // A load back from tick 5000 to 3000 steps the ticks 3001 to 5000 again, and their round trips with them.
  assert_eq!(round_trip(&state, 100, &[0..5_000, 3_000..10_725]).count(), 127);
  assert_eq!(
    checks.get_kept_path(3_100),
    PathBuf::from("records").join("walk.tick-3100.xrfgs")
  );
}

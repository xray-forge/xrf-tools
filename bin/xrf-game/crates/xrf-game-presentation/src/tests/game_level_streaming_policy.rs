use std::sync::Arc;

use xrf_game_loop::LoopState;
use xrf_game_state::fixtures::fixture_states::travel_state;
use xrf_game_state::{GameFrame, GameState};
use xrf_streaming::StreamingPriority;

use crate::play::game_level_streaming_policy::GameLevelStreamingPolicy;

// Nearer the level's changer, sooner its loads run; past every band it keeps the priority of a level only kept loaded.
#[test]
fn prioritizes_a_kept_level_by_the_path_to_its_changer() {
  assert_eq!(
    GameLevelStreamingPolicy::prioritize(Some(0.0)),
    StreamingPriority::Highest
  );
  assert_eq!(
    GameLevelStreamingPolicy::prioritize(Some(50.0)),
    StreamingPriority::Highest
  );
  assert_eq!(
    GameLevelStreamingPolicy::prioritize(Some(120.0)),
    StreamingPriority::High
  );
  assert_eq!(
    GameLevelStreamingPolicy::prioritize(Some(300.0)),
    StreamingPriority::Normal
  );
  assert_eq!(
    GameLevelStreamingPolicy::prioritize(Some(301.0)),
    StreamingPriority::Low
  );
  assert_eq!(GameLevelStreamingPolicy::prioritize(None), StreamingPriority::Low);
}

// A priority is chosen once per vertex the player stands nearest, and none for a level off the graph.
#[test]
fn chooses_a_preloaded_levels_priority_only_when_it_changes() {
  let game: GameState = travel_state();
  let frame: GameFrame = game.get_frame();
  let mut policy: GameLevelStreamingPolicy =
    GameLevelStreamingPolicy::new(Arc::clone(&game.static_data.graph), "jupiter");

  assert_eq!(
    policy.choose(&frame),
    Some(StreamingPriority::Highest),
    "beside the changer"
  );
  assert_eq!(policy.choose(&frame), None, "the same vertex");

  let mut unknown: GameLevelStreamingPolicy =
    GameLevelStreamingPolicy::new(Arc::clone(&game.static_data.graph), "unknown");

  assert_eq!(unknown.choose(&frame), None, "a level off the graph");
}

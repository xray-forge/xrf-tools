use std::sync::Arc;

use xrf_game_loop::LoopState;
use xrf_game_state::fixtures::fixture_states::travel_state;
use xrf_game_state::{GameFrame, GameState};
use xrf_streaming::StreamingPriority;

use crate::play::game_level_distances::GameLevelDistances;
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

// Levels are chosen once per vertex the player stands nearest, and again when asked; Zaton's spawn stands beside the
// changer to Jupiter.
#[test]
fn chooses_the_levels_in_reach_once_per_vertex() {
  let game: GameState = travel_state();
  let frame: GameFrame = game.get_frame();
  let mut policy: GameLevelStreamingPolicy = GameLevelStreamingPolicy::new(Arc::clone(&game.static_data.graph));
  let distances: GameLevelDistances = policy.choose(&frame).expect("a first choice");

  assert_eq!(distances.rank("JUPITER"), Some(0), "the nearest, named in any case");
  assert!(distances.find("jupiter").is_some_and(|distance| distance <= 50.0));
  assert!(distances.find("zaton").is_none(), "the level stood on is out");
  assert_eq!(policy.choose(&frame), None, "the same vertex");

  policy.choose_again();

  assert_eq!(policy.choose(&frame), Some(distances), "asked again");
}

// The nearest levels within the preload range are wanted, at most two; one is kept to the farther unload range, while
// no more than one level lies nearer.
#[test]
fn wants_the_nearest_levels_and_keeps_them_to_the_unload_range() {
  let distances: GameLevelDistances = GameLevelDistances {
    levels: vec![
      (String::from("near"), 40.0),
      (String::from("edge"), 350.0),
      (String::from("third"), 400.0),
    ],
  };

  assert_eq!(
    GameLevelStreamingPolicy::list_wanted(&distances).collect::<Vec<&str>>(),
    vec!["near"],
    "past the preload range, not wanted"
  );
  assert!(GameLevelStreamingPolicy::is_kept(&distances, "near"));
  assert!(
    GameLevelStreamingPolicy::is_kept(&distances, "edge"),
    "within the unload range"
  );
  assert!(
    !GameLevelStreamingPolicy::is_kept(&distances, "third"),
    "two levels nearer"
  );
  assert!(!GameLevelStreamingPolicy::is_kept(&distances, "gone"), "out of reach");
}

use std::sync::Arc;

use xrf_game_loop::LoopState;
use xrf_game_settings::GameStreamingSettings;
use xrf_game_state::fixtures::fixture_states::travel_state;
use xrf_game_state::{GameFrame, GameState};
use xrf_streaming::StreamingPriority;

use crate::play::game_level_distance::GameLevelDistance;
use crate::play::game_level_distances::GameLevelDistances;
use crate::play::game_level_streaming_policy::GameLevelStreamingPolicy;

/// The policy over the travel graph with preloading `is_preloading` within `range` meters.
fn policy(is_preloading: bool, range: u32) -> GameLevelStreamingPolicy {
  GameLevelStreamingPolicy::new(
    Arc::clone(&travel_state().static_data.graph),
    &GameStreamingSettings {
      is_preloading,
      preload_range: range,
    },
  )
}

/// Three levels in reach: one near, one past the default range but within 1.5 times it, one farther with two nearer.
fn distances() -> GameLevelDistances {
  GameLevelDistances {
    levels: [("near", 40.0), ("edge", 350.0), ("third", 400.0)]
      .into_iter()
      .map(|(name, distance)| GameLevelDistance {
        name: String::from(name),
        distance,
      })
      .collect(),
  }
}

// Nearer the level's changer, sooner its loads run, by shares of the preload range; past it a level keeps the priority
// of one only kept loaded.
#[test]
fn prioritizes_a_kept_level_by_the_path_to_its_changer_within_the_range() {
  let policy: GameLevelStreamingPolicy = policy(true, 300);

  assert_eq!(policy.prioritize(Some(0.0)), StreamingPriority::Highest);
  assert_eq!(policy.prioritize(Some(50.0)), StreamingPriority::Highest);
  assert_eq!(policy.prioritize(Some(120.0)), StreamingPriority::High);
  assert_eq!(policy.prioritize(Some(300.0)), StreamingPriority::Normal);
  assert_eq!(policy.prioritize(Some(301.0)), StreamingPriority::Low);
  assert_eq!(policy.prioritize(None), StreamingPriority::Low);
  assert_eq!(
    self::policy(true, 600).prioritize(Some(100.0)),
    StreamingPriority::Highest,
    "a range twice as long"
  );
}

// Levels are chosen once per vertex the player stands nearest, and again when asked; the travel state stands the player
// beside the changer to Jupiter.
#[test]
fn chooses_the_levels_in_reach_once_per_vertex() {
  let game: GameState = travel_state();
  let frame: GameFrame = game.get_frame();
  let mut policy: GameLevelStreamingPolicy = policy(true, 300);
  let distances: GameLevelDistances = policy.choose(&frame).expect("a first choice");

  assert_eq!(distances.rank("JUPITER"), Some(0), "the nearest, named in any case");
  assert!(distances.find("jupiter").is_some_and(|distance| distance <= 50.0));
  assert!(distances.find("zaton").is_none(), "the level stood on is out");
  assert_eq!(policy.choose(&frame), None, "the same vertex");

  policy.choose_again();

  assert_eq!(policy.choose(&frame), Some(distances.clone()), "asked again");
  assert_eq!(policy.choose(&frame), None);

  policy.set_settings(&GameStreamingSettings::default());

  assert_eq!(policy.choose(&frame), Some(distances), "the settings changed");
}

// With preloading on, the nearest levels within the range are wanted, at most two, and one is kept to 1.5 times the
// range while no more than one level lies nearer.
#[test]
fn wants_the_nearest_levels_and_keeps_them_to_the_unload_range() {
  let policy: GameLevelStreamingPolicy = policy(true, 300);
  let distances: GameLevelDistances = distances();

  assert_eq!(
    policy.list_wanted(&distances).collect::<Vec<&str>>(),
    vec!["near"],
    "past the range, not wanted"
  );
  assert!(policy.is_kept(&distances, "near"));
  assert!(policy.is_kept(&distances, "edge"), "within 1.5 times the range");
  assert!(!policy.is_kept(&distances, "third"), "two levels nearer");
  assert!(!policy.is_kept(&distances, "gone"), "out of reach");
}

// Off, as by default, no level is wanted and none the policy preloaded is kept.
#[test]
fn preloads_nothing_and_keeps_nothing_while_off() {
  let policy: GameLevelStreamingPolicy = GameLevelStreamingPolicy::new(
    Arc::clone(&travel_state().static_data.graph),
    &GameStreamingSettings::default(),
  );
  let distances: GameLevelDistances = distances();

  assert_eq!(policy.list_wanted(&distances).count(), 0);
  assert!(!policy.is_kept(&distances, "near"));
}

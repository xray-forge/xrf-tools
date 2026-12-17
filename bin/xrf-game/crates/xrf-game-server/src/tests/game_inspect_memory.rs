use std::time::Duration;

use serde_json::{Value, json};
use xrf_game_behaviour::{CreatureMemory, Sense, Stimulus};
use xrf_game_loop::LoopStepper;
use xrf_game_objects::ObjectId;
use xrf_game_state::GameState;
use xrf_game_state::fixtures::fixture_states::{player_id, state};
use xrf_math::glam::Vec3;

use crate::read::game_read::GameRead;
use crate::read::inspect::game_inspect_object::GameInspectObject;
use crate::read::inspect::game_inspect_read::GameInspectRead;
use crate::read::inspect::game_inspect_reading::GameInspectReading;
use crate::read::inspect::game_inspect_target::GameInspectTarget;

/// The stalker struck.
fn struck_id() -> ObjectId {
  ObjectId::of_index(3)
}

/// A striker the registry let go since.
fn released_id() -> ObjectId {
  ObjectId::of_index(4)
}

/// Creates a game 250 ticks of 10 ms on, where `struck_id` remembers a hit of `released_id` at tick 50 and one of the
/// player at tick 200, no one brought online yet.
fn struck() -> LoopStepper<GameState> {
  let mut game: GameState = state();
  let create_hit = |subject: ObjectId, tick: u64, strength: f32| Stimulus {
    subject,
    sense: Sense::Hit,
    tick,
    position: Vec3::new(1.0, 2.0, -3.0),
    strength,
  };

  assert!(game.release(released_id()));
  game.world.stores.memories.insert(
    struck_id(),
    CreatureMemory {
      stimuli: vec![create_hit(released_id(), 50, 0.25), create_hit(player_id(), 200, 0.5)],
    },
    200,
  );

  LoopStepper::at(Duration::from_millis(10), 250, game)
}

/// Reads object `id` from the state of `stepper`.
fn read(stepper: &LoopStepper<GameState>, id: ObjectId) -> GameInspectObject {
  GameInspectRead {
    target: GameInspectTarget::Id(id),
  }
  .read(stepper)
  .object
  .expect("the object stands")
}

#[test]
fn tells_the_newest_first_how_long_ago_each_was_and_a_subject_let_go_by_its_id() {
  let stepper: LoopStepper<GameState> = struck();

  assert_eq!(
    read(&stepper, struck_id()).describe_memory(),
    [
      format!("hit, 0.5 s ago: {} actor", player_id()),
      String::from("  strength 0.50, at x 1.00 y 2.00 z -3.00, tick 200"),
      format!("hit, 2.0 s ago: {}, let go since", released_id()),
      String::from("  strength 0.25, at x 1.00 y 2.00 z -3.00, tick 50"),
    ]
  );
}

#[test]
fn reads_for_agents_what_a_struck_creature_remembers_the_subject_null_once_let_go() {
  let stepper: LoopStepper<GameState> = struck();
  let object: GameInspectObject = read(&stepper, struck_id());
  let reading: Value = serde_json::to_value(GameInspectReading::of(&object)).expect("serialized");

  assert_eq!(
    reading["memory"],
    json!([
      {
        "subjectId": player_id().get_raw(),
        "subject": { "id": player_id().get_raw(), "name": "actor", "isOnline": false },
        "sense": "hit",
        "tick": 200,
        "positionM": [1.0, 2.0, -3.0],
        "strength": 0.5,
      },
      {
        "subjectId": released_id().get_raw(),
        "subject": null,
        "sense": "hit",
        "tick": 50,
        "positionM": [1.0, 2.0, -3.0],
        "strength": 0.25,
      },
    ])
  );
}

#[test]
fn shows_no_memory_of_a_creature_without_one_its_reading_null_and_present() {
  let object: GameInspectObject = read(&struck(), player_id());
  let reading: Value = serde_json::to_value(GameInspectReading::of(&object)).expect("serialized");

  assert!(object.describe_memory().is_empty());
  assert_eq!(reading.get("memory"), Some(&Value::Null));
}

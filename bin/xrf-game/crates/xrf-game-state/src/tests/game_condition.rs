use xrf_game_attributes::{AttributeId, AttributeValues};

use crate::fixtures::fixture_states::{STEP, player_id, state};
use crate::fixtures::sync_test_stepper::SyncTestStepper;
use crate::state::game_state::GameState;

/// Returns the player's current value of stored `attribute`.
fn get_attribute(game: &GameState, attribute: AttributeId) -> f32 {
  AttributeValues::new(
    &game.static_data.attributes,
    game.world.stores.attributes.get(player_id()),
  )
  .get_value(attribute)
}

#[test]
fn the_player_hungers_as_game_time_runs() {
  let mut stepper: SyncTestStepper = SyncTestStepper::new(state);

  stepper.run([], 100);

  let game: &GameState = stepper.get_state();
  let game_seconds: f32 = STEP.as_secs_f32() * 100.0 * game.progress.time.get_clock().factor;
  let expected: f32 = 1.0 - game.static_data.metabolism.satiety_rate * game_seconds;
  let satiety: f32 = get_attribute(game, AttributeId::SATIETY);

  assert!(satiety < 1.0, "the player did not hunger");
  // A hundred small steps round a little apart from one large one.
  assert!((satiety - expected).abs() < 1e-5, "{satiety} is not {expected}");
}

//! A spawn that cannot be built creates nothing.

use xrf_game_loop::{LoopOutcome, LoopState};
use xrf_game_script::{GameActionError, SpawnError};
use xrf_math::glam::Vec3;

use crate::fixtures::definition_fixtures::read_definitions;
use crate::fixtures::fixture_states::{run_action, state, static_data_mut};
use crate::state::game_error::GameError;
use crate::state::game_state::GameState;

#[test]
fn refuses_a_spawn_outside_the_physics_world_or_with_no_configs_to_read_its_section_from() {
  let mut state: GameState = state();

  static_data_mut(&mut state).facts =
    read_definitions("[entity.stalker]\ncreature = stalker\n[creature.stalker]\ntype = stalker\n").facts;

  let count: usize = state.world.objects.get_records().len();
  let position: Vec3 = Vec3::new(1e7, 0.0, 0.0);

  assert_eq!(
    state.apply(run_action(
      "spawn",
      None,
      &[("creature", "stalker"), ("position", "10000000, 0, 0")]
    )),
    LoopOutcome::Refused(GameError::Action(GameActionError::Spawn(SpawnError::OutsidePhysics {
      position
    })))
  );

  assert_eq!(
    state.apply(run_action("spawn", None, &[("creature", "stalker")])),
    LoopOutcome::Refused(GameError::Action(GameActionError::Spawn(SpawnError::NoConfigs)))
  );
  assert_eq!(state.world.objects.get_records().len(), count);
}

//! A spawn that cannot be built creates nothing.

use xrf_game_loop::{LoopOutcome, LoopState};

use crate::fixtures::fixture_states::state;
use crate::state::game_command::GameCommand;
use crate::state::game_error::GameError;
use crate::state::game_spawn_command::GameSpawnCommand;
use crate::state::game_spawn_error::GameSpawnError;
use crate::state::game_state::GameState;
use crate::state::game_world_command::GameWorldCommand;

#[test]
fn refuses_a_spawn_with_no_configs_to_read_its_section_from() {
  let mut state: GameState = state();
  let count: usize = state.world.objects.get_records().len();

  assert_eq!(
    state.apply(GameCommand::World(GameWorldCommand::Spawn(GameSpawnCommand {
      section: String::from("dog_weak"),
    }))),
    LoopOutcome::Refused(GameError::Spawn(GameSpawnError::NoConfigs))
  );
  assert_eq!(state.world.objects.get_records().len(), count);
}

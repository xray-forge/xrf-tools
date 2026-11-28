use xrf_game_alife::AlifeStatus;
use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::LoopStepper;

use crate::console::read::game_console_read::GameConsoleRead;
use crate::state::game_state::GameState;

/// `alife_status`'s read: where A-Life stands over the game's registry.
pub(crate) struct GameAlifeRead;

impl GameConsoleRead for GameAlifeRead {
  type Report = AlifeStatus;

  fn read(self, stepper: &LoopStepper<GameState>) -> AlifeStatus {
    let state: &GameState = stepper.get_state();

    state.progress.alife.get_status(&state.progress.objects)
  }

  fn describe(status: AlifeStatus) -> ConsoleAnswer {
    ConsoleAnswer::succeed(vec![
      format!(
        "{} objects, {} online, {} squads of {} members",
        status.objects, status.online, status.squads, status.members
      ),
      format!(
        "Online within {:.0} m of the actor, offline beyond {:.0} m; the next update in {} ms",
        status.online_distance,
        status.offline_distance,
        status.until_update.as_millis()
      ),
      format!(
        "The last update weighed {} objects, brought {} online and took {} offline, and updated {} offline",
        status.last_switch.swept,
        status.last_switch.went_online,
        status.last_switch.went_offline,
        status.last_schedule.updated
      ),
    ])
  }
}

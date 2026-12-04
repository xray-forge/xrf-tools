use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_error::XrfResult;
use xrf_game_inventory::InventoryCommand;
use xrf_game_movement::MovementCommand;
use xrf_game_platform::PlatformEvent;

use crate::console::flight::game_console_source::GameConsoleSource;
use crate::input::game_binding_press::GameBindingPress;
use crate::input::game_inventory_input::GameInventoryInput;
use crate::layer::game_input_reply::GameInputReply;
use crate::layer::game_layer::GameLayer;
use crate::layer::game_layer_context::GameLayerContext;
use crate::layer::game_player_act::GamePlayerAct;
use crate::layer::game_player_input::GamePlayerInput;
use crate::layer::game_player_situation::GamePlayerSituation;
use crate::layer::game_player_taken::GamePlayerTaken;
use crate::run::game_flow_stage::GameFlowStage;
use crate::run::game_running::GameRunning;
use crate::state::game_command::GameCommand;
use crate::view::game_camera_manager::GameCameraManager;

/// Game itself as the bottom layer, taking what no layer above kept through `GamePlayerInput`. Each frame it checks the
/// loop still steps and plays step events such as footsteps. The player is held while the loading view covers the
/// level, and the control rotation follows a replay.
#[derive(Debug, Default)]
pub(crate) struct GamePlayerLayer {
  input: GamePlayerInput,
}

impl GamePlayerLayer {
  /// Runs `body` on the input with its current `context` situation, then applies its effects, noting each taken command
  /// with the latest frame's tick.
  fn with_situation<T>(
    &mut self,
    context: &mut GameLayerContext<'_>,
    body: impl FnOnce(&mut GamePlayerInput, &GamePlayerSituation<'_>, &mut Vec<GamePlayerAct>) -> T,
  ) -> T {
    let camera_manager: Arc<GameCameraManager> = Arc::clone(context.flow.get_camera_manager());
    let running: Option<&GameRunning> = context.flow.get_running();
    let situation: GamePlayerSituation<'_> = GamePlayerSituation {
      camera_manager: &camera_manager,
      is_held: running.is_some_and(|running| !running.get_pace().is_running()),
      is_replaying: running.is_some_and(|running| running.get_loop().is_replaying()),
      taken: running.and_then(GameRunning::get_latest).map(|frame| GamePlayerTaken {
        tick: frame.tick,
        held: frame.state.held,
      }),
      sensitivity: context.settings.get().input.sensitivity,
      now: Instant::now(),
    };
    let mut acts: Vec<GamePlayerAct> = Vec::new();
    let answer: T = body(&mut self.input, &situation, &mut acts);

    for act in acts {
      match act {
        GamePlayerAct::Send(command) => {
          if let Some(tick) = context.send_player(GameCommand::Movement(command)) {
            self.input.note_sent(&command, tick);
          }
        }
        GamePlayerAct::RunConsole(line) => {
          context.run_console(line, GameConsoleSource::Key);
        }
      }
    }

    answer
  }
}

impl GameLayer<GameLayerContext<'_>> for GamePlayerLayer {
  fn take_event(&mut self, event: &PlatformEvent, context: &mut GameLayerContext<'_>) -> GameInputReply {
    if context.flow.get_stage() == GameFlowStage::Loading {
      return GameInputReply::Unhandled;
    }

    // The screenshot key is the developer layer's, which takes it before this layer whatever holds the input.
    let running: Option<&GameRunning> = context.flow.get_running();
    let press: Option<GameBindingPress> = running.and_then(|running| running.read_input(event));
    let inventory: Option<InventoryCommand> = press
      .zip(running.and_then(GameRunning::get_latest))
      .and_then(|(press, frame)| GameInventoryInput::read(press, &frame.state));

    if let Some(command) = inventory {
      // Refused only as every player command is, or by the inventory, which the loop logs.
      context.send_player(GameCommand::Inventory(command));
    }

    let command: Option<MovementCommand> = press.and_then(GameBindingPress::into_movement);

    self.with_situation(context, |input, situation, acts| {
      input.take(event, command, situation, acts)
    })
  }

  fn release_input(&mut self, at: Duration, context: &mut GameLayerContext<'_>) {
    self.with_situation(context, |input, situation, acts| input.release(at, situation, acts));
  }

  fn update(&mut self, context: &mut GameLayerContext<'_>) -> XrfResult<()> {
    context.flow.follow_replay();
    self.with_situation(context, |input, situation, acts| input.update(situation, acts));

    if let Some(running) = context.flow.get_running_mut() {
      xrf_profiler::scope!("main snapshot read");
      running.check()?;
      running.play_events();
    }

    Ok(())
  }
}

use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_error::XrfResult;
use xrf_game_loop::{LoopEvent, LoopModel};
use xrf_game_platform::PlatformEvent;
use xrf_game_server::{GameFlowStage, GameSimulation};
use xrf_game_state::{GameEvent, GameInventoryModel};

use crate::console::flight::game_console_source::GameConsoleSource;
use crate::input::game_binding_press::GameBindingPress;
use crate::layer::game_input_reply::GameInputReply;
use crate::layer::game_layer::GameLayer;
use crate::layer::game_layer_context::GameLayerContext;
use crate::layer::game_player_act::GamePlayerAct;
use crate::layer::game_player_input::GamePlayerInput;
use crate::layer::game_player_situation::GamePlayerSituation;
use crate::layer::game_player_taken::GamePlayerTaken;
use crate::screen::game_screen::GameScreen;
use crate::view::game_camera_manager::GameCameraManager;

/// Game itself as the bottom layer, taking what no layer above kept through `GamePlayerInput`. Each frame it checks the
/// loop still steps and plays step events such as footsteps. The player is held while the loading view covers the
/// level, and the control rotation follows a replay.
#[derive(Debug, Default)]
pub struct GamePlayerLayer {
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
    let simulation: Option<&GameSimulation> = context.server.get_simulation();
    let inventory: Option<Arc<LoopModel<GameInventoryModel>>> = context
      .flow
      .get_running()
      .and_then(|running| running.get_hud_models().get_inventory());
    let situation: GamePlayerSituation<'_> = GamePlayerSituation {
      camera_manager: &camera_manager,
      is_held: simulation.is_some_and(|simulation| !simulation.get_pace().is_running()),
      is_replaying: simulation.is_some_and(|simulation| simulation.get_loop().is_replaying()),
      taken: simulation
        .and_then(GameSimulation::get_latest)
        .map(|frame| GamePlayerTaken {
          tick: frame.tick,
          held: frame.state.held,
        }),
      inventory: inventory.as_deref().map(|inventory| &inventory.model),
      sensitivity: context.settings.get().input.sensitivity,
      now: Instant::now(),
    };
    let mut acts: Vec<GamePlayerAct> = Vec::new();
    let answer: T = body(&mut self.input, &situation, &mut acts);

    for act in acts {
      match act {
        // Refused only as every player command is, or by the state, which the loop logs.
        GamePlayerAct::Control(control) => {
          if let Some(tick) = context.send_player(control.clone()) {
            self.input.note_sent(&control, tick);
          }
        }
        GamePlayerAct::RunConsole(line) => {
          context.run_console(&line, GameConsoleSource::Key);
        }
        // Only over a game played; while it is open the overlay holds input and closes it.
        GamePlayerAct::OpenInventory => {
          if context.server.get_stage() == GameFlowStage::Playing
            && let Some(running) = context.flow.get_running_mut()
            && let Some(simulation) = context.server.get_simulation()
          {
            running.open_screen(GameScreen::Inventory, simulation);
          }
        }
      }
    }

    answer
  }
}

impl GameLayer<GameLayerContext<'_>> for GamePlayerLayer {
  fn take_event(&mut self, event: &PlatformEvent, context: &mut GameLayerContext<'_>) -> GameInputReply {
    if context.server.get_stage() == GameFlowStage::Loading {
      return GameInputReply::Unhandled;
    }

    // The screenshot key is the overlay's, which takes it before this layer whatever holds the input.
    let press: Option<GameBindingPress> = context.flow.get_running().and_then(|running| running.read_input(event));

    self.with_situation(context, |input, situation, acts| {
      input.take(event, press, situation, acts)
    })
  }

  fn release_input(&mut self, at: Duration, context: &mut GameLayerContext<'_>) {
    self.with_situation(context, |input, situation, acts| input.release(at, situation, acts));
  }

  fn update(&mut self, context: &mut GameLayerContext<'_>) -> XrfResult<()> {
    if let Some(simulation) = context.server.get_simulation() {
      context.flow.follow_replay(simulation);
    }

    self.with_situation(context, |input, situation, acts| input.update(situation, acts));

    let events: Vec<LoopEvent<GameEvent>> = context.server.take_events();

    if let (Some(running), Some(simulation)) = (context.flow.get_running_mut(), context.server.get_simulation()) {
      xrf_profiler::scope!("main snapshot read");
      running.play_events(events, simulation);
    }

    Ok(())
  }
}

use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_error::XrfResult;
use xrf_game_loop::LoopEvent;
use xrf_game_platform::PlatformEvent;
use xrf_game_server::{GameFlowStage, GameSimulation};
use xrf_game_state::GameEvent;

use crate::console::flight::game_console_source::GameConsoleSource;
use crate::input::game_binding_press::GameBindingPress;
use crate::layer::game_input_reply::GameInputReply;
use crate::layer::game_layer::GameLayer;
use crate::layer::game_layer_context::GameLayerContext;
use crate::layer::game_player_act::GamePlayerAct;
use crate::layer::game_player_input::GamePlayerInput;
use crate::layer::game_player_situation::GamePlayerSituation;
use crate::layer::game_player_taken::GamePlayerTaken;
use crate::view::game_camera_manager::GameCameraManager;

/// Bottom layer, which plays the game with the input no layer above kept (`GamePlayerInput`).
///
/// Each frame it checks that the loop still steps and plays the loop's events. A load holds the player as a pause does,
/// and the control rotation follows a replay.
#[derive(Debug, Default)]
pub struct GamePlayerLayer {
  input: GamePlayerInput,
}

impl GamePlayerLayer {
  /// Runs `body` on the input in the current situation of `context`, then applies its effects.
  ///
  /// Each command sent is noted with the latest frame's tick.
  fn with_situation<T>(
    &mut self,
    context: &mut GameLayerContext<'_>,
    body: impl FnOnce(&mut GamePlayerInput, &GamePlayerSituation<'_>, &mut Vec<GamePlayerAct>) -> T,
  ) -> T {
    let camera_manager: Arc<GameCameraManager> = Arc::clone(context.flow.get_camera_manager());
    let simulation: Option<&GameSimulation> = context.server.get_simulation();
    let situation: GamePlayerSituation<'_> = GamePlayerSituation {
      camera_manager: &camera_manager,
      is_held: GamePlayerSituation::is_player_held(
        context.server.get_stage(),
        simulation.map(GameSimulation::get_pace).as_ref(),
      ),
      is_replaying: simulation.is_some_and(|simulation| simulation.get_loop().is_replaying()),
      taken: simulation
        .and_then(GameSimulation::get_latest)
        .map(|frame| GamePlayerTaken {
          tick: frame.tick,
          restores: frame.restores,
          held: frame.state.held,
          is_trigger_held: frame.state.hand.as_ref().is_some_and(|hand| hand.hand.is_working),
          is_sights_held: frame
            .state
            .hand
            .as_ref()
            .is_some_and(|hand| hand.hand.is_aiming || hand.hand.throw.is_some_and(|throw| throw.is_held)),
        }),
      sensitivity: context.settings.get().input.sensitivity,
      now: Instant::now(),
    };
    let mut acts: Vec<GamePlayerAct> = Vec::new();
    let answer: T = body(&mut self.input, &situation, &mut acts);

    for act in acts {
      match act {
        // The loop logs a refusal by the state.
        GamePlayerAct::Control(control) => {
          if let Some(tick) = context.send_player(control.clone()) {
            self.input.note_sent(&control, tick);
          }
        }
        GamePlayerAct::RunConsole(line) => {
          context.run_console(&line, GameConsoleSource::Key);
        }
        // The inventory opens only over a game being played. The overlay then holds the input and closes it.
        GamePlayerAct::OpenInventory => {
          if context.server.get_stage() == GameFlowStage::Playing
            && let Some(running) = context.flow.get_running_mut()
          {
            running.get_screens_mut().open_inventory();
          }
        }
      }
    }

    answer
  }
}

impl GameLayer<GameLayerContext<'_>> for GamePlayerLayer {
  fn take_event(&mut self, event: &PlatformEvent, context: &mut GameLayerContext<'_>) -> GameInputReply {
    // The overlay takes the screenshot key before this layer.
    let press: Option<GameBindingPress> = context.flow.get_running().and_then(|running| running.read_input(event));

    self.with_situation(context, |input, situation, acts| {
      input.take(event, press, situation, acts)
    })
  }

  fn release_input(&mut self, at: Duration, context: &mut GameLayerContext<'_>) {
    self.with_situation(context, |input, situation, acts| input.release(at, situation, acts));
  }

  fn update(&mut self, context: &mut GameLayerContext<'_>) -> XrfResult<()> {
    if let (Some(running), Some(simulation)) = (context.flow.get_running_mut(), context.server.get_simulation()) {
      running.follow_replay(simulation);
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

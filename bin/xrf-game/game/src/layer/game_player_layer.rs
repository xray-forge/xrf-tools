use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_error::XrfResult;
use xrf_game_movement::MovementCommand;
use xrf_game_platform::PlatformEvent;

use crate::console::flight::game_console_asker::GameConsoleAsker;
use crate::input::game_binding_press::GameBindingPress;
use crate::layer::game_input_fate::GameInputFate;
use crate::layer::game_layer::GameLayer;
use crate::layer::game_layer_context::GameLayerContext;
use crate::layer::game_player_act::GamePlayerAct;
use crate::layer::game_player_input::GamePlayerInput;
use crate::layer::game_player_situation::GamePlayerSituation;
use crate::layer::game_player_taken::GamePlayerTaken;
use crate::run::game_flow_stage::GameFlowStage;
use crate::run::game_running::GameRunning;
use crate::state::game_command::GameCommand;
use crate::view::game_viewpoint::GameViewpoint;

/// The game itself as the bottom layer, taking what no layer over it kept, as `GamePlayerInput` makes of it: the
/// actor's look and keys, or a free camera's flight. Each frame the loop is checked for still stepping and what its
/// steps told is played (the player's footsteps). While the loading view covers the level the player is held, and while
/// a recorded session replays the look follows it.
#[derive(Debug, Default)]
pub(crate) struct GamePlayerLayer {
  input: GamePlayerInput,
}

impl GamePlayerLayer {
  /// Runs `body` on the input with what it reads of `context` now, then does what it asked of play: each command sent
  /// and, where the loop took it, noted with the latest frame's tick, so what the actor holds is read with it.
  fn with_situation<T>(
    &mut self,
    context: &mut GameLayerContext<'_>,
    body: impl FnOnce(&mut GamePlayerInput, &GamePlayerSituation<'_>, &mut Vec<GamePlayerAct>) -> T,
  ) -> T {
    let viewpoint: Arc<GameViewpoint> = Arc::clone(context.flow.get_viewpoint());
    let running: Option<&GameRunning> = context.flow.get_running();
    let situation: GamePlayerSituation<'_> = GamePlayerSituation {
      viewpoint: &viewpoint,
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
          context.run_console(line, GameConsoleAsker::Key);
        }
      }
    }

    answer
  }
}

impl GameLayer<GameLayerContext<'_>> for GamePlayerLayer {
  fn take_event(&mut self, event: &PlatformEvent, context: &mut GameLayerContext<'_>) -> GameInputFate {
    if context.flow.get_stage() == GameFlowStage::Loading {
      return GameInputFate::Passed;
    }

    // The screenshot key is the developer layer's, which takes it before this layer whatever holds the input.
    let command: Option<MovementCommand> = context
      .flow
      .get_running()
      .and_then(|running| running.read_input(event))
      .and_then(GameBindingPress::into_movement);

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
      xrf_profiler::scope!("main feed read");
      running.check()?;
      running.play_events();
    }

    Ok(())
  }
}

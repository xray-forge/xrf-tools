use std::time::Duration;

use xrf_error::XrfResult;
use xrf_game_movement::{MovementCommand, MovementInput, MovementInputKind};
use xrf_game_platform::{PlatformEvent, PlatformEventKind};

use crate::layer::game_input_fate::GameInputFate;
use crate::layer::game_layer::GameLayer;
use crate::layer::game_layer_context::GameLayerContext;
use crate::run::game_flow_stage::GameFlowStage;
use crate::state::game_command::GameCommand;

/// The game itself as the bottom layer, taking what no layer over it kept: the mouse turns the look the next drawn
/// frame faces, the keys bound become the loop's movement commands, and each frame the loop is sent the look once it
/// changed, checked for still stepping, and what its steps told is played (the player's footsteps). While the loading
/// view covers the level the player is held, and while a recorded session replays the look follows it. While the loop
/// is held, paused or stepping, it keeps the keys and the mouse and sends the loop nothing, the keys held let go as the
/// hold begins, so the camera stands still.
#[derive(Debug, Default)]
pub(crate) struct GamePlayerLayer {
  /// Whether the loop was held when the layer last moved on.
  was_held: bool,
  /// When the last event offered to it came, on the platform's clock: what a release it sends of its own is stamped.
  last_at: Duration,
}

impl GamePlayerLayer {
  /// Whether the running game's loop is held, paused or stepping; not while none runs.
  fn is_held(context: &GameLayerContext<'_>) -> bool {
    context
      .flow
      .get_running()
      .is_some_and(|running| !running.get_pace().is_running())
  }

  /// The loop's command letting every key go at `at`, as a layer seizing the keyboard asks.
  fn create_release(at: Duration) -> GameCommand {
    GameCommand::Movement(MovementCommand::Input(MovementInput {
      at,
      kind: MovementInputKind::ReleaseAll,
    }))
  }
}

impl GameLayer<GameLayerContext<'_>> for GamePlayerLayer {
  fn take_event(&mut self, event: &PlatformEvent, context: &mut GameLayerContext<'_>) -> GameInputFate {
    self.last_at = event.at;

    if context.flow.get_stage() == GameFlowStage::Loading {
      return GameInputFate::Passed;
    }

    let is_held: bool = Self::is_held(context);

    // The mouse turns the look at once, which the next drawn frame faces; held, the camera stands still.
    if let PlatformEventKind::MouseMoved { dx, dy, .. } = event.kind {
      if !is_held {
        let sensitivity: f32 = context.settings.get().input.sensitivity;

        context.flow.get_look().turn(dx, dy, sensitivity);
      }

      return GameInputFate::Kept;
    }

    let command: Option<MovementCommand> = context.flow.get_running().and_then(|running| running.read_input(event));

    match command {
      Some(command) => {
        if !is_held {
          context.send_player(GameCommand::Movement(command));
        }

        GameInputFate::Kept
      }
      None => GameInputFate::Passed,
    }
  }

  fn release_input(&mut self, at: Duration, context: &mut GameLayerContext<'_>) {
    context.send_player(Self::create_release(at));
  }

  fn update(&mut self, context: &mut GameLayerContext<'_>) -> XrfResult<()> {
    context.flow.follow_replay();

    let is_held: bool = Self::is_held(context);

    // The keys held as the hold begins are let go, taken by the tick the loop next takes, so no move carries on after.
    if is_held && !self.was_held {
      context.send_player(Self::create_release(self.last_at));
    }

    self.was_held = is_held;

    // The view already faces the look the render thread reads; the simulation is sent it whole, once a frame.
    if !is_held && let Some(heading) = context.flow.get_look().take_changed() {
      context.send_player(GameCommand::Movement(MovementCommand::Face(heading)));
    }

    if let Some(running) = context.flow.get_running_mut() {
      running.check()?;
      running.play_events();
    }

    Ok(())
  }
}

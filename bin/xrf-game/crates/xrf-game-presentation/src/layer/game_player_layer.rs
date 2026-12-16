use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_error::XrfResult;
use xrf_game_contract::{MovementInputKind, WeaponCommand};
use xrf_game_loop::{LoopEvent, LoopModel};
use xrf_game_movement::MovementInput;
use xrf_game_platform::PlatformEvent;
use xrf_game_server::{GameFlowStage, GameSimulation};
use xrf_game_state::{GameControl, GameEvent, GameInventoryModel};

use crate::console::flight::game_console_source::GameConsoleSource;
use crate::input::game_binding_press::GameBindingPress;
use crate::input::game_inventory_ask::GameInventoryAsk;
use crate::input::game_inventory_input::GameInventoryInput;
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
  /// Whether the trigger and the sights are held as last sent, let go when the window loses them.
  is_trigger_held: bool,
  is_sights_held: bool,
}

impl GamePlayerLayer {
  /// Sends `command` for the weapon, following what it holds. Refused only as every player command is; one the weapon
  /// in hand cannot take is ignored in the loop.
  fn send_weapon(&mut self, command: WeaponCommand, context: &mut GameLayerContext<'_>) {
    match command {
      WeaponCommand::Fire { is_down } => self.is_trigger_held = is_down,
      WeaponCommand::Aim { is_down } => self.is_sights_held = is_down,
      _ => {}
    }

    context.send_player(GameControl::Weapon(command));
  }

  /// Lets go of the trigger and the sights where held, as X-Ray releases every key when the window loses its input,
  /// since their own releases never arrive.
  fn release_weapon(&mut self, context: &mut GameLayerContext<'_>) {
    if self.is_trigger_held {
      self.send_weapon(WeaponCommand::Fire { is_down: false }, context);
    }

    if self.is_sights_held {
      self.send_weapon(WeaponCommand::Aim { is_down: false }, context);
    }
  }

  /// Runs `body` on the input with its current `context` situation, then applies its effects, noting each taken command
  /// with the latest frame's tick.
  fn with_situation<T>(
    &mut self,
    context: &mut GameLayerContext<'_>,
    body: impl FnOnce(&mut GamePlayerInput, &GamePlayerSituation<'_>, &mut Vec<GamePlayerAct>) -> T,
  ) -> T {
    let camera_manager: Arc<GameCameraManager> = Arc::clone(context.flow.get_camera_manager());
    let simulation: Option<&GameSimulation> = context.server.get_simulation();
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
      sensitivity: context.settings.get().input.sensitivity,
      now: Instant::now(),
    };
    let mut acts: Vec<GamePlayerAct> = Vec::new();
    let answer: T = body(&mut self.input, &situation, &mut acts);

    for act in acts {
      match act {
        GamePlayerAct::Input(input) => {
          if let Some(tick) = context.send_player(GameControl::Input(input)) {
            self.input.note_sent(input, tick);
          }
        }
        GamePlayerAct::Face(heading) => {
          context.send_player(GameControl::Face(heading));
        }
        GamePlayerAct::RunConsole(line) => {
          context.run_console(&line, GameConsoleSource::Key);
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

    let carried: Option<Arc<LoopModel<GameInventoryModel>>> = context
      .flow
      .get_running()
      .and_then(|running| running.get_hud_models().get_inventory());
    let inventory: Option<GameInventoryAsk> =
      press.and_then(|press| GameInventoryInput::read(press, carried.as_ref().map(|carried| &carried.model)));

    match inventory {
      // Refused only as every player command is, or by the inventory, which the loop logs.
      Some(GameInventoryAsk::Control(control)) => {
        context.send_player(control);
      }
      // Only over a game played; while it is open the overlay holds input and closes it.
      Some(GameInventoryAsk::OpenInventory) => {
        if context.server.get_stage() == GameFlowStage::Playing
          && let Some(running) = context.flow.get_running_mut()
          && let Some(simulation) = context.server.get_simulation()
        {
          running.open_screen(GameScreen::Inventory, simulation);
        }

        return GameInputReply::Handled;
      }
      None => {}
    }

    if let Some(command) = press.and_then(GameBindingPress::into_weapon) {
      self.send_weapon(command, context);
    }

    // A lost focus lets the weapon's keys go with the actor's.
    if let Some(MovementInput {
      kind: MovementInputKind::ReleaseAll,
      ..
    }) = press.and_then(GameBindingPress::into_movement)
    {
      self.release_weapon(context);
    }

    self.with_situation(context, |input, situation, acts| {
      input.take(event, press, situation, acts)
    })
  }

  fn release_input(&mut self, at: Duration, context: &mut GameLayerContext<'_>) {
    self.release_weapon(context);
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

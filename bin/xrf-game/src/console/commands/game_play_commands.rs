use std::str::SplitWhitespace;

use xrf_game_console::{ConsoleAnswer, ConsoleCommand, ConsoleRegistry, ConsoleReply};
use xrf_game_state::{GameFileSystem, GameLoadSource, GameRules};

use crate::console::game_console_effect::GameConsoleEffect;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::console::game_console_switch::GameConsoleSwitch;
use crate::read::game_status_read::GameStatusRead;
use crate::read::hooks::game_hooks_read::GameHooksRead;
use crate::run::game_flow_stage::GameFlowStage;

/// Console commands for play as a whole: starting a game from a spawn and stopping it, as X-Ray's `start` and
/// `disconnect`, the menu, quitting, status and hook points.
pub(crate) struct GamePlayCommands;

impl GamePlayCommands {
  /// Line quitting the game.
  pub(crate) const QUIT: &'static str = "quit";

  /// Command starting a new game from a spawn.
  pub(crate) const START: &'static str = "start";

  /// Line stopping the game back to no game.
  pub(crate) const STOP: &'static str = "stop";

  /// Command opening and closing the menu.
  pub(crate) const MENU: &'static str = "menu";

  /// Spawn the menu's Start and New game start from.
  pub(crate) const MENU_SPAWN: &'static str = "all";

  /// Command moving the game played to another level, as X-Ray's `jump_to_level`.
  pub(crate) const JUMP_TO_LEVEL: &'static str = "jump_to_level";

  /// Creates the line starting a new game from `spawn` with a seed from the clock.
  pub(crate) fn create_start_line(spawn: &str) -> String {
    format!("{} {spawn}", Self::START)
  }
  /// Creates the line that opens (`On`), closes (`Off`) or switches (`None`) the menu, as Escape does.
  pub(crate) fn create_menu_line(switch: Option<GameConsoleSwitch>) -> String {
    match switch {
      Some(switch) => format!("{} {}", Self::MENU, switch.get_word()),
      None => String::from(Self::MENU),
    }
  }

  /// Registers play commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(
      ConsoleCommand::new(
        Self::MENU,
        "[on|off]",
        "opens the menu over the game played, holding it paused, or closes it; switches with none, as Escape does. \
         With no game the menu always shows",
        |state: &mut GameConsoleState<'_>, argument: Option<&str>| Self::menu(state, argument),
      )
      .with_argument(GameConsoleSwitch::create_argument()),
    );
    registry.register(ConsoleCommand::new(
      Self::START,
      "<spawn> [seed]",
      "starts a new game from a spawn of the tree's spawns directory, as all, on its actor's level, stopping any game \
       before; the seed keys every random draw, from the clock unless given",
      |state: &mut GameConsoleState<'_>, argument: Option<&str>| Self::start(state, argument.unwrap_or_default()),
    ));
    registry.register(ConsoleCommand::new(
      Self::JUMP_TO_LEVEL,
      "<level>",
      "moves the game played to a level of its game graph, holding it while the level loads; the actor arrives where \
       X-Ray's jump_to_level puts it, on the level's vertex nearest along the graph from where it stands",
      |state: &mut GameConsoleState<'_>, argument: Option<&str>| {
        Self::jump_to_level(state, argument.unwrap_or_default())
      },
    ));
    registry.register(ConsoleCommand::new(
      Self::STOP,
      "",
      "stops the game running or loading, freeing it and its level, back to no game",
      |state: &mut GameConsoleState<'_>, _| {
        state.effects.push(GameConsoleEffect::Stop);

        ConsoleAnswer::succeed(vec![String::from("Stopping the game")])
      },
    ));
    registry.register(ConsoleCommand::new(
      Self::QUIT,
      "",
      "quits the game",
      |state: &mut GameConsoleState<'_>, _| {
        state.effects.push(GameConsoleEffect::Quit);

        ConsoleAnswer::succeed(vec![String::from("Quitting")])
      },
    ));
    registry.register(ConsoleCommand::new(
      "status",
      "",
      "where the game stands: its tick and day, the camera, the objects",
      |state: &mut GameConsoleState<'_>, _| state.ask(GameStatusRead),
    ));
    registry.register(ConsoleCommand::new(
      "hooks",
      "",
      "every hook point the game registered, in name order, with its kind (event, guard, modifier, condition, effect) \
       and whether it holds its default or was replaced",
      |state: &mut GameConsoleState<'_>, _| state.ask(GameHooksRead),
    ));
  }

  /// Runs `menu [on|off]`: over a game played it holds or releases the game under the menu's own reason; with no game
  /// the menu shows already and cannot close; while a game loads it refuses, as the load's view covers the window.
  fn menu(state: &GameConsoleState<'_>, argument: Option<&str>) -> ConsoleReply {
    let switch: Option<GameConsoleSwitch> = match GameConsoleSwitch::read(argument.unwrap_or_default()) {
      Ok(switch) => switch,
      Err(refusal) => return ConsoleReply::Now(refusal),
    };

    match state.flow {
      GameFlowStage::Playing => state.with_pace(|pace| pace.menu(switch)),
      GameFlowStage::Loading => ConsoleReply::Now(ConsoleAnswer::fail(
        "A game loads: the menu opens over it once it plays, and 'stop' ends the load",
      )),
      GameFlowStage::Menu if switch == Some(GameConsoleSwitch::Off) => ConsoleReply::Now(ConsoleAnswer::fail(
        "No game runs: the menu shows until one starts, as with 'start <spawn>'",
      )),
      GameFlowStage::Menu => ConsoleReply::Now(ConsoleAnswer::succeed(vec![String::from(
        "The menu shows: no game runs",
      )])),
    }
  }

  /// Asks play to move the game played to the level `line` names, ignoring case. Refuses with no game played, one
  /// that replays a recording (which enters its own levels), or a name that is none of the game graph's levels.
  fn jump_to_level(state: &mut GameConsoleState<'_>, line: &str) -> ConsoleAnswer {
    let named: &str = line.trim();

    if state.flow != GameFlowStage::Playing {
      return ConsoleAnswer::fail("No game is played: jump_to_level moves a game once it plays");
    }

    if state.game.as_ref().is_some_and(|game| game.game_loop.is_replaying()) {
      return ConsoleAnswer::fail("The game replays a recording, which enters its own levels");
    }

    let Some(level) = state.levels.iter().find(|level| level.eq_ignore_ascii_case(named)) else {
      return ConsoleAnswer::fail(format!(
        "No level was entered: the game graph has no level '{named}'; it has {}",
        state.levels.join(", ")
      ));
    };
    let level: String = level.clone();

    state
      .effects
      .push(GameConsoleEffect::JumpToLevel { level: level.clone() });

    ConsoleAnswer::succeed(vec![format!("Moving to level '{level}'")])
  }

  /// Asks play to start the game `line` names, a spawn and an optional seed, answering the seed it plays. Refuses no
  /// spawn, a name that is no spawn name, a seed that is no number, or extra words.
  fn start(state: &mut GameConsoleState<'_>, line: &str) -> ConsoleAnswer {
    let mut words: SplitWhitespace<'_> = line.split_whitespace();
    let spawn: &str = words.next().unwrap_or_default();

    if let Some(reason) = GameFileSystem::check_spawn_name(spawn) {
      return ConsoleAnswer::fail(format!("No game was started: {reason}"));
    }

    let seed: Option<u64> = match words.next().map(str::parse::<u64>) {
      None => None,
      Some(Ok(seed)) => Some(seed),
      Some(Err(_)) => {
        return ConsoleAnswer::fail("No game was started: the seed is a whole number from 0, as 7");
      }
    };

    if let Some(extra) = words.next() {
      return ConsoleAnswer::fail(format!("'{extra}' is past what start takes: a spawn and a seed"));
    }

    let seed: u64 = seed.unwrap_or_else(GameLoadSource::create_seed);
    let game: GameLoadSource = GameLoadSource::New {
      seed,
      rules: GameRules::default(),
    };

    state.effects.push(GameConsoleEffect::Start {
      spawn: spawn.to_owned(),
      game,
    });

    ConsoleAnswer::succeed(vec![format!(
      "Starting a new game from spawn '{spawn}' with seed {seed}"
    )])
  }
}

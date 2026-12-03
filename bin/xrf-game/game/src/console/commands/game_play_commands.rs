use std::str::SplitWhitespace;

use xrf_game_console::{ConsoleAnswer, ConsoleCommand, ConsoleRegistry};

use crate::console::game_console_effect::GameConsoleEffect;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::host::game_file_system::GameFileSystem;
use crate::read::game_status_read::GameStatusRead;
use crate::read::hooks::game_hooks_read::GameHooksRead;
use crate::session::game_load_source::GameLoadSource;

/// Console commands for play as a whole: starting a game from a spawn and stopping it, as X-Ray's `start` and
/// `disconnect`, quitting, status and hook points.
pub(crate) struct GamePlayCommands;

impl GamePlayCommands {
  /// Line quitting the game.
  pub(crate) const QUIT: &'static str = "quit";

  /// Command starting a new game from a spawn.
  pub(crate) const START: &'static str = "start";

  /// Line stopping the game back to no game.
  pub(crate) const STOP: &'static str = "stop";

  /// Registers play commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(ConsoleCommand::new(
      Self::START,
      "<spawn> [seed]",
      "starts a new game from a spawn of the tree's spawns folder, as all, on its actor's level, stopping any game \
       before; the seed keys every random draw, from the clock unless given",
      |state: &mut GameConsoleState<'_>, argument: Option<&str>| Self::start(state, argument.unwrap_or_default()),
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

    let game: GameLoadSource = GameLoadSource::new_game(seed);
    let GameLoadSource::New { seed } = game;

    state.effects.push(GameConsoleEffect::Start {
      spawn: spawn.to_owned(),
      game,
    });

    ConsoleAnswer::succeed(vec![format!(
      "Starting a new game from spawn '{spawn}' with seed {seed}"
    )])
  }
}

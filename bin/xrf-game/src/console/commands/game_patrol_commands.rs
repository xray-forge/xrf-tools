use std::str::SplitWhitespace;

use xrf_game_console::{ConsoleAnswer, ConsoleCommand, ConsoleRegistry, ConsoleReply};
use xrf_game_navigation::{PatrolCommand, PatrolRouteType};
use xrf_game_state::{GameCommand, GameWorldCommand};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::read::patrol::game_patrol_list_read::GamePatrolListRead;

/// Console commands for creatures' patrol walks. Changes go through the loop, so they are recorded, replayed and
/// refused during replays; the listing reads between ticks.
pub(crate) struct GamePatrolCommands;

impl GamePatrolCommands {
  /// Patrol command, by X-Ray's script method.
  pub(crate) const SET_PATROL_PATH: &'static str = "set_patrol_path";

  /// Patrol listing command.
  pub(crate) const PATROL_LIST: &'static str = "patrol_list";

  /// Registers patrol commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(ConsoleCommand::new(
      Self::SET_PATROL_PATH,
      "<id> [patrol] [continue|stop]",
      "walks an online creature of the level along a spawn patrol from its nearest point, at a dead end turning back \
       (continue, unless said) or stopping; a squad's first member walks it and the others follow in a file behind; \
       with an id alone, stops its walk where it stands",
      |state: &mut GameConsoleState<'_>, argument: Option<&str>| Self::run(state, argument.unwrap_or_default()),
    ));
    registry.register(ConsoleCommand::new(
      Self::PATROL_LIST,
      "[count]",
      "lists the spawn patrols of the actor's level, the nearest first, with their points: 50 unless counted, 200 at \
       most",
      |state: &mut GameConsoleState<'_>, argument: Option<&str>| Self::list(state, argument.unwrap_or_default()),
    ));
  }

  /// Lists the patrols of the actor's level, as many as `line` asks.
  fn list(state: &GameConsoleState<'_>, line: &str) -> ConsoleReply {
    let mut words: SplitWhitespace<'_> = line.split_whitespace();
    let rows: usize = match words.next() {
      None => GamePatrolListRead::ROWS,
      Some(word) => match word.parse::<usize>() {
        Ok(rows) if (1..=GamePatrolListRead::MAX_ROWS).contains(&rows) => rows,
        _ => {
          return ConsoleReply::Now(ConsoleAnswer::fail(format!(
            "'{word}' is no count: give a whole number of patrols from 1 to {}",
            GamePatrolListRead::MAX_ROWS
          )));
        }
      },
    };

    if let Some(word) = words.next() {
      return ConsoleReply::Now(ConsoleAnswer::fail(format!(
        "'{word}' is more than patrol_list takes: a count alone"
      )));
    }

    state.ask(GamePatrolListRead { rows })
  }

  /// Sends the follow or stop `line` asks for to the loop.
  fn run(state: &GameConsoleState<'_>, line: &str) -> ConsoleReply {
    match Self::read_command(line) {
      Ok(command) => {
        let done: String = Self::describe(&command);

        state.send(GameCommand::World(GameWorldCommand::Patrol(command)), &done)
      }
      Err(reason) => ConsoleReply::Now(ConsoleAnswer::fail(reason)),
    }
  }

  /// Parses `line` as `<id> [patrol] [continue|stop]`, or says why it does not read.
  pub(crate) fn read_command(line: &str) -> Result<PatrolCommand, String> {
    let mut words: SplitWhitespace<'_> = line.split_whitespace();
    let Some(id) = words.next() else {
      return Err(String::from(
        "set_patrol_path takes an object's id, then a patrol to walk or nothing to stop: find names them",
      ));
    };
    let Ok(object) = id.parse::<u64>() else {
      return Err(format!("'{id}' is no object id: give the number find shows"));
    };
    let Some(patrol) = words.next() else {
      return Ok(PatrolCommand::Stop { object });
    };
    let route_type: PatrolRouteType = match words.next() {
      None => PatrolRouteType::default(),
      Some(word) => {
        PatrolRouteType::of_name(word).ok_or_else(|| format!("'{word}' is no route type: give continue or stop"))?
      }
    };

    if let Some(word) = words.next() {
      return Err(format!(
        "'{word}' is more than set_patrol_path takes: an id, a patrol and a route type"
      ));
    }

    Ok(PatrolCommand::Follow {
      object,
      patrol: String::from(patrol),
      route_type,
    })
  }

  /// Describes `command` taken.
  fn describe(command: &PatrolCommand) -> String {
    match command {
      PatrolCommand::Follow {
        object,
        patrol,
        route_type,
      } => format!(
        "Object {object} walks patrol '{patrol}', {} at a dead end",
        match route_type {
          PatrolRouteType::Continue => "turning back",
          PatrolRouteType::Stop => "stopping",
        }
      ),
      PatrolCommand::Stop { object } => format!("Object {object} stops its patrol walk"),
    }
  }
}

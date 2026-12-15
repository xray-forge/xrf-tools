use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandAvailability, CommandDeclaration};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_navigation::{PatrolCommand, PatrolRouteType};
use xrf_game_state::{GameCommand, GameWorldCommand};

use crate::console::commands::patrol::game_patrol_commands::GamePatrolCommands;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// What `patrol walk` takes: the creature, the patrol it walks, or none to stop it, and what it does at a dead end.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GamePatrolWalkArguments {
  /// The online creature's id, as find shows it
  pub(crate) id: u64,
  /// The spawn patrol to walk, as patrol list names it; the creature's walk stopped where it stands with none
  pub(crate) patrol: Option<String>,
  /// At a dead end turning back (continue) or stopping; continue unless given
  #[argument(choice, usage = "[continue|stop]")]
  pub(crate) route: Option<PatrolRouteType>,
}

/// `patrol walk <id> [patrol] [continue|stop]`, a verb of the patrol group and X-Ray's `set_patrol_path`: walks a
/// creature along a spawn patrol, or with an id alone stops its walk, through the loop, recorded and refused during
/// replays.
pub(crate) struct GamePatrolWalkCommand;

impl GamePatrolWalkCommand {
  /// The loop's command for `arguments`: a follow where a patrol is named, else a stop.
  fn create_command(arguments: GamePatrolWalkArguments) -> PatrolCommand {
    let object: u64 = arguments.id;

    match arguments.patrol {
      Some(patrol) => PatrolCommand::Follow {
        object,
        patrol,
        route_type: arguments.route.unwrap_or_default(),
      },
      None => PatrolCommand::Stop { object },
    }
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

impl CommandDeclaration for GamePatrolWalkCommand {
  const NAME: &'static str = "walk";
  const GROUP: Option<&'static str> = Some(GamePatrolCommands::PATROL);
  const ABOUT: &'static str = "walks an online creature of the level along a spawn patrol from its nearest point, at a \
    dead end turning back (continue, unless said) or stopping; a squad's first member walks it and the others follow \
    in a file behind; with an id alone, stops its walk where it stands";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Cheat;

  type Arguments = GamePatrolWalkArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GamePatrolWalkCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GamePatrolWalkArguments) -> ConsoleReply {
    let command: PatrolCommand = Self::create_command(arguments);
    let done: String = Self::describe(&command);

    state.send(GameCommand::World(GameWorldCommand::Patrol(command)), &done)
  }
}

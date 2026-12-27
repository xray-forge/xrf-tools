use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_navigation::{PatrolCommand, PatrolRouteType};
use xrf_game_state::{GameCommandKind, GameWorldCommand};

use crate::console::commands::patrol::game_patrol_commands::GamePatrolCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// Arguments of `patrol walk`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GamePatrolWalkArguments {
  /// Id of the online creature, as `find` shows it
  pub(crate) id: u64,
  /// Spawn patrol to walk, as `patrol list` names it; without it, the creature's walk stops where it stands
  pub(crate) patrol: Option<String>,
  /// Behaviour at a dead end: turn back (continue) or stop; continue by default
  #[argument(choice, usage = "[continue|stop]")]
  pub(crate) route: Option<PatrolRouteType>,
}

/// `patrol walk <id> [patrol] [continue|stop]`, X-Ray's `set_patrol_path`: walks a creature along a spawn patrol, or
/// stops its walk when only an id is given. Goes through the loop, so it is recorded, and refused during replays.
pub(crate) struct GamePatrolWalkCommand;

impl GamePatrolWalkCommand {
  /// Creates the loop's command of `arguments`: a walk when a patrol is named, else a stop.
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

  /// Describes a taken `command`.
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
  const ABOUT: &'static str = "walks an online creature of the level along a spawn patrol, from the nearest point. At \
    a dead end it turns back (continue, the default) or stops. A squad follows its first member in a file. Without a \
    patrol, stops the creature's walk where it stands";

  type Availability = Development;
  type Arguments = GamePatrolWalkArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GamePatrolWalkCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GamePatrolWalkArguments) -> ConsoleReply {
    let command: PatrolCommand = Self::create_command(arguments);
    let done: String = Self::describe(&command);

    line.send(GameCommandKind::World(GameWorldCommand::Patrol(command)), &done)
  }
}

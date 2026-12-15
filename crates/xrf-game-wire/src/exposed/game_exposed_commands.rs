use crate::exposed::game_camera_pose_command::GameCameraPoseCommand;
use crate::exposed::game_exposed_command::GameExposedCommand;

/// The catalog of the commands the bridge offers agents as tools of their own, one tool each, in the order it lists
/// them. It is static and in the protocol both sides link, so the bridge lists every tool before any game runs and
/// the game checks a call against the same signature: each command listed is declared here, exposed
/// (`CommandDeclaration::IS_EXPOSED`), and the game registers its run. A call is a `command` request naming the
/// command, answered with the console's lines and, for a command declaring one, its typed answer.
pub struct GameExposedCommands;

impl GameExposedCommands {
  /// Every exposed command, by its tool's name.
  pub const ALL: [GameExposedCommand; 1] = [GameExposedCommand::answering::<GameCameraPoseCommand>("game_pose")];

  /// The command offered as tool `tool`; none for a tool of the bridge's own.
  pub fn find_tool(tool: &str) -> Option<GameExposedCommand> {
    Self::ALL.into_iter().find(|command| command.tool == tool)
  }

  /// The exposed command by its whole name, as a line starts with it (`camera pose`); none for a command not exposed.
  pub fn find(name: &str) -> Option<GameExposedCommand> {
    Self::ALL
      .into_iter()
      .find(|command| command.signature().format_name() == name)
  }

  /// The exposed command a `command` request names (`find`).
  ///
  /// # Errors
  ///
  /// Refuses a name no exposed command has, saying the bridge offers none by it.
  pub fn require(name: &str) -> Result<GameExposedCommand, String> {
    Self::find(name).ok_or_else(|| format!("'{name}' is no command the bridge offers as a tool"))
  }
}

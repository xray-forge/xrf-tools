/// Tool listed for a command the game exposes: `game_pose`, for exposure `pose`, runs `camera pose`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct McpExposedTool {
  /// Tool name: `game_` and the command's exposure.
  pub tool: String,
  /// Whole command name, as a console line starts.
  pub command: String,
}

/// A tool the bridge lists for a command a game exposes: the tool's name, `game_` and the description's `exposure`,
/// and the command's whole name a call runs (`game_pose`, of call `pose`, runs `camera pose`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct McpExposedTool {
  /// The tool's name.
  pub tool: String,
  /// The command's whole name, as a line starts with it.
  pub command: String,
}

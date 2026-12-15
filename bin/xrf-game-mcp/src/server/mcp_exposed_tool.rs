/// A tool the bridge lists for a command a game offers as a tool of its own: the tool's name, the description's
/// `exposure`, and the command's whole name a call runs (`game_pose` runs `camera pose`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct McpExposedTool {
  /// The tool's name.
  pub tool: String,
  /// The command's whole name, as a line starts with it.
  pub command: String,
}

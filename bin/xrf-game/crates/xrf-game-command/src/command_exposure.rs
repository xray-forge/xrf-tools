/// Remote call by which agents run a command with values instead of a console line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CommandExposure {
  /// Name of the call: one lowercase word for what the command does, such as `pose` for `camera pose`, which the bridge
  /// offers as `game_pose`.
  pub call: &'static str,
}

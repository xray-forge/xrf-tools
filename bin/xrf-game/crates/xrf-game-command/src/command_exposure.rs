/// How agents reach a command as a call of its own, with values and no console line between, as its declaration names
/// it: the remote call, a word for what the command does (`pose` for `camera pose`). The game's description carries the
/// call; a remote caller names its own handle for it, the bridge its tool `game_<call>` (`game_pose`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CommandExposure {
  /// The call's name, one lowercase word for what the command does (`pose`).
  pub call: &'static str,
}

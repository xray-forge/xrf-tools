use xrf_env_flags::{EnvFlag, EnvFlags};
use xrf_game_wire::GameEnvironmentVariableDescription;

/// Describes the environment variables the game reads, from the workspace's table of them.
pub(crate) struct GameEnvironmentDescriber;

impl GameEnvironmentDescriber {
  /// Name the environment table lists the game by.
  const READER: &'static str = "xrf-game";

  /// Returns the variables the game reads when it runs, in the table's order.
  pub(crate) fn list() -> Vec<&'static EnvFlag> {
    EnvFlags::list_read_by(Self::READER)
  }

  pub(crate) fn describe() -> Vec<GameEnvironmentVariableDescription> {
    Self::list()
      .into_iter()
      .map(|flag| GameEnvironmentVariableDescription {
        name: String::from(flag.name),
        about: String::from(flag.description),
        takes: flag.value.describe(),
        default: String::from(flag.default),
      })
      .collect()
  }
}

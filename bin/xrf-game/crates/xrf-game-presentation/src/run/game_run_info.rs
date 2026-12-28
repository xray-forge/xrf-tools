use xrf_build_info::BuildInfo;
use xrf_env_flags::EnvFlagReading;
use xrf_machine_info::MachineInfo;

use crate::run::game_run_paths::GameRunPaths;

/// Facts of a run that stay the same until it ends: its build, machine, launch and files.
#[derive(Clone, Debug)]
pub struct GameRunInfo {
  pub build: BuildInfo,
  pub machine: MachineInfo,
  /// Process id, also part of the run's log name.
  pub process: u32,
  /// Process arguments, starting with the executable.
  pub command_line: Vec<String>,
  /// Whether this is a development run (`--development`), the only kind that accepts development commands.
  pub is_development: bool,
  pub paths: GameRunPaths,
  /// Environment variables the game reads that are set. No other variable is kept, since one may hold a secret.
  pub environment: Vec<EnvFlagReading>,
}

use xrf_build_info::{BuildInfo, BuildKind};
use xrf_machine_info::MachineInfo;

use crate::run::game_run_info::GameRunInfo;
use crate::run::game_run_paths::GameRunPaths;

/// Creates the facts of a development run in process 4242 on an unknown machine, with no files or variables.
pub fn create_run_info() -> GameRunInfo {
  GameRunInfo {
    build: BuildInfo {
      version: "0.1.0",
      kind: BuildKind::Local,
      commit: Some("1c84ad228f00"),
      reference: Some("main"),
      is_dirty: true,
      built_at: None,
      target: None,
      rustc: None,
      profile: Some("release"),
      optimization: None,
      run_id: Some("20412"),
    },
    machine: MachineInfo::default(),
    process: 4242,
    command_line: vec![
      String::from("C:\\Games\\X R F\\xrf-game.exe"),
      String::from("--seed"),
      String::from("7"),
    ],
    is_development: true,
    paths: GameRunPaths::default(),
    environment: Vec::new(),
  }
}

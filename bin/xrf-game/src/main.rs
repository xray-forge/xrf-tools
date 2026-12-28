#![doc = include_str!("../README.md")]

use std::process::ExitCode;

use xrf_cpu_check::CpuCheck;
use xrf_game::GameProcess;

fn main() -> ExitCode {
  CpuCheck::report_to_dialog(c"XRF").unwrap_or_else(GameProcess::run)
}

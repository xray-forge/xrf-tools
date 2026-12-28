#![doc = include_str!("../README.md")]

use std::process::ExitCode;

use xrf_cpu_check::CpuCheck;
use xrf_game::GameProcess;

// Linked C++ libraries run their static initialisers before `main`, and may be built for a newer processor.
xrf_cpu_check::check_before_main!(c"XRF");

fn main() -> ExitCode {
  CpuCheck::report_to_dialog(c"XRF").unwrap_or_else(GameProcess::run)
}

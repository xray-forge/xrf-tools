#![doc = include_str!("../README.md")]

mod application;
mod command_registry;
mod docs;

use std::process::ExitCode;

use xrf_cli_core::logging::setup_logger;
use xrf_cpu_check::CpuCheck;

fn main() -> ExitCode {
  CpuCheck::report_to_console("xrf-cli").unwrap_or_else(run)
}

/// The program itself, kept out of `main` so nothing built for a newer processor runs before the check.
#[inline(never)]
fn run() -> ExitCode {
  xrf_profiler::start();

  setup_logger();
  application::run()
}

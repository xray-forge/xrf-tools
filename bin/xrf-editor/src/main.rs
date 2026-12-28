// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![doc = include_str!("../README.md")]

mod application;
mod application_failure;
mod application_foundation;
mod ipc;
mod plugins;
mod window;

use std::process::ExitCode;

use xrf_cpu_check::CpuCheck;
use xrf_logging::ProcessStart;

// Linked C++ libraries run their static initialisers before `main`, and may be built for a newer processor.
xrf_cpu_check::check_before_main!(c"XRF Editor");

fn main() -> ExitCode {
  CpuCheck::report_to_console("XRF Editor").unwrap_or_else(run)
}

/// Runs the application. It is separate from `main`, so no code built for a newer processor runs before the check.
#[inline(never)]
fn run() -> ExitCode {
  xrf_profiler::start();

  ProcessStart::stamp();

  application::run()
}

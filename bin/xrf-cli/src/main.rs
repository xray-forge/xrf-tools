#![doc = include_str!("../README.md")]

mod application;
mod command_registry;
mod docs;

use std::process::ExitCode;

use xrf_cli_core::logging::setup_logger;

fn main() -> ExitCode {
  xrf_profiler::start();

  setup_logger();
  application::run()
}

//! Crash reports of runs that end in a panic, an error or a native crash, or that freeze: the report, its store in
//! `appdata`, the handler, and the monitor process that dumps and reports the run.

pub(crate) mod game_crash_cause;
pub(crate) mod game_crash_context;
pub(crate) mod game_crash_event;
pub(crate) mod game_crash_handler;
pub(crate) mod game_crash_message;
pub(crate) mod game_crash_monitor;
pub(crate) mod game_crash_report;
pub(crate) mod game_crash_reports;
pub(crate) mod game_crash_watch;
pub(crate) mod game_dump_subject;
pub(crate) mod game_first_panic;
pub(crate) mod game_freeze;
pub(crate) mod game_freeze_detector;
pub(crate) mod game_freeze_end;
pub(crate) mod game_frozen_thread;
pub(crate) mod game_gpu_loss;
pub(crate) mod game_gpu_loss_end;
pub(crate) mod game_gpu_watch;

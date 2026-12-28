use std::path::Path;
use std::process::Command;
use std::sync::{Arc, OnceLock};
use std::thread;
use std::time::Duration;

use xrf_crash::CrashClient;
use xrf_error::{XrfError, XrfResult};
use xrf_game_presentation::GameRunContext;

use crate::crash::game_crash_context::GameCrashContext;
use crate::crash::game_crash_monitor::GameCrashMonitor;

/// Watch over a run by its crash monitor, which reports a native crash and writes the dumps.
pub struct GameCrashWatch {
  /// Connection to the monitor, empty until it answers.
  client: Arc<OnceLock<CrashClient>>,
}

impl GameCrashWatch {
  /// Name of the monitor's socket and of the thread.
  const NAME: &'static str = "xrf-game-crash";

  /// Time between two reports of the run to the monitor, so a native crash's report is at most this old.
  const CONTEXT_PERIOD: Duration = Duration::from_secs(1);

  /// Starts the monitor on a thread of its own, so the run does not wait for it, and keeps telling it of `run`. A run
  /// without its monitor goes on, and the log says why.
  pub fn start(run: &Arc<GameRunContext>) -> Self {
    let client: Arc<OnceLock<CrashClient>> = Arc::default();
    let started: Arc<OnceLock<CrashClient>> = Arc::clone(&client);
    let run: Arc<GameRunContext> = Arc::clone(run);

    if let Err(error) = thread::Builder::new()
      .name(String::from(Self::NAME))
      .spawn(move || match Self::connect() {
        Ok(client) => Self::tell(started.get_or_init(|| client), &run),
        Err(error) => log::warn!("Native crashes are not reported: {error}"),
      })
    {
      log::warn!("Native crashes are not reported, since the watch's thread did not start: {error}");
    }

    Self { client }
  }

  /// Writes a dump of this process to `file`, as of the calling thread. A process gets one dump.
  ///
  /// # Errors
  ///
  /// Returns an error when no monitor answers.
  pub fn write_dump(&self, file: &Path) -> XrfResult<()> {
    self
      .client
      .get()
      .ok_or_else(|| XrfError::internal("no crash monitor runs"))?
      .request_dump(file)
  }

  /// Starts this executable again as the monitor.
  fn connect() -> XrfResult<CrashClient> {
    let mut monitor: Command = Command::new(std::env::current_exe()?);

    monitor.arg(GameCrashMonitor::FLAG);

    CrashClient::start(Self::NAME, monitor)
  }

  /// Sends the state of `run` until the monitor is gone.
  fn tell(client: &CrashClient, run: &GameRunContext) {
    loop {
      let sent: XrfResult<()> = serde_json::to_vec(&GameCrashContext::of_run(run))
        .map_err(|error| XrfError::serialization(error.to_string()))
        .and_then(|context| client.send_context(&context));

      if let Err(error) = sent {
        log::warn!("Native crashes are no longer reported: {error}");

        return;
      }

      thread::sleep(Self::CONTEXT_PERIOD);
    }
  }
}

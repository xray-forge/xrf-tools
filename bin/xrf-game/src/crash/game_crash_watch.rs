use std::process::Command;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use xrf_crash::CrashClient;
use xrf_error::{XrfError, XrfResult};
use xrf_game_presentation::GameRunContext;
use xrf_job::ThreadHeartbeat;

use crate::crash::game_crash_context::GameCrashContext;
use crate::crash::game_crash_event::GameCrashEvent;
use crate::crash::game_crash_message::GameCrashMessage;
use crate::crash::game_crash_monitor::GameCrashMonitor;
use crate::crash::game_freeze::GameFreeze;
use crate::crash::game_freeze_detector::GameFreezeDetector;

/// Watch over a run by its crash monitor, which writes the run's dumps, its crash report and those of its freezes.
pub(crate) struct GameCrashWatch {
  link: Arc<Link>,
}

/// Connection of a run to its monitor, shared with the thread that opens it.
struct Link {
  run: Arc<GameRunContext>,
  /// Whether the monitor shows a dialog after a crash.
  is_attended: bool,
  state: Mutex<LinkState>,
  /// Told when the state leaves `Starting`.
  changed: Condvar,
}

enum LinkState {
  Starting,
  Open(Arc<CrashClient>),
  /// No monitor answers, or the run no longer waits for one. It stays so, since the run then reports its end itself and
  /// a late monitor would report it again.
  Closed,
}

impl GameCrashWatch {
  /// Name of the monitor's socket and of the thread.
  const NAME: &'static str = "xrf-game-crash";

  /// Time a run that crashes as it starts waits for its monitor, which takes some 50 ms.
  const START_LIMIT: Duration = Duration::from_secs(2);

  /// Starts the monitor on a thread of its own, so the run does not wait for it, and keeps telling it of `run`. A run
  /// without its monitor goes on, and the log says why. The monitor shows a dialog only for an attended run.
  pub(crate) fn start(run: &Arc<GameRunContext>, is_attended: bool) -> Self {
    let link: Arc<Link> = Arc::new(Link {
      run: Arc::clone(run),
      is_attended,
      state: Mutex::new(LinkState::Starting),
      changed: Condvar::new(),
    });
    let opened: Arc<Link> = Arc::clone(&link);

    if let Err(error) = thread::Builder::new()
      .name(String::from(Self::NAME))
      .spawn(move || Self::watch(&opened))
    {
      link.enter(LinkState::Closed);
      log::warn!("Native crashes are not reported, since the watch's thread did not start: {error}");
    }

    Self { link }
  }

  /// Has the monitor dump this process, as of the calling thread.
  ///
  /// # Errors
  ///
  /// Returns an error when no monitor answers, or when the process has had its dumps.
  pub(crate) fn request_dump(&self) -> XrfResult<()> {
    self.link.get_client()?.request_dump()
  }

  /// Tells the monitor of `event`, and waits until the monitor has acted on it.
  ///
  /// # Errors
  ///
  /// Returns an error when no monitor answers.
  pub(crate) fn tell(&self, event: GameCrashEvent) -> XrfResult<()> {
    self.link.send(&*self.link.get_client()?, event)
  }

  /// Tells the monitor, if it answers already, that the run ended well.
  pub(crate) fn finish(&self) {
    let client: Option<Arc<CrashClient>> = match &*self.link.lock() {
      LinkState::Open(client) => Some(Arc::clone(client)),
      LinkState::Starting | LinkState::Closed => None,
    };

    if let Some(client) = client {
      let _ = self.link.send(&client, GameCrashEvent::Ended);
    }
  }

  /// Starts this executable again as the monitor, and tells it of the run and its freezes until the monitor is gone. A
  /// native crash's report is thus at most [`GameFreezeDetector::PERIOD`] old.
  fn watch(link: &Link) {
    let client: Arc<CrashClient> = match Self::connect() {
      Ok(client) => Arc::new(client),
      Err(error) => {
        link.enter(LinkState::Closed);
        log::warn!("Native crashes are not reported: {error}");

        return;
      }
    };

    // Told first, so that whoever finds the link open finds a monitor that knows the run.
    let mut told: XrfResult<()> = link.send(&client, GameCrashEvent::Running);

    if !link.enter(LinkState::Open(Arc::clone(&client))) {
      return;
    }

    let mut detector: GameFreezeDetector = GameFreezeDetector::default();

    while told.is_ok() {
      thread::sleep(GameFreezeDetector::PERIOD);
      told = match detector.look(ThreadHeartbeat::read_all()) {
        Some(GameCrashEvent::Frozen(freeze)) => link.report_freeze(&client, freeze),
        Some(event) => {
          let sent: XrfResult<()> = link.send(&client, event.clone());

          // Logged last here too.
          match event {
            GameCrashEvent::Spread(freeze) => log::error!("{freeze}"),
            _ => log::warn!("The game went on after its freeze"),
          }

          sent
        }
        None => link.send(&client, GameCrashEvent::Running),
      };
    }

    if let Err(error) = told {
      log::warn!("Native crashes are no longer reported: {error}");
    }
  }

  fn connect() -> XrfResult<CrashClient> {
    let mut monitor: Command = Command::new(std::env::current_exe()?);

    monitor.arg(GameCrashMonitor::FLAG);

    CrashClient::start(Self::NAME, monitor)
  }
}

impl Link {
  fn lock(&self) -> MutexGuard<'_, LinkState> {
    self.state.lock().unwrap_or_else(PoisonError::into_inner)
  }

  /// Leaves `Starting` for `state`, and returns whether the link was still starting.
  fn enter(&self, state: LinkState) -> bool {
    let mut current: MutexGuard<'_, LinkState> = self.lock();
    let is_starting: bool = matches!(*current, LinkState::Starting);

    if is_starting {
      *current = state;
      self.changed.notify_all();
    }

    is_starting
  }

  /// Returns the connection, waiting for a monitor that is starting. One that does not answer in time is given up.
  fn get_client(&self) -> XrfResult<Arc<CrashClient>> {
    let (mut state, _) = self
      .changed
      .wait_timeout_while(self.lock(), GameCrashWatch::START_LIMIT, |state| {
        matches!(state, LinkState::Starting)
      })
      .unwrap_or_else(PoisonError::into_inner);

    if let LinkState::Open(client) = &*state {
      return Ok(Arc::clone(client));
    }

    *state = LinkState::Closed;

    Err(XrfError::internal("no crash monitor answers"))
  }

  /// Has the monitor report `freeze` and dump the run as of the thread that stood still longest.
  fn report_freeze(&self, client: &CrashClient, freeze: GameFreeze) -> XrfResult<()> {
    self.send(client, GameCrashEvent::Frozen(freeze.clone()))?;

    let dumped: XrfResult<()> = freeze
      .threads
      .first()
      .map_or(Ok(()), |thread| client.request_dump_of(thread.id));

    // Logged once the report is safe, since a stuck thread may hold the log.
    log::error!("{freeze} The crash monitor has saved a report of it");

    if let Err(error) = dumped {
      log::warn!("The freeze leaves no dump: {error}");
    }

    Ok(())
  }

  /// Sends `event` with the run's state as it is now.
  fn send(&self, client: &CrashClient, event: GameCrashEvent) -> XrfResult<()> {
    let message: GameCrashMessage = GameCrashMessage {
      context: GameCrashContext::of_run(&self.run, self.is_attended),
      event,
    };
    let message: Vec<u8> = serde_json::to_vec(&message).map_err(|error| XrfError::serialization(error.to_string()))?;

    client.send_message(&message)
  }
}

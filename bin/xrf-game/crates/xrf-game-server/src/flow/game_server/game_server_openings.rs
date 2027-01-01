use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_game_state::GamePauseReason;

use crate::flow::game_server::GameServer;
use crate::flow::game_server_notice::GameServerNotice;
use crate::flow::game_server_opened::GameServerOpened;
use crate::flow::game_simulation::GameSimulation;
use crate::load::game_load_id::GameLoadId;
use crate::load::game_load_parts::GameLoadParts;
use crate::load::game_load_progress::GameLoadProgress;
use crate::load::game_load_stage::GameLoadStage;
use crate::load::game_load_work::GameLoadWork;
use crate::load::opening::game_host_opening::GameHostOpening;
use crate::load::opening::game_opened::GameOpened;
use crate::load::opening::game_opened_session::GameOpenedSession;
use crate::load::opening::game_opening::GameOpening;
use crate::load::opening::game_opening_request::GameOpeningRequest;
use crate::load::opening::game_run_host::GameRunHost;
use crate::session::game_load_request::GameLoadRequest;

impl<P: GameLoadParts> GameServer<P> {
  /// Opens the run's host in the background when there is none, so that a menu can show what the tree defines and the
  /// first game opens sooner. A `Host` or `HostFailed` notice tells its end. A game started meanwhile builds its own,
  /// and this one is kept only if that game is stopped first.
  pub fn open_host(&mut self) {
    if self.host.is_none() && self.host_opening.is_none() && self.load.is_none() {
      self.host_opening = Some(GameHostOpening::start(
        self.tree.clone(),
        self.derived_data.clone(),
        &self.workers,
        self.create_waker(),
      ));
    }
  }

  /// Stops any game, then starts opening `request`, as [`Self::start`] does, and keeps the loads asked meanwhile.
  pub(super) fn begin_opening(&mut self, request: GameLoadRequest, is_failure_fatal: bool) -> GameLoadId {
    self.close();
    self.take_opened_host();

    let progress: Arc<GameLoadProgress> = Arc::new(GameLoadProgress::new(&GameLoadStage::list(self.host.is_none())));
    let name: String = String::from(request.game.get_name());

    log::info!("Opening '{name}'");

    let opening: GameOpening<P> = GameOpening::start(
      GameOpeningRequest {
        load: request,
        host: self.host.clone(),
        build: self.build.clone(),
        derived_data: self.derived_data.clone(),
      },
      &self.workers,
      Arc::clone(&progress),
      self.create_waker(),
    );

    self.is_failure_fatal = is_failure_fatal;

    self.begin_load(GameLoadWork::Opening(opening), name, progress)
  }

  /// Starts the loop of the `opened` game and ends the load's work.
  ///
  /// # Errors
  ///
  /// Returns an error when the loop thread cannot be started.
  pub(crate) fn open(&mut self, opened: GameOpenedSession<P>) -> XrfResult<()> {
    let GameOpenedSession {
      mut session,
      host,
      start,
      level,
      environment,
    } = opened;
    let opened: GameServerOpened<P> = GameServerOpened {
      host: host.parts,
      start,
      level,
      environment,
      heading: session.state.get_player_heading(),
      weapons: Arc::clone(&session.state.static_data.weapons),
      explosions: Arc::clone(&session.state.static_data.explosions),
      projectiles: Arc::clone(&session.state.static_data.projectiles),
      graph: Arc::clone(&session.state.static_data.graph),
    };

    // The loop wakes the server for each frame it publishes, so nothing polls for frames.
    session.loop_session.waker = Some(self.create_waker());

    // Held before its first frame shows, and released as the load settles.
    if self.load.as_ref().is_some_and(|load| !load.is_released) {
      session.loop_session.paused_by.push(GamePauseReason::LOAD);
    }

    self.simulation = Some(GameSimulation::start(session)?);
    self.end_work();
    self.notices.push(GameServerNotice::Opened(Box::new(opened)));

    Ok(())
  }

  /// Takes what the opening sent since the last pump: the run's host, the loading picture and the opened session.
  ///
  /// # Errors
  ///
  /// Returns an error when a game whose failure is fatal did not open, or when its loop did not start.
  pub(super) fn follow_opening(&mut self) -> XrfResult<()> {
    let opened: Vec<GameOpened<P>> = match self.get_work_mut() {
      Some(GameLoadWork::Opening(opening)) => opening.take(),
      _ => Vec::new(),
    };

    for message in opened {
      match message {
        GameOpened::Host(host) => {
          self.host_opening = None;
          self.keep_host(host);
        }
        GameOpened::Picture(picture) => self.notices.push(GameServerNotice::Picture(picture)),
        GameOpened::Session(session) => match *session {
          Ok(opened) => self.open(opened)?,
          Err(error) if self.is_failure_fatal => {
            self.load = None;

            return Err(error);
          }
          Err(error) => {
            // A host still opening would fail for the same reason, or the game has built its own.
            self.host_opening = None;
            self.fail_load(format!("The game did not start: {error}"));
            log::info!("Game load stopped");
          }
        },
      }
    }

    Ok(())
  }

  /// Takes the host opened before any game, once it opened or failed. It waits out a load, which builds its own host.
  pub(super) fn take_opened_host(&mut self) {
    if self.load.is_some() {
      return;
    }

    match self.host_opening.as_ref().and_then(GameHostOpening::take) {
      None => return,
      Some(Ok(host)) => self.keep_host(host),
      Some(Err(error)) => {
        let failure: String = format!("The game's tree did not open: {error}");

        log::error!("{failure}");
        self.notices.push(GameServerNotice::HostFailed(failure));
      }
    }

    self.host_opening = None;
  }

  /// Keeps `host` for every later game and sends a `Host` notice.
  fn keep_host(&mut self, host: GameRunHost<P>) {
    self.notices.push(GameServerNotice::Host(Arc::clone(&host.parts)));
    self.host = Some(host);
  }
}

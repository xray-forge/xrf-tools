use std::path::PathBuf;
use std::sync::Arc;
use std::task::Waker;
use std::time::{Duration, Instant};

use xrf_build_info::BuildInfo;
use xrf_error::XrfResult;
use xrf_game_loop::LoopEvent;
use xrf_game_movement::MovementMode;
use xrf_game_state::{GameEvent, GameLoadRequest, GameLoadSource};
use xrf_job::parallel::ThreadPool;

use crate::console::game_server_effect::GameServerEffect;
use crate::flow::game_flow_stage::GameFlowStage;
use crate::flow::game_server_notice::GameServerNotice;
use crate::flow::game_server_opened::GameServerOpened;
use crate::flow::game_server_wake::GameServerWake;
use crate::flow::game_simulation::GameSimulation;
use crate::load::game_load_hold::GameLoadHold;
use crate::load::game_load_id::GameLoadId;
use crate::load::game_load_parts::GameLoadParts;
use crate::load::game_load_progress::GameLoadProgress;
use crate::load::game_load_stage::GameLoadStage;
use crate::load::opening::game_opened::GameOpened;
use crate::load::opening::game_opened_session::GameOpenedSession;
use crate::load::opening::game_opening::GameOpening;
use crate::load::opening::game_opening_request::GameOpeningRequest;
use crate::load::opening::game_run_host::GameRunHost;

/// The game's flow with no window, pumped on its owner's thread: it opens games on their own threads, with the parts
/// `P` a run showing the game reads beside each load, runs the simulation of the one opened, holds each load unsettled
/// until its view released it (`release`), stops games, joining their loops, and tells its owner what happened in
/// notices. The run's host, built by the first load, is kept for every later game.
pub struct GameServer<P: GameLoadParts> {
  /// The running game's simulation; `None` while none runs. First, so its loop joins before the rest drops.
  simulation: Option<GameSimulation>,
  /// The game opening on its own thread; `None` once it answered, or while none opens.
  opening: Option<GameOpening<P>>,
  /// Hold of the latest load; `None` once it settled or failed, or with no load.
  hold: Option<GameLoadHold>,
  /// Run's host: the mounted tree, configs, materials and the parts' host, kept from the first load that built it.
  host: Option<GameRunHost<P>>,
  /// Loads begun this run, numbering the next.
  loads: u64,
  /// Whether a game that does not open ends the run, as for a bridge's own start, rather than leaving no game.
  is_failure_fatal: bool,
  /// News since the last take, in order.
  notices: Vec<GameServerNotice<P>>,
  /// Loop events taken for a run that shows the game to play; always empty without a view.
  events: Vec<LoopEvent<GameEvent>>,
  /// Tree every game of the run is started on.
  tree: PathBuf,
  /// Movement mode a game started by name plays in.
  mode: MovementMode,
  /// Build the run names, which every game's saves name.
  build: BuildInfo,
  /// Pool the loads read on.
  pool: Arc<ThreadPool>,
  /// Woken by the loads and the loop, passing each wake on to the run's own waker.
  wake: Arc<GameServerWake>,
}

impl<P: GameLoadParts> GameServer<P> {
  /// Creates the server with no game, starting games on `tree` in movement `mode` by `build` with reads on `pool`.
  /// Its loads and loops wake whoever waits on it (`wait`) and `waker`.
  pub fn new(tree: PathBuf, mode: MovementMode, build: BuildInfo, pool: Arc<ThreadPool>, waker: Waker) -> Self {
    Self {
      simulation: None,
      opening: None,
      hold: None,
      host: None,
      loads: 0,
      is_failure_fatal: false,
      notices: Vec::new(),
      events: Vec::new(),
      tree,
      mode,
      build,
      pool,
      wake: Arc::new(GameServerWake::new(waker)),
    }
  }

  /// Creates the request of unrecorded `game` from spawn `name` on the run's tree in its movement mode.
  pub(crate) fn create_request(&self, name: &str, game: GameLoadSource) -> GameLoadRequest {
    GameLoadRequest {
      tree: self.tree.clone(),
      spawn: name.to_owned(),
      game,
      mode: self.mode,
      recording: None,
      is_paused: false,
    }
  }

  /// Stops any game, then starts opening `request`, held until released (`release`), or at once with no view. A game
  /// that does not open ends the run when `is_failure_fatal` (`pump` fails), else it leaves no game, told as `Failed`.
  ///
  /// # Errors
  ///
  /// Returns an error when the load thread cannot be started.
  pub fn start(&mut self, request: GameLoadRequest, is_failure_fatal: bool) -> XrfResult<GameLoadId> {
    self.stop();

    let load: GameLoadId = GameLoadId::new(self.loads);
    let progress: Arc<GameLoadProgress> = Arc::new(GameLoadProgress::new(&GameLoadStage::list(self.host.is_none())));
    let name: String = request.spawn.clone();

    self.loads += 1;
    log::info!("Starting a new game from spawn '{name}'");

    let started: Instant = Instant::now();

    self.opening = Some(GameOpening::start(
      GameOpeningRequest {
        load: request,
        host: self.host.clone(),
        build: self.build.clone(),
      },
      Arc::clone(&self.pool),
      Arc::clone(&progress),
      self.create_waker(),
    )?);

    let mut hold: GameLoadHold = GameLoadHold::new(load);

    // A run with no view shows no load, so nothing of its own holds the game.
    if !P::HAS_VIEW {
      hold.release(load);
    }

    self.hold = Some(hold);
    self.is_failure_fatal = is_failure_fatal;
    self.notices.push(GameServerNotice::Loading {
      load,
      name,
      progress,
      started,
    });

    Ok(load)
  }

  /// Stops any game, then starts `game` from spawn `spawn` on the run's tree, as `start` asks; a load that cannot
  /// start is logged, leaving no game.
  pub fn start_spawn(&mut self, spawn: &str, game: GameLoadSource) {
    let request: GameLoadRequest = self.create_request(spawn, game);

    if let Err(error) = self.start(request, false) {
      log::error!("The game from spawn '{spawn}' did not start: {error}");
    }
  }

  /// Stops the game running or loading, joining its loop, back to no game, told as `Stopped`; nothing with no game. A
  /// run showing the game lets its view go of the level first. A load stopped finishes alone on its thread, its result
  /// discarded.
  pub fn stop(&mut self) {
    // A hold standing with no opening is a load whose failure ended the run.
    let is_loading: bool = self.opening.take().is_some() | self.hold.take().is_some();

    self.events.clear();

    match self.simulation.take() {
      Some(simulation) => {
        drop(simulation);
        log::info!("Game stopped");
      }
      None if is_loading => log::info!("Game load stopped"),
      None => return,
    }

    self.notices.push(GameServerNotice::Stopped);
  }

  /// Applies `effect` when it is the server's own (a start or a stop), handing back any other for its runner.
  pub fn apply(&mut self, effect: GameServerEffect) -> Option<GameServerEffect> {
    match effect {
      GameServerEffect::Start { spawn, game } => self.start_spawn(&spawn, game),
      GameServerEffect::Stop => self.stop(),
      effect => return Some(effect),
    }

    None
  }

  /// Releases the hold of `load`, as its view ended or gave way; the load settles once its game opened too. A release
  /// of a load stopped, failed or replaced is ignored.
  pub fn release(&mut self, load: GameLoadId) {
    if self.hold.as_mut().is_some_and(|hold| hold.release(load)) {
      self.hold = None;
    }
  }

  /// Takes the opening's news, starting the loop of a game opened, then follows the running game: a replay that reached
  /// its end, the loop's status and, for a run that shows the game, its events (`take_events`).
  ///
  /// # Errors
  ///
  /// Returns an error when a game whose failure is fatal did not open, or a loop did not start or stopped stepping.
  pub fn pump(&mut self) -> XrfResult<()> {
    let opened: Vec<GameOpened<P>> = self.opening.as_ref().map(GameOpening::take).unwrap_or_default();

    for message in opened {
      match message {
        GameOpened::Host(host) => {
          self.notices.push(GameServerNotice::Host(Arc::clone(&host.parts)));
          self.host = Some(host);
        }
        GameOpened::Picture(picture) => self.notices.push(GameServerNotice::Picture(picture)),
        GameOpened::Session(session) => {
          self.opening = None;

          match *session {
            Ok(opened) => self.open(opened)?,
            Err(error) if self.is_failure_fatal => return Err(error),
            Err(error) => self.fail(format!("The game did not start: {error}")),
          }
        }
      }
    }

    let Some(simulation) = &mut self.simulation else {
      return Ok(());
    };

    if let Some(verdict) = simulation.take_ended_replay() {
      self.notices.push(GameServerNotice::Replayed(verdict));
    }

    simulation.check()?;

    let events: Vec<LoopEvent<GameEvent>> = simulation.take_events();

    if P::HAS_VIEW {
      self.events.extend(events);
    }

    Ok(())
  }

  /// Starts the loop of the game `opened`, waking this server to each frame it publishes, and ends the load's part of
  /// its hold.
  ///
  /// # Errors
  ///
  /// Returns an error when the loop thread cannot be started.
  fn open(&mut self, opened: GameOpenedSession<P>) -> XrfResult<()> {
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
    };

    // The loop wakes its runner to each frame it publishes, rather than be looked at.
    session.loop_session.waker = Some(self.create_waker());
    self.simulation = Some(GameSimulation::start(session)?);

    if self.hold.as_mut().is_some_and(GameLoadHold::end) {
      self.hold = None;
    }

    self.notices.push(GameServerNotice::Opened(Box::new(opened)));

    Ok(())
  }

  /// Ends a load that failed for `failure`, logged and told, with no game; its hold ends unreleased.
  fn fail(&mut self, failure: String) {
    log::error!("{failure}");
    log::info!("Game load stopped");
    self.hold = None;
    self.notices.push(GameServerNotice::Failed(failure));
  }

  /// Waits until the server has news, or `timeout`, whichever comes first: a load's message or a loop's frame.
  pub fn wait(&self, timeout: Duration) {
    self.wake.wait(timeout);
  }

  /// Takes the notices since the last take, in order.
  pub fn take_notices(&mut self) -> Vec<GameServerNotice<P>> {
    std::mem::take(&mut self.notices)
  }

  /// Takes the loop's events the pumps took since the last take, in order, for a run that shows the game to play;
  /// always empty without a view, the simulation having logged and kept them.
  pub fn take_events(&mut self) -> Vec<LoopEvent<GameEvent>> {
    std::mem::take(&mut self.events)
  }

  /// Returns the flow stage: loading while a load holds the game, else playing or no game.
  pub fn get_stage(&self) -> GameFlowStage {
    if self.hold.is_some() {
      GameFlowStage::Loading
    } else if self.simulation.is_some() {
      GameFlowStage::Playing
    } else {
      GameFlowStage::Menu
    }
  }

  /// Returns the running game's simulation, held by a load or played; `None` while it opens or none runs.
  pub fn get_simulation(&self) -> Option<&GameSimulation> {
    self.simulation.as_ref()
  }

  /// Returns the running game's simulation, to move it to a level or take over a save put in place.
  pub fn get_simulation_mut(&mut self) -> Option<&mut GameSimulation> {
    self.simulation.as_mut()
  }

  /// Returns the run's host once a load built it, kept over the menu and every later game.
  pub fn get_host(&self) -> Option<&GameRunHost<P>> {
    self.host.as_ref()
  }

  /// Returns the pool the loads read on.
  pub fn get_pool(&self) -> &Arc<ThreadPool> {
    &self.pool
  }

  /// Creates a waker of this server, which a load or loop wakes it with.
  pub fn create_waker(&self) -> Waker {
    Waker::from(Arc::clone(&self.wake))
  }
}

use std::path::PathBuf;
use std::sync::Arc;
use std::task::Waker;
use std::time::Duration;

use xrf_build_info::BuildInfo;
use xrf_cache::{AppCache, DerivedDataCache};
use xrf_error::XrfResult;
use xrf_game_loop::{LoopEvent, LoopStatus};
use xrf_game_movement::MovementMode;
use xrf_game_state::{GameEvent, NewGameOptions};
use xrf_streaming::LoadWorkers;

use crate::console::game_server_effect::GameServerEffect;
use crate::flow::game_flow_stage::GameFlowStage;
use crate::flow::game_server_notice::GameServerNotice;
use crate::flow::game_server_wake::GameServerWake;
use crate::flow::game_simulation::GameSimulation;
use crate::load::game_load::GameLoad;
use crate::load::game_load_id::GameLoadId;
use crate::load::game_load_parts::GameLoadParts;
use crate::load::game_load_work::GameLoadWork;
use crate::load::opening::game_host_opening::GameHostOpening;
use crate::load::opening::game_run_host::GameRunHost;
use crate::load::preload::game_preload::GamePreload;
use crate::save::game_server_saves::GameServerSaves;
use crate::session::game_level_loader::GameLevelLoader;
use crate::session::game_load_request::GameLoadRequest;
use crate::session::game_load_source::GameLoadSource;

mod game_server_loads;
mod game_server_openings;
mod game_server_restores;
mod game_server_travels;

/// Game server with no window, pumped on its owner's thread. It opens and stops games, runs the simulation of the open
/// one, moves it between levels, preloads levels and restores saves.
///
/// Loads read on worker threads, with the view parts `P` read beside each. Every load but a seamless level change
/// holds the loop until its view releases it through `release`, so nothing happens that the player cannot see, except
/// in a developer's step. The owner learns of every change through notices. The run's host, built by the first load or
/// before it (`open_host`), and its saves are kept for every later game.
pub struct GameServer<P: GameLoadParts> {
  /// Simulation of the running game; `None` while none runs. Declared first, so its loop joins before the rest drops.
  simulation: Option<GameSimulation>,
  /// Load in progress; `None` once it settled or failed.
  load: Option<GameLoad<P>>,
  /// Preloads in progress, one per level.
  preloads: Vec<GamePreload<P>>,
  /// Host of the run, kept once built, by the first load or before it.
  host: Option<GameRunHost<P>>,
  /// Host opening before any game; `None` when none does.
  host_opening: Option<GameHostOpening<P>>,
  /// Saves of the run; `None` for a run that keeps none.
  saves: Option<GameServerSaves>,
  /// Cache of data derived from level files, kept between runs; `None` for a run that keeps none.
  derived_data: Option<Arc<dyn DerivedDataCache>>,
  /// Loads begun this run, also the id of the next.
  loads: u64,
  /// Whether a game that does not open ends the run instead of leaving it with no game.
  is_failure_fatal: bool,
  /// Notices since the last take, in order.
  notices: Vec<GameServerNotice<P>>,
  /// Loop events for a run that shows the game; always empty without a view.
  events: Vec<LoopEvent<GameEvent>>,
  /// Tree every game of the run starts on.
  tree: PathBuf,
  /// Movement mode of games started by name.
  mode: MovementMode,
  /// Build named in the saves.
  build: BuildInfo,
  /// Workers the loads read on, shared with the view, so their reads share one queue.
  workers: LoadWorkers,
  /// Wake the loads and the loop use, which passes each one on to the run's own waker.
  wake: Arc<GameServerWake>,
}

impl<P: GameLoadParts> GameServer<P> {
  /// Creates the server with no game. Games start on `tree` in movement `mode`, their saves name `build`, and loads
  /// read on `workers`. Loads and loops wake `wait` and `waker`.
  pub fn new(tree: PathBuf, mode: MovementMode, build: BuildInfo, workers: LoadWorkers, waker: Waker) -> Self {
    Self {
      simulation: None,
      load: None,
      preloads: Vec::new(),
      host: None,
      host_opening: None,
      saves: None,
      derived_data: None,
      loads: 0,
      is_failure_fatal: false,
      notices: Vec::new(),
      events: Vec::new(),
      tree,
      mode,
      build,
      workers,
      wake: Arc::new(GameServerWake::new(waker)),
    }
  }

  /// Sets the run's saves.
  pub fn with_saves(mut self, saves: GameServerSaves) -> Self {
    self.saves = Some(saves);
    self
  }

  /// Keeps data derived from level files in `cache`, so a level loaded before restores its collision instead of
  /// building it.
  pub fn with_cache(mut self, cache: &AppCache) -> Self {
    self.derived_data = Some(cache.open_derived_data(GameLevelLoader::LEVEL_STORE));
    self
  }

  /// Creates the request of an unrecorded `game`, on the run's tree and in its movement mode.
  pub(crate) fn create_request(&self, game: GameLoadSource) -> GameLoadRequest {
    GameLoadRequest {
      tree: self.tree.clone(),
      game,
      mode: self.mode,
      recording: None,
      is_paused: false,
    }
  }

  /// Stops any game, then starts opening `request`. When the game does not open, `pump` fails if `is_failure_fatal`;
  /// otherwise the server is left with no game and sends a `Failed` notice. Loads asked before it are abandoned.
  pub fn start(&mut self, request: GameLoadRequest, is_failure_fatal: bool) -> GameLoadId {
    self.abandon_reads();

    self.begin_opening(request, is_failure_fatal)
  }

  /// Stops any game, then starts a new one with `options` on the run's tree. Its definitions give what they leave out.
  pub fn start_new(&mut self, options: NewGameOptions) {
    let request: GameLoadRequest = self.create_request(GameLoadSource::New(options));

    self.start(request, false);
  }

  /// Returns whether the running game replays a recording, which takes levels and loads only where the recording did.
  fn is_replaying(&self) -> bool {
    self
      .simulation
      .as_ref()
      .is_some_and(|simulation| simulation.get_loop().is_replaying())
  }

  /// Stops the running or loading game, joins its loop and sends a `Stopped` notice. Does nothing with no game. A
  /// stopped load finishes on its thread and its result is discarded; an unfinished restore replies that it was
  /// abandoned.
  ///
  /// A save of the game still being written is waited for first, since it needs the loop's snapshot and the view's
  /// frame. Loads asked before it are abandoned.
  pub fn stop(&mut self) {
    self.abandon_reads();
    self.close();
  }

  /// Abandons the loads asked and not yet begun.
  fn abandon_reads(&mut self) {
    if let Some(saves) = &mut self.saves {
      saves.abandon_reads();
    }
  }

  /// Stops the game or load as [`Self::stop`] does, and keeps the loads asked meanwhile.
  fn close(&mut self) {
    let load: Option<GameLoad<P>> = self.load.take();
    let is_loading: bool = load.is_some();

    self.preloads.clear();
    self.events.clear();

    if let Some(GameLoadWork::Restore(restore)) = load.and_then(|load| load.work) {
      restore.abandon();
    }

    match self.simulation.take() {
      Some(simulation) => {
        if let Some(saves) = &self.saves {
          saves.finish_writing();
        }

        drop(simulation);
        log::info!("Game stopped");
      }
      None if is_loading => log::info!("Game load stopped"),
      None => return,
    }

    self.notices.push(GameServerNotice::Stopped);
  }

  /// Applies `effect` and logs a refusal. Returns a quit or a command to follow, which its runner applies.
  pub fn apply(&mut self, effect: GameServerEffect) -> Option<GameServerEffect> {
    match effect {
      GameServerEffect::Start { options } => self.start_new(options),
      GameServerEffect::Stop => {
        self.stop();

        // A load stopped before it built the host leaves its menu without one.
        if P::HAS_VIEW {
          self.open_host();
        }
      }
      GameServerEffect::JumpToLevel { level } => {
        if let Err(error) = self.travel(&level) {
          log::error!("The game did not move to level '{level}': {error}");
        }
      }
      GameServerEffect::PreloadLevel { level } => {
        if let Err(error) = self.preload(&level) {
          log::error!("The level '{level}' was not preloaded: {error}");
        }
      }
      GameServerEffect::Quit | GameServerEffect::Follow { .. } => return Some(effect),
    }

    None
  }

  /// Advances the server: loads the saves read, each once the loop answered the one before, takes what the opening
  /// sent, then updates the running game's events, replay, load and preloads.
  ///
  /// # Errors
  ///
  /// Returns an error when a game whose failure is fatal did not open, or when a loop did not start or stopped without
  /// a replay verdict.
  pub fn pump(&mut self) -> XrfResult<()> {
    while !self.is_restoring()
      && let Some(read) = self.saves.as_ref().and_then(GameServerSaves::take_read)
    {
      self.load_read(read);
    }

    self.take_opened_host();
    self.follow_opening()?;

    let Some(simulation) = &mut self.simulation else {
      return Ok(());
    };

    // Read before the verdict: a stopped loop sets its verdict first, if it reached one.
    let status: LoopStatus = simulation.get_status();

    match simulation.take_ended_replay() {
      // The verdict ends the run, so a fault in the ticks past the recording's end waits for the next pump.
      Some(verdict) => self.notices.push(GameServerNotice::Replayed(verdict)),
      None => status.check()?,
    }

    let events: Vec<LoopEvent<GameEvent>> = simulation.take_events();

    if P::HAS_VIEW {
      self.events.extend(events);
    }

    self.advance_load();
    self.advance_preloads();
    self.follow_replay();

    Ok(())
  }

  /// Waits until a load sends a message, the loop publishes a frame, or `timeout` passes.
  pub fn wait(&self, timeout: Duration) {
    self.wake.wait(timeout);
  }

  /// Takes the notices since the last take, in order.
  pub fn take_notices(&mut self) -> Vec<GameServerNotice<P>> {
    std::mem::take(&mut self.notices)
  }

  /// Takes the loop's events since the last take, in order; always empty without a view.
  pub fn take_events(&mut self) -> Vec<LoopEvent<GameEvent>> {
    std::mem::take(&mut self.events)
  }

  /// Returns the stage of the flow. A seamless level change counts as playing.
  pub fn get_stage(&self) -> GameFlowStage {
    if self.load.as_ref().is_some_and(|load| load.kind.is_holding()) {
      GameFlowStage::Loading
    } else if self.simulation.is_some() {
      GameFlowStage::Playing
    } else {
      GameFlowStage::Menu
    }
  }

  /// Returns whether a load runs, including a seamless level change.
  pub fn is_loading(&self) -> bool {
    self.load.is_some()
  }

  /// Returns the simulation of the running game, held by a load or not; `None` while a game opens or none runs.
  pub fn get_simulation(&self) -> Option<&GameSimulation> {
    self.simulation.as_ref()
  }

  /// Returns the run's saves; `None` for a run that keeps none.
  pub fn get_saves(&self) -> Option<&GameServerSaves> {
    self.saves.as_ref()
  }

  /// Returns the run's host once built.
  pub fn get_host(&self) -> Option<&GameRunHost<P>> {
    self.host.as_ref()
  }

  /// Creates a waker of this server.
  fn create_waker(&self) -> Waker {
    Waker::from(Arc::clone(&self.wake))
  }
}

use std::path::PathBuf;
use std::sync::Arc;
use std::task::Waker;
use std::time::{Duration, Instant};

use xrf_build_info::BuildInfo;
use xrf_cache::{AppCache, DerivedDataCache};
use xrf_error::{XrfError, XrfResult};
use xrf_game_graph::WorldGraph;
use xrf_game_loop::{LoopEvent, LoopStatus};
use xrf_game_movement::MovementMode;
use xrf_game_save::{SaveHeader, SaveOrigin};
use xrf_game_state::{GameEvent, GamePauseReason, NewGameOptions};
use xrf_streaming::LoadWorkers;

use crate::console::game_server_effect::GameServerEffect;
use crate::flow::game_flow_stage::GameFlowStage;
use crate::flow::game_server_notice::GameServerNotice;
use crate::flow::game_server_opened::GameServerOpened;
use crate::flow::game_server_wake::GameServerWake;
use crate::flow::game_simulation::GameSimulation;
use crate::load::game_load::GameLoad;
use crate::load::game_load_id::GameLoadId;
use crate::load::game_load_kind::GameLoadKind;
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
use crate::load::preload::game_preload::GamePreload;
use crate::load::restore::game_restore::GameRestore;
use crate::load::travel::game_travel::GameTravel;
use crate::load::travel::game_travel_request::GameTravelRequest;
use crate::save::game_load_outcome::GameLoadOutcome;
use crate::save::game_save_read::GameSaveRead;
use crate::save::game_server_saves::GameServerSaves;
use crate::session::game_level_loader::GameLevelLoader;
use crate::session::game_load_request::GameLoadRequest;
use crate::session::game_load_source::GameLoadSource;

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

  /// Stops any game, then starts opening `request`, as [`Self::start`] does, and keeps the loads asked meanwhile.
  fn begin_opening(&mut self, request: GameLoadRequest, is_failure_fatal: bool) -> GameLoadId {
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

  /// Stops any game, then starts a new one with `options` on the run's tree. Its definitions give what they leave out.
  pub fn start_new(&mut self, options: NewGameOptions) {
    let request: GameLoadRequest = self.create_request(GameLoadSource::New(options));

    self.start(request, false);
  }

  /// Loads the save `read` from the store. A game settled on the save's level, with its player's creature,
  /// takes it in place, also while the view of a save put in place before still shows; otherwise a new session opens
  /// from the save. The loop must have answered any earlier save it was to restore.
  ///
  /// The reply is sent once the save is in place or opening, or at once for a save that cannot open over the game
  /// played, which then plays on.
  pub(crate) fn load_read(&mut self, read: GameSaveRead) {
    if let Some(refusal) = self.find_refusal(&read.read.file.header) {
      let _ = read.reply.send(Err(refusal));

      return;
    }

    let Some(simulation) = self.find_restorable(&read.read.file.header) else {
      self.open_saved(read);

      return;
    };
    let name: String = read.name.clone();

    drop(simulation.get_loop().pause(GamePauseReason::LOAD));

    let restore: GameRestore = GameRestore::start(simulation, read);

    // A restored save reports no stages.
    self.begin_load(
      GameLoadWork::Restore(restore),
      name,
      Arc::new(GameLoadProgress::new(&[])),
    );
  }

  /// Returns whether the running game replays a recording, which takes levels and loads only where the recording did.
  fn is_replaying(&self) -> bool {
    self
      .simulation
      .as_ref()
      .is_some_and(|simulation| simulation.get_loop().is_replaying())
  }

  /// Returns the reason that a save of `header` does not open over the running game: it replays a recording, or its
  /// world lacks the save's level. Returns `None` for one that may open, and with no game running.
  fn find_refusal(&self, header: &SaveHeader) -> Option<String> {
    if self.is_replaying() {
      return Some(String::from("a replay loads saves only where its recording did"));
    }

    let level: &str = &header.origin.level.name;
    let graph: &WorldGraph = self.simulation.as_ref()?.get_levels().get_graph();

    graph
      .get_levels()
      .iter()
      .all(|known| known.name != level)
      .then(|| format!("it was made on the level '{level}', which the world does not have"))
  }

  /// Returns the running game if a save of `header` can be restored into it: opened and in no level change, on the same
  /// level, and played as the same creature, whose settings the game read as it opened.
  fn find_restorable(&self, header: &SaveHeader) -> Option<&GameSimulation> {
    let origin: &SaveOrigin = &header.origin;

    self.simulation.as_ref().filter(|simulation| {
      self.load.as_ref().is_none_or(|load| load.kind == GameLoadKind::Restore)
        && simulation.get_save_context().get_actor() == header.player.entity
        && simulation.get_level() == origin.level.name
    })
  }

  /// Stops any game, then opens the save `read` as a new session. Replies `Opening` at once; a later
  /// failure is logged.
  fn open_saved(&mut self, read: GameSaveRead) {
    let GameSaveRead {
      name,
      read,
      reply,
      loading,
    } = read;
    let opening: GameLoadOutcome = GameLoadOutcome::Opening {
      name: name.clone(),
      backup_reason: read.backup_reason.clone(),
    };

    let request: GameLoadRequest = self.create_request(GameLoadSource::Saved {
      name,
      read: Arc::new(read),
    });

    self.begin_opening(request, false);
    drop(loading);

    let _ = reply.send(Ok(opening));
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

  /// Moves the running game to game graph level `level` and sends an `Entered` notice. A failure leaves the game on its
  /// level and sends a `Failed` notice.
  ///
  /// The loop is held by `GamePauseReason::LOAD` until the load settles. A level still held in memory is entered
  /// seamlessly instead: the loop plays on, and enters it at the next tick even under a menu or developer pause. A
  /// level still preloading is not held yet, so it holds the game, and the load takes over that read.
  ///
  /// # Errors
  ///
  /// Returns an error with no game running, during a load, or during a replay, which changes levels where its recording
  /// did.
  pub(crate) fn travel(&mut self, level: &str) -> XrfResult<()> {
    if self.simulation.is_none() || self.is_loading() {
      return Err(XrfError::invalid(
        "a level changes only in a game played, with no load running",
      ));
    }

    if self.is_replaying() {
      return Err(XrfError::invalid(
        "a replay changes levels only where its recording did",
      ));
    }

    let preload: Option<GamePreload<P>> = self
      .preloads
      .iter()
      .position(|preload| preload.get_name() == level)
      .map(|index| self.preloads.remove(index));
    // A held level's scene can be shown at once, while one still preloading has none yet.
    let is_seamless: bool = preload.is_none()
      && self
        .simulation
        .as_ref()
        .is_some_and(|simulation| simulation.get_levels().get_host().get_levels().is_held(level));

    self.begin_travel(level.to_owned(), is_seamless, preload)
  }

  /// Reads game graph level `level` while the game plays on, and sends a `Preloaded` notice. Does nothing for the
  /// played level or one already reading. A failure is logged.
  ///
  /// # Errors
  ///
  /// Returns an error with no game running.
  pub fn preload(&mut self, level: &str) -> XrfResult<()> {
    let (Some(simulation), Some(host)) = (&self.simulation, &self.host) else {
      return Err(XrfError::invalid("no game runs to preload a level for"));
    };

    let is_travelled_to: bool = self
      .load
      .as_ref()
      .is_some_and(|load| matches!(&load.work, Some(GameLoadWork::Travel(travel)) if travel.is_preloading(level)));

    if is_travelled_to || self.preloads.iter().any(|preload| preload.get_name() == level) {
      return Ok(());
    }

    if simulation.get_level().eq_ignore_ascii_case(level) {
      log::info!("Level '{level}' is played, so there is nothing to preload");

      return Ok(());
    }

    log::info!("Preloading level '{level}'");

    self.preloads.push(GamePreload::start(
      simulation.get_levels().clone(),
      Arc::clone(&host.parts),
      level.to_owned(),
      &self.workers,
      self.create_waker(),
    ));

    Ok(())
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

  /// Releases load `id`, whose view ended or gave way. The load settles once the server's work also ended. An id other
  /// than the current load's is ignored.
  pub fn release(&mut self, id: GameLoadId) {
    if let Some(load) = self.load.as_mut().filter(|load| load.id == id) {
      load.is_released = true;
      self.settle_load();
    }
  }

  /// Advances the server: loads the saves read, each once the loop answered the one before, processes the opening's
  /// messages, then updates the running game's events, replay, load and preloads.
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

  /// Takes the host opened before any game, once it opened or failed. It waits out a load, which builds its own host.
  fn take_opened_host(&mut self) {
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

  /// Starts a load that reads level `name`, after its `preload` if one is still reading. Holds the running game's loop
  /// unless `is_seamless`.
  ///
  /// # Errors
  ///
  /// Returns an error with no game running.
  fn begin_travel(&mut self, name: String, is_seamless: bool, preload: Option<GamePreload<P>>) -> XrfResult<()> {
    let (Some(simulation), Some(host)) = (&self.simulation, &self.host) else {
      return Err(XrfError::invalid("no game runs to change the level of"));
    };
    let progress: Arc<GameLoadProgress> =
      Arc::new(GameLoadProgress::new(&[GameLoadStage::Level, GameLoadStage::Physics]));

    log::info!(
      "Moving the game to level '{name}'{}",
      match (is_seamless, &preload) {
        (true, _) => ", playing on",
        (false, Some(_)) => " once its preload is read",
        (false, None) => "",
      }
    );

    let travel: GameTravel<P> = GameTravel::start(
      GameTravelRequest {
        levels: simulation.get_levels().clone(),
        host: Arc::clone(&host.parts),
        name: name.clone(),
        is_seamless,
        preload,
        seed: simulation.get_seed(),
      },
      &self.workers,
      Arc::clone(&progress),
      self.create_waker(),
    );

    // The game stands still while a level it does not hold is read, as in X-Ray.
    if !is_seamless {
      drop(simulation.get_loop().pause(GamePauseReason::LOAD));
    }

    self.begin_load(GameLoadWork::Travel(Box::new(travel)), name, progress);

    Ok(())
  }

  /// Reports each finished preload and forgets it.
  fn advance_preloads(&mut self) {
    let notices: &mut Vec<GameServerNotice<P>> = &mut self.notices;

    self.preloads.retain(|preload| !preload.advance(notices));
  }

  /// Advances the load's level change or restore, and ends or fails the load with it.
  fn advance_load(&mut self) {
    let (Some(load), Some(simulation)) = (&mut self.load, &mut self.simulation) else {
      return;
    };
    let ended: Option<Result<(), String>> = match &mut load.work {
      Some(GameLoadWork::Travel(travel)) => travel.advance(simulation, &mut self.notices),
      Some(GameLoadWork::Restore(restore)) => restore.advance(&mut self.notices),
      Some(GameLoadWork::Opening(_)) | None => None,
    };

    match ended {
      None => {}
      Some(Ok(())) => self.end_work(),
      Some(Err(failure)) => self.fail_load(failure),
    }
  }

  /// Starts a level change to the level a replay's loop waits for, once no load runs. A change that cannot start faults
  /// the loop.
  fn follow_replay(&mut self) {
    if self.load.is_some() {
      return;
    }

    let Some(simulation) = &self.simulation else {
      return;
    };
    let Some(level) = simulation.get_loop().get_snapshots().get_awaited() else {
      return;
    };

    if let Err(error) = self.begin_travel(level, false, None)
      && let Some(simulation) = &self.simulation
    {
      simulation.get_loop().fault(&error);
    }
  }

  /// Returns the id of the next load.
  fn next_load(&mut self) -> GameLoadId {
    let load: GameLoadId = GameLoadId::new(self.loads);

    self.loads += 1;

    load
  }

  /// Begins a load of `work` shown as `name`, whose stages report to `progress`, and sends a `Loading` notice.
  fn begin_load(&mut self, work: GameLoadWork<P>, name: String, progress: Arc<GameLoadProgress>) -> GameLoadId {
    let load: GameLoad<P> = GameLoad::new(self.next_load(), work);
    let GameLoad { id, kind, .. } = load;

    self.load = Some(load);
    self.notices.push(GameServerNotice::Loading {
      load: id,
      kind,
      name,
      progress,
      started: Instant::now(),
    });

    id
  }

  /// Returns whether the loop has yet to answer a save it restores.
  fn is_restoring(&self) -> bool {
    self
      .load
      .as_ref()
      .is_some_and(|load| matches!(load.work, Some(GameLoadWork::Restore(_))))
  }

  /// Returns the unfinished work of the current load, if any.
  fn get_work_mut(&mut self) -> Option<&mut GameLoadWork<P>> {
    self.load.as_mut()?.work.as_mut()
  }

  /// Ends the work of the current load, which settles once its view released it too.
  fn end_work(&mut self) {
    if let Some(load) = &mut self.load {
      if let (GameLoadKind::Travel | GameLoadKind::SeamlessTravel, Some(simulation)) = (load.kind, &self.simulation) {
        log::info!(
          "Entered level '{}' {:.1?} after the move began",
          simulation.get_level(),
          load.started.elapsed()
        );
      }

      load.work = None;
      self.settle_load();
    }
  }

  /// Drops the current load once it settled.
  fn settle_load(&mut self) {
    if self.load.as_ref().is_some_and(GameLoad::is_settled) {
      self.let_load_go();
    }
  }

  /// Drops the current load, released or not, and sends a `Failed` notice. The failure is logged, except for a restore,
  /// which already replied with it.
  fn fail_load(&mut self, failure: String) {
    let Some(GameLoad { id, kind, .. }) = self.let_load_go() else {
      return;
    };

    if kind != GameLoadKind::Restore {
      log::error!("{failure}");
    }

    self.notices.push(GameServerNotice::Failed {
      load: id,
      kind,
      failure,
    });
  }

  /// Drops and returns the current load, and releases the loop it held.
  fn let_load_go(&mut self) -> Option<GameLoad<P>> {
    let load: GameLoad<P> = self.load.take()?;

    if load.kind.is_holding()
      && let Some(simulation) = &self.simulation
    {
      drop(simulation.get_loop().resume(GamePauseReason::LOAD));
    }

    Some(load)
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

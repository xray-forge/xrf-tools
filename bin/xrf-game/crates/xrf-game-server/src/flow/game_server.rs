use std::path::PathBuf;
use std::sync::Arc;
use std::task::Waker;
use std::time::{Duration, Instant};

use xrf_build_info::BuildInfo;
use xrf_cache::{AppCache, DerivedDataCache};
use xrf_error::{XrfError, XrfResult};
use xrf_game_loop::{LoopEvent, LoopStatus};
use xrf_game_movement::MovementMode;
use xrf_game_save::SaveOrigin;
use xrf_game_state::{GameEvent, GamePauseReason};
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

/// The game's flow with no window, pumped on its owner's thread: it opens games on their own threads, with the parts
/// `P` a run showing the game reads beside each load, runs the simulation of the one opened, moves it between levels,
/// following a replay's too, reads levels to preload beside it, puts the saves loads read in place or opens them from
/// their spawns, holds each load unsettled until its view released it (`release`), stops games, joining their loops,
/// and tells its owner what happened in notices. The run's host, built by the first load, is kept for every later game,
/// and so are the run's saves, if it keeps any.
pub struct GameServer<P: GameLoadParts> {
  /// The running game's simulation; `None` while none runs. First, so its loop joins before the rest drops.
  simulation: Option<GameSimulation>,
  /// The load holding the game; `None` once it settled or failed, or with no load.
  load: Option<GameLoad<P>>,
  /// Levels reading to preload, one per level.
  preloads: Vec<GamePreload<P>>,
  /// Run's host: the mounted tree, configs, materials and the parts' host, kept from the first load that built it.
  host: Option<GameRunHost<P>>,
  /// Run's saves, which its save commands list, read and delete; `None` for a run that keeps none.
  saves: Option<GameServerSaves>,
  /// Where the host keeps what levels derive from their files between runs; `None` for a run that keeps none.
  derived_data: Option<Arc<dyn DerivedDataCache>>,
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
  /// Workers the loads read on, shared with the view's, so the game's reads and the view's queue as one.
  workers: LoadWorkers,
  /// Woken by the loads and the loop, passing each wake on to the run's own waker.
  wake: Arc<GameServerWake>,
}

impl<P: GameLoadParts> GameServer<P> {
  /// Creates the server with no game, starting games on `tree` in movement `mode` by `build` with reads as loads of
  /// `workers`. Its loads and loops wake whoever waits on it (`wait`) and `waker`.
  pub fn new(tree: PathBuf, mode: MovementMode, build: BuildInfo, workers: LoadWorkers, waker: Waker) -> Self {
    Self {
      simulation: None,
      load: None,
      preloads: Vec::new(),
      host: None,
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

  /// Keeps the run's saves in `saves`.
  pub fn with_saves(mut self, saves: GameServerSaves) -> Self {
    self.saves = Some(saves);
    self
  }

  /// Keeps what levels derive from their files in `cache`, so a level loaded before restores its built collision
  /// rather than builds it.
  pub fn with_cache(mut self, cache: &AppCache) -> Self {
    self.derived_data = Some(cache.open_derived_data(GameLevelLoader::COLLISION_STORE));
    self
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
  pub fn start(&mut self, request: GameLoadRequest, is_failure_fatal: bool) -> GameLoadId {
    self.stop();

    let progress: Arc<GameLoadProgress> = Arc::new(GameLoadProgress::new(&GameLoadStage::list(self.host.is_none())));
    let name: String = request.spawn.clone();

    log::info!("Starting a new game from spawn '{name}'");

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

  /// Stops any game, then starts `game` from spawn `spawn` on the run's tree, as `start` asks.
  pub fn start_spawn(&mut self, spawn: &str, game: GameLoadSource) {
    let request: GameLoadRequest = self.create_request(spawn, game);

    self.start(request, false);
  }

  /// Loads the save `read` from the store: in place of the game settled on the save's spawn and level, under a load of
  /// its own that leaves the loop's holds as they stand, else as a new session from the save's spawn. Its asker is
  /// answered once it is in place, or opening.
  pub(crate) fn load_read(&mut self, read: GameSaveRead) {
    let Some(simulation) = self.find_restorable(&read.read.file.header.origin) else {
      self.open_saved(read);

      return;
    };
    let name: String = read.name.clone();

    let restore: GameRestore = GameRestore::start(simulation, read);

    // A save put in place reads no stage of the simulation's.
    self.begin_load(
      GameLoadWork::Restore(restore),
      name,
      Arc::new(GameLoadProgress::new(&[])),
    );
  }

  /// Returns the game a save of `origin` is put in place of: the one settled on the save's spawn and level; `None`
  /// otherwise.
  fn find_restorable(&self, origin: &SaveOrigin) -> Option<&GameSimulation> {
    self.simulation.as_ref().filter(|simulation| {
      !self.is_loading()
        && simulation.get_save_context().get_spawn() == origin.spawn
        && simulation.get_level() == origin.level.name
    })
  }

  /// Stops any game, then opens the save `read` from its spawn as a new session, answering its load `Opening` at once;
  /// the opening goes on after the answer, a load that cannot start logged.
  fn open_saved(&mut self, read: GameSaveRead) {
    let GameSaveRead { name, read, reply } = read;
    let spawn: String = read.file.header.origin.spawn.clone();
    let opening: GameLoadOutcome = GameLoadOutcome::Opening {
      name: name.clone(),
      backup_reason: read.backup_reason.clone(),
    };

    self.start_spawn(
      &spawn,
      GameLoadSource::Saved {
        name,
        read: Arc::new(read),
      },
    );

    let _ = reply.send(Ok(opening));
  }

  /// Stops the game running or loading, joining its loop, back to no game, told as `Stopped`, at which a run showing
  /// the game lets its view go of the level; nothing with no game. A load stopped finishes alone on its thread, its
  /// result discarded, and a save not yet in place answers its asker so.
  pub fn stop(&mut self) {
    let load: Option<GameLoad<P>> = self.load.take();
    let is_loading: bool = load.is_some();

    self.preloads.clear();
    self.events.clear();

    if let Some(GameLoadWork::Restore(restore)) = load.and_then(|load| load.work) {
      restore.abandon();
    }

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

  /// Moves the game played to game graph level `level`, under a load of its own: holds the game and its loop
  /// (`GamePauseReason::LOAD`) until the load settles, reads the level beside it, enters it at a stepped tick and tells
  /// it `Entered`. A level the world still holds, its preload done, travels seamlessly: the loop plays on while it
  /// reads and enters it at its next tick, which a menu or a developer's pause does not keep from it. A level still
  /// preloading joins that read, raised to a shown level's priority, and travels seamlessly once it is read, the game
  /// playing on meanwhile; any load begun or other level joined before then takes its place. A level that does not read
  /// or that the loop refuses leaves the game on its level, told as `Failed`.
  ///
  /// # Errors
  ///
  /// Returns an error unless the game is settled (played, with no load running), or for a replay, which changes levels
  /// where its recording did.
  pub(crate) fn travel(&mut self, level: &str) -> XrfResult<()> {
    if self.simulation.is_none() || self.is_loading() {
      return Err(XrfError::invalid(
        "a level changes only in a game played, with no load running",
      ));
    }

    if self
      .simulation
      .as_ref()
      .is_some_and(|simulation| simulation.get_loop().is_replaying())
    {
      return Err(XrfError::invalid(
        "a replay changes levels only where its recording did",
      ));
    }

    // A level still preloading joins its read rather than reading it again, and is entered once it is held.
    if let Some(joined) = self.preloads.iter().position(|preload| preload.get_name() == level) {
      if !self.preloads[joined].is_joined() {
        self.leave_preloads();
        log::info!("Moving the game to level '{level}' once its preload is read");
        self.preloads[joined].join();
      }

      return Ok(());
    }

    let is_seamless: bool = self
      .simulation
      .as_ref()
      .is_some_and(|simulation| simulation.get_levels().get_host().get_levels().is_held(level));

    self.begin_travel(level.to_owned(), is_seamless)
  }

  /// Reads game graph level `level` as a load behind the level played while the running game plays on, unheld, and
  /// tells it `Preloaded`, for a run showing the game to keep loaded beside the level played. Levels read side by side,
  /// each asked again while it reads being read once, the level played not at all. A level that does not read is
  /// logged.
  ///
  /// # Errors
  ///
  /// Returns an error with no game running.
  pub fn preload(&mut self, level: &str) -> XrfResult<()> {
    let (Some(simulation), Some(host)) = (&self.simulation, &self.host) else {
      return Err(XrfError::invalid("no game runs to preload a level for"));
    };

    if self.preloads.iter().any(|preload| preload.get_name() == level) {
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

  /// Applies `effect` when it is the server's own (a start, a stop, a level change or a preload, a refused one logged),
  /// handing back a quit and a command to follow for its runner.
  pub fn apply(&mut self, effect: GameServerEffect) -> Option<GameServerEffect> {
    match effect {
      GameServerEffect::Start { spawn, game } => self.start_spawn(&spawn, game),
      GameServerEffect::Stop => self.stop(),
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

  /// Releases the load `id`, as its view ended or gave way; it settles once the server's work of it ended too, its game
  /// opened, its level entered or its save in place. A release of a load stopped, failed or replaced is ignored.
  pub fn release(&mut self, id: GameLoadId) {
    if let Some(load) = self.load.as_mut().filter(|load| load.id == id) {
      load.is_released = true;
      self.settle_load();
    }
  }

  /// Loads the saves read since the last pump, then takes the opening's news, starting the loop of a game opened, then
  /// follows the running game: a replay that reached its end, the loop's status, for a run that shows the game its
  /// events (`take_events`), its level change, the save put in place of it, and a level its replay waits for.
  ///
  /// # Errors
  ///
  /// Returns an error when a game whose failure is fatal did not open, or a loop did not start or stopped stepping with
  /// no verdict to tell.
  pub fn pump(&mut self) -> XrfResult<()> {
    let reads: Vec<GameSaveRead> = self.saves.as_ref().map(GameServerSaves::take_reads).unwrap_or_default();

    for read in reads {
      self.load_read(read);
    }

    let opened: Vec<GameOpened<P>> = match self.get_work_mut() {
      Some(GameLoadWork::Opening(opening)) => opening.take(),
      _ => Vec::new(),
    };

    for message in opened {
      match message {
        GameOpened::Host(host) => {
          self.notices.push(GameServerNotice::Host(Arc::clone(&host.parts)));
          self.host = Some(host);
        }
        GameOpened::Picture(picture) => self.notices.push(GameServerNotice::Picture(picture)),
        GameOpened::Session(session) => match *session {
          Ok(opened) => self.open(opened)?,
          Err(error) if self.is_failure_fatal => {
            self.load = None;

            return Err(error);
          }
          Err(error) => {
            self.fail_load(format!("The game did not start: {error}"));
            log::info!("Game load stopped");
          }
        },
      }
    }

    let Some(simulation) = &mut self.simulation else {
      return Ok(());
    };

    // Read before the verdict: a loop that stopped set its verdict first, if it reached one.
    let status: LoopStatus = simulation.get_status();

    match simulation.take_ended_replay() {
      // The run ends with it, so a fault met in the ticks past the recording's end waits for the next pump.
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

  /// Starts reading level `name` under a load of its own, the running game's loop held unless `is_seamless`.
  ///
  /// # Errors
  ///
  /// Returns an error with no game running.
  fn begin_travel(&mut self, name: String, is_seamless: bool) -> XrfResult<()> {
    let (Some(simulation), Some(host)) = (&self.simulation, &self.host) else {
      return Err(XrfError::invalid("no game runs to change the level of"));
    };
    let progress: Arc<GameLoadProgress> =
      Arc::new(GameLoadProgress::new(&[GameLoadStage::Level, GameLoadStage::Physics]));

    log::info!(
      "Moving the game to level '{name}'{}",
      if is_seamless { ", playing on" } else { "" }
    );

    let travel: GameTravel<P> = GameTravel::start(
      GameTravelRequest {
        levels: simulation.get_levels().clone(),
        host: Arc::clone(&host.parts),
        name: name.clone(),
        is_seamless,
        seed: simulation.get_seed(),
      },
      &self.workers,
      Arc::clone(&progress),
      self.create_waker(),
    );

    // The game stands still while a level it does not hold reads, as X-Ray's does.
    if !is_seamless {
      drop(simulation.get_loop().pause(GamePauseReason::LOAD));
    }

    self.begin_load(GameLoadWork::Travel(travel), name, progress);

    Ok(())
  }

  /// Tells each level preloaded once read, a failure logged, forgets the reads ended, and moves the game to a level
  /// whose travel joined its read: held once read, it is entered playing on, else read again as a travel of its own.
  fn advance_preloads(&mut self) {
    let notices: &mut Vec<GameServerNotice<P>> = &mut self.notices;
    let mut joined: Option<String> = None;

    self.preloads.retain(|preload| {
      let Some(read) = preload.advance(notices) else {
        return true;
      };

      if let Err(failure) = read {
        log::error!("The level '{}' was not preloaded: {failure}", preload.get_name());
      }

      if preload.is_joined() {
        joined = Some(preload.get_name().to_owned());
      }

      false
    });

    if let Some(level) = joined
      && let Err(error) = self.travel(&level)
    {
      log::error!("The game did not move to level '{level}': {error}");
    }
  }

  /// Follows the load's work in the running game, its level change or the save put in place: work done ends, and a
  /// failure fails the load.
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

  /// Reads the level a replay's loop waits for, under a level change of its own, once no load holds the game. One that
  /// cannot start faults the loop.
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

    if let Err(error) = self.begin_travel(level, false)
      && let Some(simulation) = &self.simulation
    {
      simulation.get_loop().fault(&error);
    }
  }

  /// Returns the run's next load's id.
  fn next_load(&mut self) -> GameLoadId {
    let load: GameLoadId = GameLoadId::new(self.loads);

    self.loads += 1;

    load
  }

  /// Gives up the travel waiting for its preload, if any, for what moves the game instead; the level is read on as a
  /// preload.
  fn leave_preloads(&mut self) {
    for preload in self.preloads.iter_mut().filter(|preload| preload.is_joined()) {
      log::info!(
        "The game no longer moves to level '{}' once it is read",
        preload.get_name()
      );
      preload.leave();
    }
  }

  /// Begins the load of `work` named `name` from now, its stages reported to `progress`, told as `Loading` and holding
  /// the game until it settles. A travel still waiting for its preload is given up for it.
  fn begin_load(&mut self, work: GameLoadWork<P>, name: String, progress: Arc<GameLoadProgress>) -> GameLoadId {
    self.leave_preloads();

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

  /// Returns the server's work of the load holding the game; `None` once it ended or with no load.
  fn get_work_mut(&mut self) -> Option<&mut GameLoadWork<P>> {
    self.load.as_mut()?.work.as_mut()
  }

  /// Ends the server's work of the load holding the game, which settles once its view released it too.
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

  /// Lets the load holding the game go once it settled.
  fn settle_load(&mut self) {
    if self.load.as_ref().is_some_and(GameLoad::is_settled) {
      self.let_load_go();
    }
  }

  /// Ends the load holding the game, unreleased, which failed for `failure`, told as `Failed` and logged unless an
  /// asker was answered why.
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

  /// Lets the load holding the game go, returning it, and releases the loop a level change held.
  fn let_load_go(&mut self) -> Option<GameLoad<P>> {
    let load: GameLoad<P> = self.load.take()?;

    if load.kind == GameLoadKind::Travel
      && let Some(simulation) = &self.simulation
    {
      drop(simulation.get_loop().resume(GamePauseReason::LOAD));
    }

    Some(load)
  }

  /// Starts the loop of the game `opened`, waking this server to each frame it publishes, and ends the load's work.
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
      graph: Arc::clone(&session.state.static_data.graph),
    };

    // The loop wakes its runner to each frame it publishes, rather than be looked at.
    session.loop_session.waker = Some(self.create_waker());
    self.simulation = Some(GameSimulation::start(session)?);
    self.end_work();
    self.notices.push(GameServerNotice::Opened(Box::new(opened)));

    Ok(())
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

  /// Returns the flow stage: loading while a load holds the game, else playing, a seamless travel under way or not
  /// (`is_loading`), or no game.
  pub fn get_stage(&self) -> GameFlowStage {
    if self
      .load
      .as_ref()
      .is_some_and(|load| load.kind != GameLoadKind::SeamlessTravel)
    {
      GameFlowStage::Loading
    } else if self.simulation.is_some() {
      GameFlowStage::Playing
    } else {
      GameFlowStage::Menu
    }
  }

  /// Returns whether a load runs, a seamless travel's over a game played on included.
  pub fn is_loading(&self) -> bool {
    self.load.is_some()
  }

  /// Returns the running game's simulation, held by a load or played; `None` while it opens or none runs.
  pub fn get_simulation(&self) -> Option<&GameSimulation> {
    self.simulation.as_ref()
  }

  /// Returns the run's saves; `None` for a run that keeps none.
  pub fn get_saves(&self) -> Option<&GameServerSaves> {
    self.saves.as_ref()
  }

  /// Returns the run's host once a load built it, kept over the menu and every later game.
  pub fn get_host(&self) -> Option<&GameRunHost<P>> {
    self.host.as_ref()
  }

  /// Creates a waker of this server, which a load or loop wakes it with.
  fn create_waker(&self) -> Waker {
    Waker::from(Arc::clone(&self.wake))
  }
}

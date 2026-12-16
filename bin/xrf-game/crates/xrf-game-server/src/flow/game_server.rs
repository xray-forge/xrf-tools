use std::path::PathBuf;
use std::sync::Arc;
use std::task::Waker;
use std::time::{Duration, Instant};

use xrf_build_info::BuildInfo;
use xrf_error::{XrfError, XrfResult};
use xrf_game_loop::{LoopEvent, LoopStatus};
use xrf_game_movement::MovementMode;
use xrf_game_save::SaveOrigin;
use xrf_game_state::{GameEvent, GamePauseReason};
use xrf_job::parallel::ThreadPool;

use crate::console::game_server_effect::GameServerEffect;
use crate::flow::game_flow_stage::GameFlowStage;
use crate::flow::game_level_entered::GameLevelEntered;
use crate::flow::game_server_notice::GameServerNotice;
use crate::flow::game_server_opened::GameServerOpened;
use crate::flow::game_server_wake::GameServerWake;
use crate::flow::game_simulation::GameSimulation;
use crate::load::game_load_hold::GameLoadHold;
use crate::load::game_load_id::GameLoadId;
use crate::load::game_load_kind::GameLoadKind;
use crate::load::game_load_parts::GameLoadParts;
use crate::load::game_load_progress::GameLoadProgress;
use crate::load::game_load_stage::GameLoadStage;
use crate::load::opening::game_opened::GameOpened;
use crate::load::opening::game_opened_session::GameOpenedSession;
use crate::load::opening::game_opening::GameOpening;
use crate::load::opening::game_opening_request::GameOpeningRequest;
use crate::load::opening::game_run_host::GameRunHost;
use crate::load::restore::game_restore::GameRestore;
use crate::load::travel::game_travel::GameTravel;
use crate::load::travel::game_travel_request::GameTravelRequest;
use crate::save::game_load_outcome::GameLoadOutcome;
use crate::save::game_save_read::GameSaveRead;
use crate::save::game_server_saves::GameServerSaves;
use crate::session::game_load_request::GameLoadRequest;
use crate::session::game_load_source::GameLoadSource;

/// The game's flow with no window, pumped on its owner's thread: it opens games on their own threads, with the parts
/// `P` a run showing the game reads beside each load, runs the simulation of the one opened, moves it between levels,
/// following a replay's too, puts the saves loads read in place or opens them from their spawns, holds each load
/// unsettled until its view released it (`release`), stops games, joining their loops, and tells its owner what happened
/// in notices. The run's host, built by the first load, is kept for every later game, and so are the run's saves, if it
/// keeps any.
pub struct GameServer<P: GameLoadParts> {
  /// The running game's simulation; `None` while none runs. First, so its loop joins before the rest drops.
  simulation: Option<GameSimulation>,
  /// The game opening on its own thread; `None` once it answered, or while none opens.
  opening: Option<GameOpening<P>>,
  /// The running game's level change; `None` once its level was entered or it failed, or while none runs.
  travel: Option<GameTravel<P>>,
  /// The save the running game's loop puts in place; `None` once the loop answered, or while none is.
  restore: Option<GameRestore>,
  /// Hold of the latest load; `None` once it settled or failed, or with no load.
  hold: Option<GameLoadHold>,
  /// Run's host: the mounted tree, configs, materials and the parts' host, kept from the first load that built it.
  host: Option<GameRunHost<P>>,
  /// Run's saves, which its save commands list, read and delete; `None` for a run that keeps none.
  saves: Option<GameServerSaves>,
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
      travel: None,
      restore: None,
      hold: None,
      host: None,
      saves: None,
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

  /// Keeps the run's saves in `saves`.
  pub fn with_saves(mut self, saves: GameServerSaves) -> Self {
    self.saves = Some(saves);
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
  ///
  /// # Errors
  ///
  /// Returns an error when the load thread cannot be started.
  pub fn start(&mut self, request: GameLoadRequest, is_failure_fatal: bool) -> XrfResult<GameLoadId> {
    self.stop();

    let progress: Arc<GameLoadProgress> = Arc::new(GameLoadProgress::new(&GameLoadStage::list(self.host.is_none())));
    let name: String = request.spawn.clone();

    log::info!("Starting a new game from spawn '{name}'");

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

    self.is_failure_fatal = is_failure_fatal;

    Ok(self.begin_load(GameLoadKind::Opening, name, progress))
  }

  /// Stops any game, then starts `game` from spawn `spawn` on the run's tree, as `start` asks; a load that cannot
  /// start is logged, leaving no game.
  pub fn start_spawn(&mut self, spawn: &str, game: GameLoadSource) {
    let request: GameLoadRequest = self.create_request(spawn, game);

    if let Err(error) = self.start(request, false) {
      log::error!("The game from spawn '{spawn}' did not start: {error}");
    }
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

    self.restore = Some(GameRestore::start(simulation, read));
    // A save put in place reads no stage of the simulation's.
    self.begin_load(GameLoadKind::Restore, name, Arc::new(GameLoadProgress::new(&[])));
  }

  /// Returns the game a save of `origin` is put in place of: the one settled on the save's spawn and level; `None`
  /// otherwise.
  fn find_restorable(&self, origin: &SaveOrigin) -> Option<&GameSimulation> {
    let is_settled: bool = self.get_stage() == GameFlowStage::Playing;

    self.simulation.as_ref().filter(|simulation| {
      is_settled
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

  /// Stops the game running or loading, joining its loop, back to no game, told as `Stopped`, at which a run showing the
  /// game lets its view go of the level; nothing with no game. A load stopped finishes alone on its thread, its result
  /// discarded, and a save not yet in place answers its asker so.
  pub fn stop(&mut self) {
    // A hold standing with no opening is a load whose failure ended the run.
    let is_loading: bool = self.opening.take().is_some() | self.hold.take().is_some();

    // The loop a level change held joins with the game.
    self.travel = None;
    self.events.clear();

    if let Some(restore) = self.restore.take() {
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
  /// it `Entered`. A level that does not read or that the loop refuses leaves the game on its level, told as `Failed`.
  ///
  /// # Errors
  ///
  /// Returns an error unless the game is settled (played, with no load holding it), or when the reading thread cannot
  /// start.
  pub(crate) fn travel(&mut self, level: &str) -> XrfResult<()> {
    if self.get_stage() != GameFlowStage::Playing {
      return Err(XrfError::invalid(
        "a level changes only in a game played, with no load running",
      ));
    }

    self.begin_travel(level.to_owned(), None)
  }

  /// Applies `effect` when it is the server's own (a start, a stop or a level change, a refused one logged), handing
  /// back a quit and a command to follow for its runner.
  pub fn apply(&mut self, effect: GameServerEffect) -> Option<GameServerEffect> {
    match effect {
      GameServerEffect::Start { spawn, game } => self.start_spawn(&spawn, game),
      GameServerEffect::Stop => self.stop(),
      GameServerEffect::JumpToLevel { level } => {
        if let Err(error) = self.travel(&level) {
          log::error!("The game did not move to level '{level}': {error}");
        }
      }
      GameServerEffect::Quit | GameServerEffect::Follow { .. } => return Some(effect),
    }

    None
  }

  /// Releases the hold of `load`, as its view ended or gave way; the load settles once the server's part of it ended
  /// too, its game opened, its level entered or its save in place. A release of a load stopped, failed or replaced is
  /// ignored.
  pub fn release(&mut self, load: GameLoadId) {
    if self.hold.as_mut().is_some_and(|hold| hold.release(load)) {
      self.let_hold_go();
    }
  }

  /// Loads the saves read since the last pump, then takes the opening's news, starting the loop of a game opened, then
  /// follows the running game: a replay that reached its end, the loop's status, for a run that shows the game its
  /// events (`take_events`), its level change, the save put in place of it, and a level a replay entered.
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
            Err(error) => {
              let failure: String = format!("The game did not start: {error}");

              log::error!("{failure}");
              log::info!("Game load stopped");
              self.fail_load(failure);
            }
          }
        }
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

    self.advance_travel();
    self.advance_restore();
    self.follow_replay();

    Ok(())
  }

  /// Holds the running game's loop and starts reading level `name`, simulated part included unless the loop `entered`
  /// it already, under a load of its own.
  ///
  /// # Errors
  ///
  /// Returns an error with no game running, or when the reading thread cannot start.
  fn begin_travel(&mut self, name: String, entered: Option<u32>) -> XrfResult<()> {
    let (Some(simulation), Some(host)) = (&self.simulation, &self.host) else {
      return Err(XrfError::invalid("no game runs to change the level of"));
    };
    let progress: Arc<GameLoadProgress> =
      Arc::new(GameLoadProgress::new(&GameLoadStage::list_travel(entered.is_none())));

    log::info!("Moving the game to level '{name}'");

    let travel: GameTravel<P> = GameTravel::start(
      GameTravelRequest {
        levels: simulation.get_levels().clone(),
        host: Arc::clone(&host.parts),
        name: name.clone(),
        entered,
        seed: simulation.get_seed(),
      },
      Arc::clone(&self.pool),
      Arc::clone(&progress),
      self.create_waker(),
    )?;

    // The game stands still while its next level reads, as X-Ray's does; a replay too, which entered it already.
    drop(simulation.get_loop().pause(GamePauseReason::LOAD));

    self.travel = Some(travel);
    self.begin_load(GameLoadKind::Travel, name, progress);

    Ok(())
  }

  /// Follows the level change: a level entered ends the server's part of its hold, one that failed ends the hold.
  fn advance_travel(&mut self) {
    let (Some(travel), Some(simulation)) = (&mut self.travel, &mut self.simulation) else {
      return;
    };

    match travel.advance(simulation, &mut self.notices) {
      None => {}
      Some(Ok(())) => {
        self.travel = None;
        self.end_load();
      }
      Some(Err(failure)) => {
        self.travel = None;
        log::error!("{failure}");
        self.fail_load(failure);
      }
    }
  }

  /// Follows the save put in place: one in place ends the server's part of its hold, one the loop refused ends the
  /// hold, its asker alone answered why.
  fn advance_restore(&mut self) {
    let (Some(restore), Some(simulation)) = (&self.restore, &mut self.simulation) else {
      return;
    };

    match restore.advance(simulation, &mut self.notices) {
      None => {}
      Some(Ok(())) => {
        self.restore = None;
        self.end_load();
      }
      Some(Err(failure)) => {
        self.restore = None;
        self.fail_load(failure);
      }
    }
  }

  /// Follows a level a replay's loop entered once the game settled: a run that shows the game reads it for the world
  /// under a level change of its own, one with no view only takes it as the game's level.
  fn follow_replay(&mut self) {
    if self.hold.is_some() {
      return;
    }

    let Some(GameLevelEntered { name, entered }) =
      self.simulation.as_ref().and_then(GameSimulation::find_level_entered)
    else {
      return;
    };

    if !P::HAS_VIEW {
      if let Some(simulation) = &mut self.simulation {
        simulation.set_level(name, entered);
      }

      return;
    }

    if let Err(error) = self.begin_travel(name, Some(entered)) {
      if let Some(simulation) = &mut self.simulation {
        simulation.pass_level(entered);
      }

      let failure: String = format!("The level the replay entered did not load: {error}");

      log::error!("{failure}");

      // It never began, so it holds nothing and fails under an id no view shows.
      let load: GameLoadId = self.next_load();

      self.notices.push(GameServerNotice::Failed {
        load,
        kind: GameLoadKind::Travel,
        failure,
      });
    }
  }

  /// Returns the run's next load's id.
  fn next_load(&mut self) -> GameLoadId {
    let load: GameLoadId = GameLoadId::new(self.loads);

    self.loads += 1;

    load
  }

  /// Begins a load of `kind` named `name` from now, its stages reported to `progress`, told as `Loading` and holding the
  /// game until it settles: its view releases it, at once with no view, and the server's part of it ends.
  fn begin_load(&mut self, kind: GameLoadKind, name: String, progress: Arc<GameLoadProgress>) -> GameLoadId {
    let load: GameLoadId = self.next_load();
    let mut hold: GameLoadHold = GameLoadHold::new(load, kind);

    // A run with no view shows no load, so nothing of its own holds the game.
    if !P::HAS_VIEW {
      hold.release(load);
    }

    self.hold = Some(hold);
    self.notices.push(GameServerNotice::Loading {
      load,
      kind,
      name,
      progress,
      started: Instant::now(),
    });

    load
  }

  /// Ends the server's part of the load holding the game, which settles once its view released it too.
  fn end_load(&mut self) {
    if self.hold.as_mut().is_some_and(GameLoadHold::end) {
      self.let_hold_go();
    }
  }

  /// Ends the load holding the game, which failed for `failure`, told as `Failed`: its hold ends unreleased.
  fn fail_load(&mut self, failure: String) {
    if let Some(hold) = self.let_hold_go() {
      self.notices.push(GameServerNotice::Failed {
        load: hold.get_load(),
        kind: hold.get_kind(),
        failure,
      });
    }
  }

  /// Lets the hold of a load that settled or failed go, returning it, and releases the loop a level change held.
  fn let_hold_go(&mut self) -> Option<GameLoadHold> {
    let hold: GameLoadHold = self.hold.take()?;

    if hold.get_kind() == GameLoadKind::Travel
      && let Some(simulation) = &self.simulation
    {
      drop(simulation.get_loop().resume(GamePauseReason::LOAD));
    }

    Some(hold)
  }

  /// Starts the loop of the game `opened`, waking this server to each frame it publishes, and ends the load's part of
  /// its hold.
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
    };

    // The loop wakes its runner to each frame it publishes, rather than be looked at.
    session.loop_session.waker = Some(self.create_waker());
    self.simulation = Some(GameSimulation::start(session)?);
    self.end_load();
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

  /// Returns the flow stage: loading while a load of any kind holds the game, else playing, the game settled, or no
  /// game.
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

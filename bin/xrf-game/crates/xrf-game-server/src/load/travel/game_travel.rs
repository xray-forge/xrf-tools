use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::task::Waker;

use xrf_error::{XrfError, XrfResult};
use xrf_game_graph::GameGraphLevel;
use xrf_game_loop::{GameLoop, LoopAnswer, LoopError, LoopOutcome};
use xrf_game_state::{
  GameCommand, GameError, GameLevelEntry, GameLevelMap, GameLevelState, GamePauseReason, GameState, GameWorldCommand,
};
use xrf_job::parallel::ThreadPool;
use xrf_physics::PhysicsWorld;
use xrf_streaming::{LoadPriority, LoadWorkers};

use crate::flow::game_server_entered::GameServerEntered;
use crate::flow::game_server_notice::GameServerNotice;
use crate::flow::game_simulation::GameSimulation;
use crate::host::game_file_system::GameFileSystem;
use crate::host::game_host::GameHost;
use crate::level::game_level::GameLevel;
use crate::load::game_load_kind::GameLoadKind;
use crate::load::game_load_parts::GameLoadParts;
use crate::load::game_load_progress::GameLoadProgress;
use crate::load::game_load_stage::GameLoadStage;
use crate::load::game_load_task::GameLoadTask;
use crate::load::travel::game_arrival::GameArrival;
use crate::load::travel::game_travel_level::GameTravelLevel;
use crate::load::travel::game_travel_request::GameTravelRequest;
use crate::load::travel::game_travelled::GameTravelled;
use crate::session::game_level_loader::GameLevelLoader;

/// Level change of the running game: reads on its own thread while the loop stands, or plays on for a seamless one, the
/// level for the world beside its AI map on the pool, then the level's physics over its collision form; the simulated
/// part these make is entered with the visuals of the level read for the world, then what the parts `P` show it by. The
/// level read is handed to the loop, which enters it at a stepped tick, or a seamless change's at its next, whatever
/// holds it. Dropped early, its thread finishes alone and its result is discarded.
pub(crate) struct GameTravel<P: GameLoadParts> {
  /// The level's reading; `None` once it answered.
  reading: Option<GameLoadTask<GameTravelled<P>>>,
  /// A seamless change's level read and told `Entering`, sent to the loop at the next advance, so a view covers before
  /// the loop stands the player on it; `None` otherwise.
  entering: Option<Box<GameTravelLevel<P>>>,
  /// Level read and waiting on the loop; `None` until read.
  arrival: Option<GameArrival<P>>,
  /// Whether the loop is left as it is while the level reads, playing or held by a person, and enters it at its next
  /// tick rather than one stepped.
  is_seamless: bool,
}

impl<P: GameLoadParts> GameTravel<P> {
  /// Starts reading the level `request` asks for as a load of `workers`, reporting to `progress` and waking the runner
  /// through `waker` for each message.
  pub(crate) fn start(
    request: GameTravelRequest<P>,
    workers: &LoadWorkers,
    progress: Arc<GameLoadProgress>,
    waker: Waker,
  ) -> Self {
    let GameTravelRequest {
      levels,
      host,
      name,
      is_seamless,
      seed,
    } = request;
    let reader: LoadWorkers = workers.clone();
    let reading: GameLoadTask<GameTravelled<P>> = GameLoadTask::submit(
      workers,
      LoadPriority::Critical,
      waker,
      move |tell: &dyn Fn(GameTravelled<P>)| {
        // A seamless change shows no loading view to draw a picture on.
        if !is_seamless && let Some(picture) = P::read_picture(levels.get_host().get_file_system(), &name, seed) {
          tell(GameTravelled::Picture(picture));
        }

        let level: XrfResult<GameTravelLevel<P>> = Self::read(&levels, &host, name, reader.get_pool(), &progress);

        tell(GameTravelled::Level(Box::new(level)));
      },
    );

    Self {
      reading: Some(reading),
      entering: None,
      arrival: None,
      is_seamless,
    }
  }

  /// Returns the kind of load the change is.
  pub(crate) fn get_kind(&self) -> GameLoadKind {
    match self.is_seamless {
      true => GameLoadKind::SeamlessTravel,
      false => GameLoadKind::Travel,
    }
  }

  /// Follows the change in `simulation`, telling its news in `notices`: the loading picture, then the level read,
  /// handed to the loop to enter, a seamless change's one advance after telling it `Entering`, and once the loop took
  /// it, the level entered, which becomes the game's. Returns `None` while the change runs, else whether the level was
  /// entered or why not. A level a replay waits for that does not read faults its loop, as the replay cannot follow its
  /// recording without it.
  pub(crate) fn advance(
    &mut self,
    simulation: &mut GameSimulation,
    notices: &mut Vec<GameServerNotice<P>>,
  ) -> Option<Result<(), String>> {
    if let Some(level) = self.entering.take() {
      match Self::send_arrival(simulation.get_loop(), *level, true) {
        Ok(arrival) => self.arrival = Some(arrival),
        Err(refusal) => return Some(Err(format!("The level was not entered: {refusal}"))),
      }
    }

    let read: Vec<GameTravelled<P>> = self.reading.as_ref().map(Self::take).unwrap_or_default();

    for message in read {
      match message {
        GameTravelled::Picture(picture) => notices.push(GameServerNotice::Picture(picture)),
        GameTravelled::Level(level) => {
          self.reading = None;

          match *level {
            Ok(level) if self.is_seamless => {
              self.entering = Some(Box::new(level));
              notices.push(GameServerNotice::Entering);
            }
            Ok(level) => match Self::send_arrival(simulation.get_loop(), level, false) {
              Ok(arrival) => self.arrival = Some(arrival),
              Err(refusal) => return Some(Err(format!("The level was not entered: {refusal}"))),
            },
            Err(error) => {
              if simulation.get_loop().is_replaying() {
                simulation.get_loop().fault(&error);
              }

              return Some(Err(format!("The level did not load: {error}")));
            }
          }
        }
      }
    }

    let taken: Result<(), String> = match self.arrival.as_ref()?.answer.try_recv() {
      Ok(LoopAnswer {
        outcome: LoopOutcome::Taken,
        ..
      }) => Ok(()),
      Ok(LoopAnswer {
        outcome: LoopOutcome::Refused(refusal),
        ..
      }) => Err(refusal.to_string()),
      Err(TryRecvError::Empty) => return None,
      Err(TryRecvError::Disconnected) => Err(String::from("the game loop stopped before entering it")),
    };
    let GameArrival { entered, .. } = self.arrival.take()?;

    if let Err(refusal) = taken {
      return Some(Err(format!("The level was not entered: {refusal}")));
    }

    simulation.set_level(entered.name.clone());
    notices.push(GameServerNotice::Entered(Box::new(entered)));

    Some(Ok(()))
  }

  /// Takes the reading's messages since the last take, in order; a load that ended without a level reports a failure.
  fn take(reading: &GameLoadTask<GameTravelled<P>>) -> Vec<GameTravelled<P>> {
    reading.take(
      |travelled| matches!(travelled, GameTravelled::Level(_)),
      || GameTravelled::Level(Box::new(Err(XrfError::internal("reading the level panicked")))),
    )
  }

  /// Hands `level`'s simulated part to `game_loop`, supplied to a replay that waits for it or else sent, and steps the
  /// one tick that takes it under the hold; a seamless change holds nothing of its own, so its level is sent past the
  /// holds a menu or a developer's pause may have taken.
  ///
  /// # Errors
  ///
  /// Returns why the loop refused the level.
  fn send_arrival(
    game_loop: &GameLoop<GameState>,
    level: GameTravelLevel<P>,
    is_seamless: bool,
  ) -> Result<GameArrival<P>, LoopError> {
    let GameTravelLevel { entry, entered } = level;
    let command: GameCommand = GameCommand::World(GameWorldCommand::ReplaceLevel(Box::new(entry)));
    // A replay's waiting loop cannot run the step before it has the command, so the step is asked first and replaces a
    // developer's, which would run on once supplied. A live loop would run it at once, without the command.
    let answer: Receiver<LoopAnswer<GameError>> = if game_loop.is_replaying() {
      drop(game_loop.step(GamePauseReason::LOAD, 1));
      game_loop.supply(command)
    } else if is_seamless {
      game_loop.send_past_holds(command)?
    } else {
      let answer: Receiver<LoopAnswer<GameError>> = game_loop.send_answered(command)?;

      drop(game_loop.step(GamePauseReason::LOAD, 1));

      answer
    };

    Ok(GameArrival { entered, answer })
  }

  /// Reads level `name` for the world, shown through the parts' run `host`, and its simulated part on `pool`: the level
  /// beside its AI map, then its physics over the level's collision form, which the level's own reads share. The part
  /// reads its visuals through the level read for the world, which draws them.
  fn read(
    levels: &GameLevelLoader,
    host: &P::Host,
    name: String,
    pool: &ThreadPool,
    progress: &GameLoadProgress,
  ) -> XrfResult<GameTravelLevel<P>> {
    let graph_level: &GameGraphLevel = levels.find_level(&name)?;
    let game: &GameHost = levels.get_host();
    let tree: &GameFileSystem = game.get_file_system();
    let (opened, map): (XrfResult<(GameLevel, PhysicsWorld)>, XrfResult<GameLevelMap>) = pool.join(
      || {
        let level: GameLevel = progress.run(GameLoadStage::Level, || {
          xrf_profiler::scope!("travel level");
          GameLevel::open(game, &name, pool)
        })?;
        let physics: PhysicsWorld = progress.run(GameLoadStage::Physics, || {
          GameLevelLoader::read_physics(game, &level, &name)
        })?;

        Ok((level, physics))
      },
      || GameLevelLoader::read_map(tree, &name),
    );
    let (level, physics): (GameLevel, PhysicsWorld) = opened?;
    // A simulated part that does not read ends the change before the level's shown parts are read for nothing.
    let state: GameLevelState = levels.create_state(graph_level, physics, map?);
    let entry: GameLevelEntry = GameLevelEntry::new(state, level.create_visuals(tree));

    Ok(GameTravelLevel {
      entry,
      entered: GameServerEntered {
        name,
        level: P::read_level(host, tree, &level, pool),
        environment: level.get_environment().cloned(),
        heading: GameState::ARRIVAL_HEADING,
      },
    })
  }
}

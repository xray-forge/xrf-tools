use std::sync::Arc;
use std::sync::mpsc::TryRecvError;
use std::task::Waker;

use xrf_error::{XrfError, XrfResult};
use xrf_game_loop::{LoopAnswer, LoopOutcome};
use xrf_game_state::{GameCommand, GameLevelEntry, GameLevelState, GamePauseReason, GameWorldCommand};
use xrf_job::parallel::ThreadPool;

use crate::flow::game_server_entered::GameServerEntered;
use crate::flow::game_server_notice::GameServerNotice;
use crate::flow::game_simulation::GameSimulation;
use crate::host::game_file_system::GameFileSystem;
use crate::level::game_level::GameLevel;
use crate::load::game_load_parts::GameLoadParts;
use crate::load::game_load_progress::GameLoadProgress;
use crate::load::game_load_stage::GameLoadStage;
use crate::load::game_load_thread::GameLoadThread;
use crate::load::travel::game_arrival::GameArrival;
use crate::load::travel::game_travel_level::GameTravelLevel;
use crate::load::travel::game_travel_request::GameTravelRequest;
use crate::load::travel::game_travelled::GameTravelled;
use crate::session::game_level_loader::GameLevelLoader;

/// Level change of the running game: reads on its own thread while the loop holds, the level for the world and, when
/// the game enters it, its simulated part (`GameLevelLoader::read_state`), each on the pool at once, the part entered
/// with the visuals of the level read for the world, then what the parts `P` show it by. The level read is sent to the
/// loop to enter at a stepped tick. Dropped early, its thread finishes alone and its result is discarded.
pub(crate) struct GameTravel<P: GameLoadParts> {
  /// The level's reading; `None` once it answered.
  reading: Option<GameLoadThread<GameTravelled<P>>>,
  /// Levels the one read comes after when the loop entered it already (a replay); `None` when the game enters it.
  entered: Option<u32>,
  /// Level read and waiting on the loop; `None` until read.
  arrival: Option<GameArrival<P>>,
}

impl<P: GameLoadParts> GameTravel<P> {
  /// Starts reading the level `request` asks for on `pool`, reporting to `progress` and waking the runner through
  /// `waker` for each message.
  ///
  /// # Errors
  ///
  /// Returns an error when the thread cannot start.
  pub(crate) fn start(
    request: GameTravelRequest<P>,
    pool: Arc<ThreadPool>,
    progress: Arc<GameLoadProgress>,
    waker: Waker,
  ) -> XrfResult<Self> {
    let GameTravelRequest {
      levels,
      host,
      name,
      entered,
      seed,
    } = request;
    let is_entering: bool = entered.is_none();
    let reading: GameLoadThread<GameTravelled<P>> =
      GameLoadThread::spawn("xrf-game-travel", waker, move |tell: &dyn Fn(GameTravelled<P>)| {
        if let Some(picture) = P::read_picture(levels.get_host().get_file_system(), &name, seed) {
          tell(GameTravelled::Picture(picture));
        }

        let level: XrfResult<GameTravelLevel<P>> = Self::read(&levels, &host, name, is_entering, &pool, &progress);

        tell(GameTravelled::Level(Box::new(level)));
      })?;

    Ok(Self {
      reading: Some(reading),
      entered,
      arrival: None,
    })
  }

  /// Follows the change in `simulation`, telling its news in `notices`: the loading picture, then the level read, sent
  /// to the loop to enter at a stepped tick, and once the loop took it, the level entered, which becomes the game's.
  /// Returns `None` while the change runs, else whether the level was entered or why not. A level a replay entered
  /// that does not read is passed, so it is not read again.
  pub(crate) fn advance(
    &mut self,
    simulation: &mut GameSimulation,
    notices: &mut Vec<GameServerNotice<P>>,
  ) -> Option<Result<(), String>> {
    let read: Vec<GameTravelled<P>> = self.reading.as_ref().map(Self::take).unwrap_or_default();

    for message in read {
      match message {
        GameTravelled::Picture(picture) => notices.push(GameServerNotice::Picture(picture)),
        GameTravelled::Level(level) => {
          self.reading = None;

          match *level {
            Ok(level) => {
              if let Err(refusal) = self.send_arrival(simulation, level) {
                return Some(Err(format!("The level was not entered: {refusal}")));
              }
            }
            Err(error) => {
              // A level a replay entered is not read again each pump: the replay plays on unseen.
              if let Some(entered) = self.entered {
                simulation.pass_level(entered);
              }

              return Some(Err(format!("The level did not load: {error}")));
            }
          }
        }
      }
    }

    let arrival: &GameArrival<P> = self.arrival.as_ref()?;
    let taken: Result<(), String> = match &arrival.answer {
      None => Ok(()),
      Some(answer) => match answer.try_recv() {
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
      },
    };
    let GameArrival { level, entered, .. } = self.arrival.take()?;

    if let Err(refusal) = taken {
      return Some(Err(format!("The level was not entered: {refusal}")));
    }

    simulation.set_level(level.name.clone(), entered);
    notices.push(GameServerNotice::Entered(Box::new(GameServerEntered {
      name: level.name,
      entered,
      level: level.level,
      environment: level.environment,
    })));

    Some(Ok(()))
  }

  /// Takes the reading's messages since the last take, in order; a thread that ended without a level reports a panic.
  fn take(reading: &GameLoadThread<GameTravelled<P>>) -> Vec<GameTravelled<P>> {
    reading.take(
      |travelled| matches!(travelled, GameTravelled::Level(_)),
      || GameTravelled::Level(Box::new(Err(XrfError::internal("reading the level panicked")))),
    )
  }

  /// Sends `level`'s simulated part to `simulation`'s loop, which takes it at the one tick stepped under the hold, or
  /// waits no answer for one a replay entered already.
  ///
  /// # Errors
  ///
  /// Returns why the loop refused the level.
  fn send_arrival(&mut self, simulation: &GameSimulation, mut level: GameTravelLevel<P>) -> Result<(), String> {
    let arrival: GameArrival<P> = match (level.entry.take(), self.entered) {
      (Some(entry), _) => {
        let answer = simulation
          .get_loop()
          .send_answered(GameCommand::World(GameWorldCommand::ReplaceLevel(Box::new(entry))))
          .map_err(|refusal| refusal.to_string())?;

        drop(simulation.get_loop().step(GamePauseReason::LOAD, 1));

        GameArrival {
          level,
          answer: Some(answer),
          entered: simulation.get_entered() + 1,
        }
      }
      (None, entered) => GameArrival {
        level,
        answer: None,
        entered: entered.unwrap_or_default(),
      },
    };

    self.arrival = Some(arrival);

    Ok(())
  }

  /// Reads level `name` for the world, shown through the parts' run `host`, and its simulated part when `is_entering`,
  /// at once on `pool`; the part reads its visuals through the level read for the world, which draws them.
  fn read(
    levels: &GameLevelLoader,
    host: &P::Host,
    name: String,
    is_entering: bool,
    pool: &ThreadPool,
    progress: &GameLoadProgress,
  ) -> XrfResult<GameTravelLevel<P>> {
    let tree: &GameFileSystem = levels.get_host().get_file_system();
    let (level, state): (XrfResult<GameLevel>, XrfResult<Option<GameLevelState>>) = pool.join(
      || {
        progress.run(GameLoadStage::Level, || {
          xrf_profiler::scope!("travel level");
          GameLevel::open(tree, &name, pool)
        })
      },
      || {
        is_entering
          .then(|| progress.run(GameLoadStage::Physics, || levels.read_state(&name)))
          .transpose()
      },
    );
    let level: GameLevel = level?;
    // A simulated part that does not read ends the change before the level's shown parts are read for nothing.
    let entry: Option<GameLevelEntry> = state?.map(|state| GameLevelEntry::new(state, level.create_visuals(tree)));

    Ok(GameTravelLevel {
      name,
      level: P::read_level(host, tree, &level, pool),
      environment: level.get_environment().cloned(),
      entry,
    })
  }
}

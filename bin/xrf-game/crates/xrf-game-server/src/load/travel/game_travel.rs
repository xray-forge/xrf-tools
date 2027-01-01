use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::task::Waker;

use xrf_error::{XrfError, XrfResult};
use xrf_game_loop::{GameLoop, LoopAnswer, LoopError, LoopOutcome, LoopReply};
use xrf_game_state::{
  GameCommand, GameCommandKind, GameCommandSource, GameError, GamePauseReason, GameState, GameWorldCommand,
};
use xrf_streaming::{LoadPriority, LoadWorkers};

use crate::flow::game_server_notice::GameServerNotice;
use crate::flow::game_simulation::GameSimulation;
use crate::load::game_load_kind::GameLoadKind;
use crate::load::game_load_parts::GameLoadParts;
use crate::load::game_load_progress::GameLoadProgress;
use crate::load::game_load_task::GameLoadTask;
use crate::load::preload::game_preload::GamePreload;
use crate::load::travel::game_arrival::GameArrival;
use crate::load::travel::game_travel_level::GameTravelLevel;
use crate::load::travel::game_travel_reader::GameTravelReader;
use crate::load::travel::game_travel_request::GameTravelRequest;
use crate::session::game_level_loader::GameLevelLoader;

/// Level change of the running game, read on its own thread by [`GameTravelReader`]. The loop is held and enters the
/// level at a stepped tick; in a seamless change it plays on and enters at its next tick, even under a hold. Dropped
/// early, its reads finish and their results are discarded.
pub(crate) struct GameTravel<P: GameLoadParts> {
  /// Read of the loading picture; `None` once it answered, and for a seamless change, which shows no loading view.
  picture: Option<GameLoadTask<Option<P::Picture>>>,
  /// Preload the change waits for; `None` when there is none or it ended.
  waiting: Option<GameTravelWait<P>>,
  /// Read of the level; `None` before it starts and once it answered.
  reading: Option<GameLoadTask<XrfResult<GameTravelLevel<P>>>>,
  /// Level of a seamless change, sent to the loop at the next advance, after the view has covered on the `Entering`
  /// notice.
  entering: Option<Box<GameTravelLevel<P>>>,
  /// Level sent to the loop; `None` until it is read.
  arrival: Option<GameArrival<P>>,
  /// Whether the loop is left running or held as it is during the read, and enters the level at its next tick instead
  /// of a stepped one.
  is_seamless: bool,
}

/// Preload a change waits for, with the reader that starts once it ends and then finds the level open.
struct GameTravelWait<P: GameLoadParts> {
  preload: GamePreload<P>,
  reader: GameTravelReader<P>,
}

impl<P: GameLoadParts> GameTravel<P> {
  /// Starts reading the level of `request` on `workers`, or raises the priority of its preload and waits for it.
  /// Reports to `progress` and wakes `waker` for each message.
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
      preload,
      seed,
    } = request;
    let picture: Option<GameLoadTask<Option<P::Picture>>> = (!is_seamless).then(|| {
      let (levels, name): (GameLevelLoader, String) = (levels.clone(), name.clone());

      GameLoadTask::submit(workers, LoadPriority::Critical, waker.clone(), move |tell| {
        tell(P::read_picture(levels.get_host().get_file_system(), &name, seed));
      })
    });

    let reader: GameTravelReader<P> = GameTravelReader {
      levels,
      host,
      name,
      workers: workers.clone(),
      progress,
      waker,
    };
    let (waiting, reading) = match preload {
      Some(preload) => {
        preload.hurry();

        (Some(GameTravelWait { preload, reader }), None)
      }
      None => (None, Some(reader.start())),
    };

    Self {
      picture,
      waiting,
      reading,
      entering: None,
      arrival: None,
      is_seamless,
    }
  }

  /// Returns the kind of load of the change.
  pub(crate) fn get_kind(&self) -> GameLoadKind {
    match self.is_seamless {
      true => GameLoadKind::SeamlessTravel,
      false => GameLoadKind::Travel,
    }
  }

  /// Returns whether the change waits for a preload of level `name`.
  pub(crate) fn is_preloading(&self, name: &str) -> bool {
    self
      .waiting
      .as_ref()
      .is_some_and(|waiting| waiting.preload.get_name() == name)
  }

  /// Advances the change in `simulation` and adds its news to `notices`. Returns `None` while it runs, else whether the
  /// level was entered.
  ///
  /// A read level is sent to the loop, in a seamless change one advance after the `Entering` notice. A level a replay
  /// waits for faults the loop when it does not read, as the replay cannot go on without it.
  pub(crate) fn advance(
    &mut self,
    simulation: &mut GameSimulation,
    notices: &mut Vec<GameServerNotice<P>>,
  ) -> Option<Result<(), String>> {
    if let Some(level) = self.entering.take() {
      match Self::send_arrival(simulation.get_loop(), *level, true) {
        Ok(arrival) => self.arrival = Some(arrival),
        Err(error) => return Some(Err(format!("The level was not entered: {error}"))),
      }
    }

    self.follow_picture(notices);

    // A failed preload ends the wait too: the change then reads the level itself and reports the failure.
    if let Some(GameTravelWait { reader, .. }) = self.waiting.take_if(|waiting| waiting.preload.advance(notices)) {
      self.reading = Some(reader.start());
    }

    if let Some(level) = self.take_level() {
      match level {
        Ok(level) if self.is_seamless => {
          self.entering = Some(Box::new(level));
          notices.push(GameServerNotice::Entering);
        }
        Ok(level) => match Self::send_arrival(simulation.get_loop(), level, false) {
          Ok(arrival) => self.arrival = Some(arrival),
          Err(error) => return Some(Err(format!("The level was not entered: {error}"))),
        },
        Err(error) => {
          if simulation.get_loop().is_replaying() {
            simulation.get_loop().fault(&error);
          }

          return Some(Err(format!("The level did not load: {error}")));
        }
      }
    }

    let taken: Result<(), String> = match self.arrival.as_ref()?.answer.try_recv() {
      Ok(Ok(LoopAnswer {
        outcome: LoopOutcome::Taken,
        ..
      })) => Ok(()),
      Ok(Ok(LoopAnswer {
        outcome: LoopOutcome::Refused(error),
        ..
      })) => Err(error.to_string()),
      Ok(Err(error)) => Err(error.to_string()),
      Err(TryRecvError::Empty) => return None,
      Err(TryRecvError::Disconnected) => Err(String::from("the game loop stopped before entering it")),
    };
    let GameArrival { entered, .. } = self.arrival.take()?;

    if let Err(error) = taken {
      return Some(Err(format!("The level was not entered: {error}")));
    }

    simulation.set_level(entered.name.clone());
    notices.push(GameServerNotice::Entered(Box::new(entered)));

    Some(Ok(()))
  }

  /// Adds the loading picture to `notices` once read, if the level has one.
  fn follow_picture(&mut self, notices: &mut Vec<GameServerNotice<P>>) {
    if let Some(picture) = self
      .picture
      .as_ref()
      .and_then(|picture| picture.take(|_| true, || None).pop())
    {
      self.picture = None;
      notices.extend(picture.map(GameServerNotice::Picture));
    }
  }

  /// Takes the level or its error once read; `None` while it reads.
  fn take_level(&mut self) -> Option<XrfResult<GameTravelLevel<P>>> {
    let level: XrfResult<GameTravelLevel<P>> = self
      .reading
      .as_ref()?
      .take(|_| true, || Err(XrfError::internal("reading the level panicked")))
      .pop()?;

    self.reading = None;

    Some(level)
  }

  /// Sends `level`'s simulated part to `game_loop` and returns the pending arrival. A seamless change sends it past any
  /// hold. Any other change steps the one tick that takes it, and supplies it to the loop when a replay waits for it.
  ///
  /// # Errors
  ///
  /// Returns an error when the loop refuses the level.
  fn send_arrival(
    game_loop: &GameLoop<GameState>,
    level: GameTravelLevel<P>,
    is_seamless: bool,
  ) -> Result<GameArrival<P>, LoopError> {
    let GameTravelLevel { entry, entered } = level;
    let command: GameCommand = GameCommand {
      source: GameCommandSource::Server,
      kind: GameCommandKind::World(GameWorldCommand::ReplaceLevel(Box::new(entry))),
    };
    // A replay's waiting loop cannot step before it has the command, so the step is requested first. It also replaces a
    // developer's step, which would otherwise run on. A live loop would step at once, without the command.
    let answer: Receiver<LoopReply<GameError>> = if game_loop.is_replaying() {
      drop(game_loop.step(GamePauseReason::LOAD, 1));
      game_loop.supply(command)
    } else if is_seamless {
      game_loop.send_past_holds(command)?
    } else {
      let answer: Receiver<LoopReply<GameError>> = game_loop.send_answered(command)?;

      drop(game_loop.step(GamePauseReason::LOAD, 1));

      answer
    };

    Ok(GameArrival { entered, answer })
  }
}

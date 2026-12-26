use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::task::Waker;

use xrf_error::{XrfError, XrfResult};
use xrf_game_loop::{GameLoop, LoopAnswer, LoopError, LoopOutcome};
use xrf_game_state::{GameCommand, GameError, GamePauseReason, GameState, GameWorldCommand};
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

/// Level change of the running game: reads the level on its own thread ([`GameTravelReader`]) while the loop stands, or
/// plays on for a seamless one. The level read is handed to the loop, which enters it at a stepped tick, or a seamless
/// change's at its next, whatever holds it. Dropped early, its reads finish alone and their results are discarded.
pub(crate) struct GameTravel<P: GameLoadParts> {
  /// The loading picture's reading; `None` once it answered or for a seamless change, which shows no loading view.
  picture: Option<GameLoadTask<Option<P::Picture>>>,
  /// What the change waits for before it reads the level; `None` once it reads it, at once where nothing preloads it.
  waiting: Option<GameTravelWait<P>>,
  /// The level's reading; `None` while it waits to start and once it answered.
  reading: Option<GameLoadTask<XrfResult<GameTravelLevel<P>>>>,
  /// A seamless change's level read and told `Entering`, sent to the loop at the next advance, so a view covers before
  /// the loop stands the player on it; `None` otherwise.
  entering: Option<Box<GameTravelLevel<P>>>,
  /// Level read and waiting on the loop; `None` until read.
  arrival: Option<GameArrival<P>>,
  /// Whether the loop is left as it is while the level reads, playing or held by a person, and enters it at its next
  /// tick rather than one stepped.
  is_seamless: bool,
}

/// The preload of a change's level, still reading as the change began, and what reads the level once it ends, then
/// finding it open rather than reading it a second time.
struct GameTravelWait<P: GameLoadParts> {
  preload: GamePreload<P>,
  reader: GameTravelReader<P>,
}

impl<P: GameLoadParts> GameTravel<P> {
  /// Starts reading the level `request` asks for as a load of `workers`, or has it wait for its preload, hurried;
  /// reports to `progress` and wakes the runner through `waker` for each message.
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

  /// Returns the kind of load the change is.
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

  /// Follows the change in `simulation`, telling its news in `notices`: the loading picture, what its preload read, then
  /// the level read, handed to the loop to enter, a seamless change's one advance after telling it `Entering`, and once
  /// the loop took it, the level entered, which becomes the game's. Returns `None` while the change runs, else whether
  /// the level was entered or why not. A level a replay waits for that does not read faults its loop, as the replay
  /// cannot follow its recording without it.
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

    self.follow_picture(notices);

    // A preload that did not read ends the wait too: the change reads the level itself, and tells why it cannot.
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

  /// Tells the loading picture in `notices` once read, where the level has one.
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

  /// Takes the level once read, or why it was not; `None` while it reads.
  fn take_level(&mut self) -> Option<XrfResult<GameTravelLevel<P>>> {
    let level: XrfResult<GameTravelLevel<P>> = self
      .reading
      .as_ref()?
      .take(|_| true, || Err(XrfError::internal("reading the level panicked")))
      .pop()?;

    self.reading = None;

    Some(level)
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
}

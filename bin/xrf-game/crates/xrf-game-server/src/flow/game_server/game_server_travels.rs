use std::sync::Arc;

use xrf_error::{XrfError, XrfResult};
use xrf_game_state::GamePauseReason;

use crate::flow::game_server::GameServer;
use crate::flow::game_server_notice::GameServerNotice;
use crate::load::game_load_parts::GameLoadParts;
use crate::load::game_load_progress::GameLoadProgress;
use crate::load::game_load_stage::GameLoadStage;
use crate::load::game_load_work::GameLoadWork;
use crate::load::preload::game_preload::GamePreload;
use crate::load::travel::game_travel::GameTravel;
use crate::load::travel::game_travel_request::GameTravelRequest;

impl<P: GameLoadParts> GameServer<P> {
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

  /// Starts a level change to the level a replay's loop waits for, once no load runs. A change that cannot start faults
  /// the loop.
  pub(super) fn follow_replay(&mut self) {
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

  /// Reports each finished preload and forgets it.
  pub(super) fn advance_preloads(&mut self) {
    let notices: &mut Vec<GameServerNotice<P>> = &mut self.notices;

    self.preloads.retain(|preload| !preload.advance(notices));
  }
}

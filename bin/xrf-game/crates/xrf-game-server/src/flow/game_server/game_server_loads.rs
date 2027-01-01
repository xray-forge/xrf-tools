use std::sync::Arc;
use std::time::Instant;

use xrf_game_state::GamePauseReason;

use crate::flow::game_server::GameServer;
use crate::flow::game_server_notice::GameServerNotice;
use crate::load::game_load::GameLoad;
use crate::load::game_load_id::GameLoadId;
use crate::load::game_load_kind::GameLoadKind;
use crate::load::game_load_parts::GameLoadParts;
use crate::load::game_load_progress::GameLoadProgress;
use crate::load::game_load_work::GameLoadWork;

impl<P: GameLoadParts> GameServer<P> {
  /// Begins a load of `work` shown as `name`, whose stages report to `progress`, and sends a `Loading` notice.
  pub(super) fn begin_load(
    &mut self,
    work: GameLoadWork<P>,
    name: String,
    progress: Arc<GameLoadProgress>,
  ) -> GameLoadId {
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

  /// Returns the id of the next load.
  fn next_load(&mut self) -> GameLoadId {
    let load: GameLoadId = GameLoadId::new(self.loads);

    self.loads += 1;

    load
  }

  /// Releases load `id`, whose view ended or gave way. The load settles once the server's work also ended. An id other
  /// than the current load's is ignored.
  pub fn release(&mut self, id: GameLoadId) {
    if let Some(load) = self.load.as_mut().filter(|load| load.id == id) {
      load.is_released = true;
      self.settle_load();
    }
  }

  /// Returns the unfinished work of the current load, if any.
  pub(super) fn get_work_mut(&mut self) -> Option<&mut GameLoadWork<P>> {
    self.load.as_mut()?.work.as_mut()
  }

  /// Advances the load's level change or restore, and ends or fails the load with it.
  pub(super) fn advance_load(&mut self) {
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

  /// Ends the work of the current load, which settles once its view released it too.
  pub(super) fn end_work(&mut self) {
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
  pub(super) fn fail_load(&mut self, failure: String) {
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
}

use xrf_renderer_contract::RenderSettleReport;

use crate::load::game_loading_end::GameLoadingEnd;

/// Camera cut that ends a load once the view has drawn it whole, identified so that an earlier cut never does.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum GameLoadingCut {
  /// First frame of a newly shown level. Only the new scene's reports are read, and none settles before that frame.
  Scene,
  /// Cut of a save restored in place, numbered past `before`.
  ///
  /// `before` is the camera manager's `get_restored_cut`, read before the loop could restore the save.
  Restore { before: u64 },
}

impl GameLoadingCut {
  /// Returns whether the view has drawn the load's cut whole.
  ///
  /// `settled` is the latest numbered cut the scene settled, and `restored` the camera manager's latest restore cut.
  pub(crate) fn is_settled(self, settled: u64, restored: u64) -> bool {
    match self {
      Self::Scene => settled > 0,
      Self::Restore { before } => restored > before && settled >= restored,
    }
  }

  /// Returns how the wait for the cut ended, or `None` while it lasts.
  ///
  /// `is_ready` is the level's state, `settle` the view's report and `restored` the camera manager's latest restore
  /// cut.
  pub(crate) fn find_end(self, is_ready: bool, settle: RenderSettleReport, restored: u64) -> Option<GameLoadingEnd> {
    let is_declared: bool = match self {
      Self::Scene => true,
      Self::Restore { before } => restored > before,
    };

    if !is_ready {
      None
    } else if self.is_settled(settle.settled, restored) {
      Some(GameLoadingEnd::Settled)
    } else if settle.is_hidden && is_declared {
      Some(GameLoadingEnd::Unseen)
    } else {
      None
    }
  }
}

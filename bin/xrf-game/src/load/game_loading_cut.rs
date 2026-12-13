use xrf_renderer_contract::RenderSettleReport;

use crate::load::game_loading_end::GameLoadingEnd;

/// The cut a load waits for the view to draw whole, by what identifies it, so no cut of the place before ends it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum GameLoadingCut {
  /// A level shown anew: its scene is the identity, its reports alone heard and none settled before its first frame,
  /// which is a cut.
  Scene,
  /// A save put in place over the level shown: the cut declared for it, numbered past `before` (the camera manager's
  /// `get_restored_cut` read before the loop could put it in place).
  Restore { before: u64 },
}

impl GameLoadingCut {
  /// Whether the view drew the load's own cut whole, `settled` being the latest numbered cut its scene settled and
  /// `restored` the camera manager's latest restore cut (`get_restored_cut`).
  pub(crate) fn is_settled(self, settled: u64, restored: u64) -> bool {
    match self {
      Self::Scene => settled > 0,
      Self::Restore { before } => restored > before && settled >= restored,
    }
  }

  /// How the wait for the load's cut ends on a level `is_ready` or not, the view's `settle` and the camera manager's
  /// latest restore cut `restored`: settled once the view drew the cut whole, or unseen once the level is ready and the
  /// cut declared while the view draws nothing; none while it waits.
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

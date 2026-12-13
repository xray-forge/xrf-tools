use xrf_game_objects::{ObjectTeleports, TeleportKind};

/// What one drawn frame of the view stood on, against which the next drawn frame tells its jump however many ticks lie
/// between them: the loop's loads, the actor's teleports and the view's own cuts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GameViewMarks {
  /// Loads the loop put in place (`LoopFrame::restores`).
  pub(crate) restores: u64,
  /// The actor's teleports (`GameFrame::teleports`).
  pub(crate) teleports: ObjectTeleports,
  /// The view's own cuts (`GameView::cuts`).
  pub(crate) cuts: u64,
}

impl GameViewMarks {
  /// Returns the strongest jump of the view since the frame drawn on `before`: a cut across a load or a cut of the
  /// view's own, else, while it follows the actor (`is_actor`), the actor's strongest teleport between them.
  pub(crate) fn find_teleport_since(&self, before: &Self, is_actor: bool) -> Option<TeleportKind> {
    if self.restores != before.restores || self.cuts != before.cuts {
      return Some(TeleportKind::Cut);
    }

    match is_actor {
      true => self.teleports.find_kind_since(&before.teleports),
      false => None,
    }
  }
}

use xrf_game_objects::{ObjectTeleports, TeleportKind};

/// Counts of jumps at one drawn frame, which the next one compares, with any number of ticks between them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GameViewMarks {
  /// Restores of the loop (`LoopFrame::restores`).
  pub(crate) restores: u64,
  /// Teleports of the actor (`GameFrame::teleports`).
  pub(crate) teleports: ObjectTeleports,
  /// Cuts of the view itself (`GameViewState::cuts`).
  pub(crate) cuts: u64,
}

impl GameViewMarks {
  /// Returns the strongest jump of the view since `before`.
  ///
  /// A restore or a cut of the view itself is a cut. Otherwise it is the actor's strongest teleport, when the view
  /// follows the actor (`is_actor`).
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

use crate::camera::camera_jump::CameraJump;

/// The jumps a viewport's camera has made since the viewport was made: every one, and the cuts of them, with the number
/// its host gave the latest cut it declared.
///
/// Each reader keeps the counts it last saw and asks what changed since (`find_since`), so a reader that skips frames
/// still hears every jump made while it did.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct CameraJumps {
  pub count: u64,
  pub cuts: u64,
  /// The host's own number for the latest cut it declared (`WorldHostView::cut`), by which the view tells back the cut
  /// it drew whole (`RenderSettleReport`): 0 for a camera whose driver numbers none. Cuts the renderer counts or
  /// guesses alone carry no number, so nothing waits on them.
  pub declared: u64,
  /// Whether what drives the camera declares every jump it makes, so a frame with none declared only moved, however
  /// far or fast; where not, a reader may take a move past any camera's travel for a cut nobody declared.
  pub is_complete: bool,
}

impl CameraJumps {
  /// Counts a jump of `kind`.
  pub fn count(&mut self, kind: CameraJump) {
    self.count = self.count.wrapping_add(1);

    if kind == CameraJump::Cut {
      self.cuts = self.cuts.wrapping_add(1);
    }
  }

  /// The strongest jump made since `before` was read: a cut where any was, else a snap, none where it never jumped.
  pub fn find_since(&self, before: &Self) -> Option<CameraJump> {
    if self.cuts != before.cuts {
      Some(CameraJump::Cut)
    } else if self.count != before.count {
      Some(CameraJump::Snap)
    } else {
      None
    }
  }
}

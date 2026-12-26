use crate::camera::camera_jump::CameraJump;

/// Counts of the jumps a viewport's camera has made since the viewport was created.
///
/// A reader keeps the counts it last saw and compares them through [`Self::find_since`], so it misses no jump when it
/// skips frames.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct CameraJumps {
  pub count: u64,
  pub cuts: u64,
  /// Host's own number of the latest cut it declared (`WorldHostView::cut`), or 0 when the host numbers none.
  ///
  /// The view reports it in `RenderSettleReport` once it has drawn that cut completely. Cuts the renderer detects
  /// itself carry no number.
  pub declared: u64,
  /// Whether the camera's driver declares every jump.
  ///
  /// When false, a reader may take a move too large for any camera as an undeclared cut.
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

  /// Returns the strongest jump made since `before` was read, or `None` when there was none.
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

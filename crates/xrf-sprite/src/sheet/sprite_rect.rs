/// Where a sprite sits on its sheet, in pixels.
///
/// Its edges saturate, because the numbers are whatever a config or a description declares: a rectangle past `u32` is
/// then caught as outside its sheet rather than wrapping back inside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SpriteRect {
  pub(crate) x: u32,
  pub(crate) y: u32,
  pub(crate) w: u32,
  pub(crate) h: u32,
}

impl SpriteRect {
  /// The column after its last one.
  pub(crate) fn get_right(&self) -> u32 {
    self.x.saturating_add(self.w)
  }

  /// The row after its last one.
  pub(crate) fn get_bottom(&self) -> u32 {
    self.y.saturating_add(self.h)
  }

  /// Whether a sheet of `width` by `height` holds the whole of it.
  pub(crate) fn is_within(&self, width: u32, height: u32) -> bool {
    self.get_right() <= width && self.get_bottom() <= height
  }
}

/// Pixel rectangle of a UI overlay texture, `right` and `bottom` exclusive; empty when either side has zero length.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct UiOverlayRegion {
  pub left: u32,
  pub top: u32,
  pub right: u32,
  pub bottom: u32,
}

impl UiOverlayRegion {
  /// Creates a `width` × `height` region at `left` and `top`.
  pub(crate) fn new(left: u32, top: u32, width: u32, height: u32) -> Self {
    Self {
      left,
      top,
      right: left + width,
      bottom: top + height,
    }
  }

  pub(crate) fn is_empty(&self) -> bool {
    self.right <= self.left || self.bottom <= self.top
  }

  pub(crate) fn get_width(&self) -> u32 {
    self.right.saturating_sub(self.left)
  }

  pub(crate) fn get_height(&self) -> u32 {
    self.bottom.saturating_sub(self.top)
  }

  /// Returns the smallest region covering both; an empty region adds nothing.
  pub(crate) fn union(self, other: Self) -> Self {
    if self.is_empty() {
      return other;
    }

    if other.is_empty() {
      return self;
    }

    Self {
      left: self.left.min(other.left),
      top: self.top.min(other.top),
      right: self.right.max(other.right),
      bottom: self.bottom.max(other.bottom),
    }
  }
}

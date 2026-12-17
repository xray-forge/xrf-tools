use serde::{Deserialize, Serialize};

/// A rectangle by its top left corner and size, the engine's `_rect<T>`, which keeps two corners instead: `Frect` in
/// `f32` (the default), or whole units as pixels of an image and cells of a grid.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Rect<T = f32> {
  pub x: T,
  pub y: T,
  pub width: T,
  pub height: T,
}

impl<T> Rect<T> {
  pub const fn new(x: T, y: T, width: T, height: T) -> Self {
    Self { x, y, width, height }
  }
}

/// Its edges saturate, because the numbers are whatever a config or a description declares: a rectangle past `u32` is
/// then caught as outside what should hold it rather than wrapping back inside.
impl Rect<u32> {
  /// The column after its last one.
  pub const fn get_right(&self) -> u32 {
    self.x.saturating_add(self.width)
  }

  /// The row after its last one.
  pub const fn get_bottom(&self) -> u32 {
    self.y.saturating_add(self.height)
  }

  /// How many units it covers.
  pub const fn get_area(&self) -> u32 {
    self.width.saturating_mul(self.height)
  }

  /// Whether `width` by `height` units from the origin hold the whole of it.
  pub const fn is_within(&self, width: u32, height: u32) -> bool {
    self.get_right() <= width && self.get_bottom() <= height
  }

  /// What both cover, or `None` where they share nothing.
  pub fn intersect(&self, other: &Self) -> Option<Self> {
    let x: u32 = self.x.max(other.x);
    let y: u32 = self.y.max(other.y);
    let right: u32 = self.get_right().min(other.get_right());
    let bottom: u32 = self.get_bottom().min(other.get_bottom());

    (x < right && y < bottom).then(|| Self::new(x, y, right - x, bottom - y))
  }

  /// The same rectangle in units `factor` times smaller, so as many times more of them.
  #[must_use]
  pub const fn scaled(&self, factor: u32) -> Self {
    Self::new(
      self.x.saturating_mul(factor),
      self.y.saturating_mul(factor),
      self.width.saturating_mul(factor),
      self.height.saturating_mul(factor),
    )
  }
}

#[cfg(test)]
mod tests {
  use super::Rect;

  #[test]
  fn shares_what_both_cover_and_nothing_where_they_only_touch() {
    let rect: Rect<u32> = Rect::new(20, 0, 6, 2);

    assert_eq!(rect.intersect(&Rect::new(21, 1, 2, 4)), Some(Rect::new(21, 1, 2, 1)));
    assert_eq!(rect.intersect(&Rect::new(26, 0, 1, 1)), None);
  }

  #[test]
  fn is_within_what_holds_the_whole_of_it() {
    assert!(Rect::new(2, 1, 2, 3).is_within(4, 4));
    assert!(!Rect::new(2, 1, 3, 3).is_within(4, 4));
  }

  #[test]
  fn stays_outside_where_its_edges_pass_the_largest_number() {
    let rect: Rect<u32> = Rect::new(u32::MAX / 2, 0, 1, 1).scaled(50);

    assert_eq!((rect.x, rect.get_right()), (u32::MAX, u32::MAX));
    assert!(!Rect::new(u32::MAX - 1, 0, 10, 1).is_within(100, 100));
  }
}

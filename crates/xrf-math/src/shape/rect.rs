use serde::{Deserialize, Serialize};

/// Rectangle by its top left corner and size, where the engine's `_rect<T>` keeps two corners.
///
/// It is `f32` by default, as `Frect`, or whole units such as pixels or grid cells.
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

/// Edges saturate, so a declared rectangle past `u32` is caught as out of bounds rather than wrapping back inside.
impl Rect<u32> {
  /// Returns the column after the last one.
  pub const fn get_right(&self) -> u32 {
    self.x.saturating_add(self.width)
  }

  /// Returns the row after the last one.
  pub const fn get_bottom(&self) -> u32 {
    self.y.saturating_add(self.height)
  }

  /// Returns the number of units covered.
  pub const fn get_area(&self) -> u32 {
    self.width.saturating_mul(self.height)
  }

  /// Returns whether the rectangle fits in `width` by `height` units from the origin.
  pub const fn is_within(&self, width: u32, height: u32) -> bool {
    self.get_right() <= width && self.get_bottom() <= height
  }

  /// Returns the overlap of both rectangles, or `None` where they share nothing.
  pub fn intersect(&self, other: &Self) -> Option<Self> {
    let x: u32 = self.x.max(other.x);
    let y: u32 = self.y.max(other.y);
    let right: u32 = self.get_right().min(other.get_right());
    let bottom: u32 = self.get_bottom().min(other.get_bottom());

    (x < right && y < bottom).then(|| Self::new(x, y, right - x, bottom - y))
  }

  /// Returns the same rectangle in units `factor` times smaller, multiplying the corner and size.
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

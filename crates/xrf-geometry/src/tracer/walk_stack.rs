/// Number of entries a [`WalkStack`] holds in place.
const HELD: usize = 64;

/// A stack of the boxes a walk still has to visit. The first [`HELD`] are held in place, which few walks exceed, and
/// the rest go to a list. Allocating a list for each ray made the walk take 1.25 times as long.
pub(crate) struct WalkStack<T> {
  held: [T; HELD],
  held_count: usize,
  /// Entries added while every place was taken.
  spilled: Vec<T>,
}

impl<T: Copy> WalkStack<T> {
  /// Creates a stack holding only `first`.
  #[inline]
  pub(crate) fn new(first: T) -> Self {
    Self {
      held: [first; HELD],
      held_count: 1,
      spilled: Vec::new(),
    }
  }

  #[inline]
  pub(crate) fn push(&mut self, value: T) {
    if let Some(place) = self.held.get_mut(self.held_count) {
      *place = value;
      self.held_count += 1;
    } else {
      self.spilled.push(value);
    }
  }

  #[inline]
  pub(crate) fn pop(&mut self) -> Option<T> {
    if let Some(value) = self.spilled.pop() {
      return Some(value);
    }

    self.held_count = self.held_count.checked_sub(1)?;

    Some(self.held[self.held_count])
  }
}

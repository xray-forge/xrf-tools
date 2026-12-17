/// The boxes a [`WalkStack`] holds in place.
const HELD: usize = 64;

/// The boxes a walk is still to come to, the last one added first. A walk rarely waits on more than [`HELD`], which
/// are held in place, so it allocates nothing, where a list allocated for each ray cost a quarter as much again as the
/// walk; a deeper tree's go to a list.
pub(crate) struct WalkStack<T> {
  held: [T; HELD],
  held_count: usize,
  /// Those added while every place was taken.
  spilled: Vec<T>,
}

impl<T: Copy> WalkStack<T> {
  /// A stack of `first` alone.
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

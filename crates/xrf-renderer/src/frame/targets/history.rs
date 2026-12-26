/// Double buffer a feature keeps between frames: one side is written this frame while the other holds the previous
/// frame.
///
/// The sides are swapped once the frame is submitted.
pub(crate) struct History<T> {
  sides: [T; 2],
  /// Index of the side written this frame.
  index: usize,
  /// Whether the read side holds a frame.
  is_valid: bool,
  /// Frames swapped since creation or the last restart.
  frame: u32,
  /// Frames accumulated in the read side, reset when the history is invalidated.
  held: u32,
}

impl<T> History<T> {
  /// Creates both sides with `make`, which receives the side's index; neither holds a frame yet.
  pub(crate) fn new(mut make: impl FnMut(usize) -> T) -> Self {
    Self {
      sides: [make(0), make(1)],
      index: 0,
      is_valid: false,
      frame: 0,
      held: 0,
    }
  }

  /// Returns the history in `slot`, recreating it with `make` when it is missing or `is_fitting` rejects it.
  pub(crate) fn fit(
    slot: &mut Option<Self>,
    is_fitting: impl FnOnce(&Self) -> bool,
    make: impl FnMut(usize) -> T,
  ) -> &mut Self {
    if slot.as_ref().is_some_and(|history| !is_fitting(history)) {
      *slot = None;
    }

    slot.get_or_insert_with(|| Self::new(make))
  }

  /// Returns the side written this frame.
  pub(crate) fn get_written(&self) -> &T {
    &self.sides[self.index]
  }

  /// Returns the side read this frame, which the previous frame wrote.
  pub(crate) fn get_read(&self) -> &T {
    &self.sides[1 - self.index]
  }

  /// Returns both sides, the written one first.
  pub(crate) fn get_sides(&self) -> [&T; 2] {
    [self.get_written(), self.get_read()]
  }

  /// Returns whether the read side holds a frame.
  pub(crate) fn is_valid(&self) -> bool {
    self.is_valid
  }

  /// Returns the frames swapped since creation or the last restart.
  pub(crate) fn get_frame(&self) -> u32 {
    self.frame
  }

  /// Returns the frames still needed after this one to accumulate `length` frames.
  pub(crate) fn count_warm_up_frames(&self, length: u32) -> u32 {
    length.saturating_sub(self.held.saturating_add(1))
  }

  /// Swaps the sides, so the next frame reads what this one wrote.
  pub(crate) fn swap(&mut self) {
    self.index = 1 - self.index;
    self.is_valid = true;
    self.frame = self.frame.wrapping_add(1);
    self.held = self.held.saturating_add(1);
  }

  /// Discards the accumulated frames, so the next frame has nothing to read.
  pub(crate) fn invalidate(&mut self) {
    self.is_valid = false;
    self.held = 0;
  }

  /// Discards the accumulated frames and resets the frame count.
  pub(crate) fn restart(&mut self) {
    self.is_valid = false;
    self.frame = 0;
    self.held = 0;
  }
}

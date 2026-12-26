/// Work drawn only every few frames, offered to the frame's `TimeSliceScheduler` with its size, its equal parts and its
/// longest wait.
#[derive(Clone, Copy, Debug)]
pub(crate) struct TimeSliceJob {
  /// Names of the passes that draw it, as in the GPU timer; the first is the key its cost is learned under.
  pub passes: &'static [&'static str],
  /// Milliseconds per unit before any were measured.
  pub seed: f32,
  /// Amount of work in units: texels, or one for a job drawn whole.
  pub units: f32,
  /// Equal parts the job can be split into; one for a job drawn whole.
  pub parts: u32,
  /// Minimum parts granted once the deadline has passed, so a split job keeps the pace of a whole one.
  pub parts_least: u32,
  /// Maximum frames it may wait; zero for a job that must draw this frame whatever the budget.
  pub wait_most: u32,
  /// Frames until it must be drawn at any cost, when a longer wait would be visible; `None` when it may be late.
  pub hard_deadline: Option<u32>,
}

impl TimeSliceJob {
  /// Creates a job that must draw this frame whatever the budget.
  pub(crate) fn new_now(passes: &'static [&'static str], seed: f32, units: f32) -> Self {
    Self {
      passes,
      seed,
      units,
      parts: 1,
      parts_least: 1,
      wait_most: 0,
      hard_deadline: None,
    }
  }

  /// Creates a job that may wait up to `wait_most` frames.
  pub(crate) fn new_waiting(passes: &'static [&'static str], seed: f32, units: f32, wait_most: u32) -> Self {
    Self {
      passes,
      seed,
      units,
      parts: 1,
      parts_least: 1,
      wait_most: wait_most.max(1),
      hard_deadline: None,
    }
  }

  /// Splits the job into `parts` equal parts, of which a frame may draw as many as fit its budget, and at least
  /// `parts_least` once the job is overdue.
  pub(crate) fn in_parts(self, parts: u32, parts_least: u32) -> Self {
    let parts: u32 = parts.max(1);

    Self {
      parts,
      parts_least: parts_least.clamp(1, parts),
      ..self
    }
  }

  /// Sets the frames until the job must be drawn at any cost; `None` allows it to be late.
  pub(crate) fn with_hard_deadline(self, frames: Option<u32>) -> Self {
    Self {
      hard_deadline: frames,
      ..self
    }
  }

  pub(crate) fn is_now(&self) -> bool {
    self.wait_most == 0
  }
}

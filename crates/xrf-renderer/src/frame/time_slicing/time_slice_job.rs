/// Work drawn once in so many frames, offered to the frame's `TimeSliceScheduler`: the passes that draw it, how much of
/// it there is, the equal parts it may be drawn in, and how long it may wait.
#[derive(Clone, Copy, Debug)]
pub(crate) struct TimeSliceJob {
  /// The passes that draw it, as the timer names them; the first names what its cost is learned under.
  pub passes: &'static [&'static str],
  /// Milliseconds a unit costs before the timer measured any.
  pub seed: f32,
  /// How much it draws, in the units its cost is counted by: texels, or one where it is drawn whole.
  pub units: f32,
  /// The equal parts its units split into, of which a frame may be granted any number; one where it is drawn whole.
  pub parts: u32,
  /// The parts a grant past its deadline gives at least, so a job in many parts keeps the pace it would whole.
  pub parts_least: u32,
  /// Frames it may wait at most; none for a job drawn this frame whatever the budget.
  pub wait_most: u32,
  /// Frames until it must draw whatever the frame carries, its owner then offering it as due now, where waiting longer
  /// would show; none where one past its wait is only late.
  pub hard_deadline: Option<u32>,
}

impl TimeSliceJob {
  /// A job drawn this frame whatever the budget: one never drawn, or one whose waiting would show.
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

  /// A job that may wait up to `wait_most` frames.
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

  /// The same job split into `parts` equal parts, a frame granted as many as fit what is left of its budget, and at
  /// least `parts_least` once it waited as long as it may.
  pub(crate) fn in_parts(self, parts: u32, parts_least: u32) -> Self {
    let parts: u32 = parts.max(1);

    Self {
      parts,
      parts_least: parts_least.clamp(1, parts),
      ..self
    }
  }

  /// The same job, which must draw in `frames` frames whatever they carry; none where it may be late.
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

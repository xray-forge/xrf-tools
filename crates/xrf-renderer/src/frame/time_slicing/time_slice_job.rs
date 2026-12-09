/// Work drawn once in so many frames, offered to the frame's `TimeSliceScheduler`: the passes that draw it, how much of
/// it there is, the equal parts it may be drawn in, and how long it may still wait.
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
  /// Frames it has waited for a draw.
  pub waited: u32,
  /// Frames it may wait at most; none for a job drawn this frame whatever the budget.
  pub wait_most: u32,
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
      waited: 0,
      wait_most: 0,
    }
  }

  /// A job that may wait up to `wait_most` frames, having waited `waited`.
  pub(crate) fn new_waiting(
    passes: &'static [&'static str],
    seed: f32,
    units: f32,
    waited: u32,
    wait_most: u32,
  ) -> Self {
    Self {
      passes,
      seed,
      units,
      parts: 1,
      parts_least: 1,
      waited,
      wait_most: wait_most.max(1),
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

  pub(crate) fn is_now(&self) -> bool {
    self.wait_most == 0
  }

  /// Whether it waited as long as it may.
  pub(crate) fn is_overdue(&self) -> bool {
    !self.is_now() && self.waited >= self.wait_most
  }

  /// Whether it waited a frame past its limit; such a job is never deferred again.
  pub(crate) fn is_late(&self) -> bool {
    !self.is_now() && self.waited > self.wait_most
  }

  /// How near its deadline it stands: the share of its wait it will have used by this frame's end.
  pub(crate) fn get_urgency(&self) -> f32 {
    (self.waited + 1) as f32 / self.wait_most.max(1) as f32
  }
}

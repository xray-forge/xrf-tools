/// Frame after a tick, shared whole with presentation; only frames and events leave the simulation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoopFrame<F> {
  pub tick: u64,
  /// Loads put in place since the loop began (`LoopStepper::restore`).
  ///
  /// A change between two frames means the state was replaced, so nothing moved from one to the other.
  pub restores: u64,
  pub state: F,
}

impl<F> LoopFrame<F> {
  /// Returns whether a load was put in place between `previous` and this frame.
  pub fn is_restored_since(&self, previous: &Self) -> bool {
    self.restores != previous.restores
  }
}

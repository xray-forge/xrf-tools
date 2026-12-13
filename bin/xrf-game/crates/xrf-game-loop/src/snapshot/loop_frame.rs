/// Frame presentation reads after a tick: the tick and the game state's frame, shared whole. Besides events, the only
/// way state leaves the simulation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoopFrame<F> {
  pub tick: u64,
  /// Loads put in place since the loop began (`LoopStepper::restore`): a change between two frames means the state was
  /// replaced, not stepped, so nothing in it moved from the one before.
  pub restores: u64,
  pub state: F,
}

impl<F> LoopFrame<F> {
  /// Returns whether a load was put in place between `previous` and this frame.
  pub fn is_restored_since(&self, previous: &Self) -> bool {
    self.restores != previous.restores
  }
}

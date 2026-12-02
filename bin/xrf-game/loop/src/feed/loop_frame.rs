/// Frame presentation reads after a tick: the tick and the game state's frame, shared whole. Besides events, the only
/// way state leaves the simulation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoopFrame<F> {
  pub tick: u64,
  pub state: F,
}

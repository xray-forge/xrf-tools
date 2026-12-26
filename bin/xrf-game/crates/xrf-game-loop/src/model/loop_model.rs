/// Model built by a subscription's read, with the tick of the state it was built from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoopModel<M> {
  /// Tick the state stood at when the model was built.
  pub tick: u64,
  pub model: M,
}

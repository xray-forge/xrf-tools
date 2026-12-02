/// One-off simulation event for presentation, stamped with its tick.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoopEvent<E> {
  pub tick: u64,
  pub event: E,
}

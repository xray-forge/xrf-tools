/// One-off simulation event for presentation, stamped with its tick.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoopEvent<E> {
  pub tick: u64,
  /// Loads put in place before the step that told it, as `LoopFrame` counts them.
  pub restores: u64,
  pub event: E,
}

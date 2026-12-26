use std::hint::black_box;

/// Timing of a call too short to time alone.
pub struct BenchCalls;

impl BenchCalls {
  /// Calls `call` with each of `inputs`, hiding inputs and results from the optimizer.
  pub fn run_each<T, R>(inputs: &[T], call: impl Fn(&T) -> R) {
    for input in black_box(inputs) {
      black_box(call(input));
    }
  }
}

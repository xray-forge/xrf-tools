use std::hint::black_box;

/// Timing a call too short to time alone, over a slice of inputs in one iteration.
pub struct BenchCalls;

impl BenchCalls {
  /// Calls `call` with each of `inputs`, hiding the inputs and every answer from the optimizer.
  pub fn run_each<T, R>(inputs: &[T], call: impl Fn(&T) -> R) {
    for input in black_box(inputs) {
      black_box(call(input));
    }
  }
}

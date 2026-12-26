/// Driver's frame pacing for a device (NVIDIA's sleep mode): Reflex Low Latency and its Boost.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ReflexSleepMode {
  /// Whether each frame starts just in time for the GPU, so none waits in its queue.
  pub is_low_latency: bool,
  /// Whether the GPU stays at its highest clocks under any load, which costs power and lowers latency when the CPU
  /// limits the frame rate.
  pub is_boost: bool,
}

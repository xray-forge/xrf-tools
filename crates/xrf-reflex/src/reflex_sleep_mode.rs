/// How the driver paces a device's frames through its sleep (NVIDIA's sleep mode): Reflex Low Latency and its Boost.
/// The driver's own frame rate limit is left off: the application keeps its limit itself.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ReflexSleepMode {
  /// Whether the frame starts just in time for the GPU, so no frame waits queued for it.
  pub is_low_latency: bool,
  /// Whether the GPU is held at its highest clocks whatever its load, which lowers latency where the CPU bounds the
  /// frame at the cost of power.
  pub is_boost: bool,
}

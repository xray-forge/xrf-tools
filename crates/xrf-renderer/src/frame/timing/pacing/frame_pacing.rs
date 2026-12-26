/// Timing of a frame's start relative to its present under a frame rate limit.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum FramePacing {
  /// Sleeps until a lead before the due time, then waits out the rest just before presenting.
  ///
  /// The lead's margin covers a late wake, so cameras may be read up to that much earlier than needed.
  #[default]
  Present,
  /// Waits exactly until the start, before cameras are read and a low-latency window's image is acquired, so the frame
  /// is ready just before its due present. NVIDIA Reflex's low latency mode sleeps at the same point.
  LowLatency,
}

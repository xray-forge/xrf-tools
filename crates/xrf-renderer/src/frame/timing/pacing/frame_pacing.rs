/// Timing of a frame's start and of its showing under a frame rate limit.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum FramePacing {
  /// Sleeps until a lead before the due time, then waits out the rest just before submitting. Frames are shown as the
  /// GPU finishes them.
  ///
  /// The lead's margin covers a late wake, so cameras may be read up to that much earlier than needed.
  #[default]
  Standard,
  /// Waits exactly until the start, before cameras are read and a low-latency window's image is acquired, so the frame
  /// is ready just before its due submission, and shows frames at even times.
  ///
  /// NVIDIA Reflex's low latency mode sleeps at the same point.
  LowLatency,
}

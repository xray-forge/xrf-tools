/// How a limited frame rate times a frame's start against the present it holds to the step.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum FramePacing {
  /// The frame starts a slept lead ahead of its due, and waits out what is left of its step just before it presents;
  /// the lead's margin takes in a sleep's late wake, so its cameras are read up to that much earlier than needed.
  #[default]
  Present,
  /// The frame's start is waited out exactly, before it reads its cameras and before a low-latency window's image is
  /// taken, a lead of its recent slowest work and a short margin ahead of its due, so it is ready just before it
  /// presents on the step (as NVIDIA Reflex's low latency mode sleeps ahead of the frame's simulation).
  LowLatency,
}

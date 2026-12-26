/// Point of a frame reported to the driver, numbered as NVIDIA's `NV_LATENCY_MARKER_TYPE`.
///
/// The driver times its sleep and its latency report from these markers.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum ReflexMarker {
  /// Start of the frame, right after its sleep; the first marker of a frame.
  SimulationStart = 0,
  /// End of the frame's simulation, when what it draws is decided.
  SimulationEnd = 1,
  /// Before the frame's first graphics call.
  RenderSubmitStart = 2,
  /// The frame's graphics work submitted, before it presents.
  RenderSubmitEnd = 3,
  /// Just before the present call.
  PresentStart = 4,
  /// Just after the present call.
  PresentEnd = 5,
  /// Moment the frame read the player's input, between the simulation's start and end.
  InputSample = 6,
}

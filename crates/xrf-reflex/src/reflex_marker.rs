/// A point of a frame told to the driver, as NVIDIA's `NV_LATENCY_MARKER_TYPE` names it; the driver times its sleep and
/// its latency report by them.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum ReflexMarker {
  /// The frame's start, right after its sleep: the first marker of a frame.
  SimulationStart = 0,
  /// The frame's simulation done: what it draws is decided.
  SimulationEnd = 1,
  /// Before the frame's first graphics call.
  RenderSubmitStart = 2,
  /// The frame's graphics work submitted, before it presents.
  RenderSubmitEnd = 3,
  /// Just before the present call.
  PresentStart = 4,
  /// Just after the present call.
  PresentEnd = 5,
  /// When the frame read the player's input; between the simulation's start and end.
  InputSample = 6,
}

use crate::event::platform_gamepad_axis::PlatformGamepadAxis;
use crate::event::platform_gamepad_button::PlatformGamepadButton;
use crate::event::platform_mouse_button::PlatformMouseButton;
use crate::event::platform_pointer::PlatformPointer;
use crate::event::platform_scancode::PlatformScancode;
use crate::window::platform_size::PlatformSize;

/// Kind of a window or device event.
///
/// Pointer positions are in window logical units from the top left. Motion is raw device motion, unaccelerated while
/// the cursor is grabbed.
#[derive(Clone, Debug, PartialEq)]
pub enum PlatformEventKind {
  /// Window close or system quit request.
  Quit,
  /// Drawable area resized to `size` device pixels.
  Resized {
    size: PlatformSize,
  },
  /// Window hidden or minimised, or shown again.
  Shown {
    is_shown: bool,
  },
  Focused {
    is_focused: bool,
  },
  /// Key by physical position, regardless of layout.
  Key {
    scancode: PlatformScancode,
    is_down: bool,
    is_repeat: bool,
  },
  /// Typed text while text input is on, after layout and input method.
  Text {
    text: String,
  },
  /// Mouse motion by `dx` and `dy`, with the pointer at `position`.
  ///
  /// The position is `None` for motion that leaves the pointer in place, such as a scripted camera turn.
  MouseMoved {
    position: Option<PlatformPointer>,
    dx: f32,
    dy: f32,
  },
  MouseButton {
    button: PlatformMouseButton,
    is_down: bool,
    x: f32,
    y: f32,
  },
  /// Wheel turn in notches; up and right are positive.
  MouseWheel {
    dx: f32,
    dy: f32,
  },
  /// Gamepad connected; `gamepad` identifies it until removal.
  GamepadAdded {
    gamepad: u32,
  },
  GamepadRemoved {
    gamepad: u32,
  },
  GamepadButton {
    gamepad: u32,
    button: PlatformGamepadButton,
    is_down: bool,
  },
  /// Axis moved: -1 to 1 for sticks, 0 to 1 for triggers.
  GamepadAxis {
    gamepad: u32,
    axis: PlatformGamepadAxis,
    value: f32,
  },
}

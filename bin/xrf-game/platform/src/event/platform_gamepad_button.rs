/// Gamepad button numbered by position as `SDL_GamepadButton`: `0` is the bottom face button, whatever its label.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct PlatformGamepadButton(pub u8);

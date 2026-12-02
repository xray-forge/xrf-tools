/// Gamepad axis numbered as `SDL_GamepadAxis`: left stick x and y, right stick, then left and right triggers.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct PlatformGamepadAxis(pub u8);

/// Converts X-Ray key names (`kW`, `kLSHIFT`, `kNUMPAD7`, from `xrGame/xr_level_controller.cpp`'s `keyboards`) to SDL
/// names (`W`, `Left Shift`, `Keypad 7`).
pub(crate) struct GameKeyNames;

impl GameKeyNames {
  /// Returns the SDL name of X-Ray key `name`, or `None` for other names such as mouse or pad buttons.
  pub(crate) fn find_sdl_name(name: &str) -> Option<String> {
    let key: &str = name.trim().strip_prefix('k')?;

    if let Some(renamed) = Self::rename(key) {
      return Some(String::from(renamed));
    }

    if let Some(digit) = key.strip_prefix("NUMPAD")
      && digit.len() == 1
      && digit.chars().all(|character| character.is_ascii_digit())
    {
      return Some(format!("Keypad {digit}"));
    }

    let is_letter_or_digit: bool = key.len() == 1 && key.chars().all(|character| character.is_ascii_alphanumeric());
    let is_function: bool = key
      .strip_prefix('F')
      .and_then(|number| number.parse::<u8>().ok())
      .is_some_and(|number| (1..=12).contains(&number));

    (is_letter_or_digit || is_function).then(|| String::from(key))
  }

  /// Returns the SDL name of a key whose X-Ray name differs by more than the leading `k`.
  fn rename(key: &str) -> Option<&'static str> {
    let sdl: &str = match key {
      "ESCAPE" => "Escape",
      "MINUS" => "-",
      "EQUALS" => "=",
      "BACK" => "Backspace",
      "TAB" => "Tab",
      "LBRACKET" => "[",
      "RBRACKET" => "]",
      "RETURN" => "Return",
      "LCONTROL" => "Left Ctrl",
      "SEMICOLON" => ";",
      "APOSTROPHE" => "'",
      "GRAVE" => "Grave",
      "LSHIFT" => "Left Shift",
      "BACKSLASH" => "\\",
      "COMMA" => ",",
      "PERIOD" => ".",
      "SLASH" => "/",
      "RSHIFT" => "Right Shift",
      "NUMPADSTAR" => "Keypad *",
      "LMENU" => "Left Alt",
      "SPACE" => "Space",
      "CAPITAL" => "CapsLock",
      "NUMLOCK" => "Numlock",
      "SCROLL" => "ScrollLock",
      "NUMPADMINUS" => "Keypad -",
      "NUMPADPLUS" => "Keypad +",
      "NUMPADPERIOD" => "Keypad .",
      "NUMPADENTER" => "Keypad Enter",
      "RCONTROL" => "Right Ctrl",
      "NUMPADSLASH" => "Keypad /",
      "RMENU" => "Right Alt",
      "PAUSE" => "Pause",
      "HOME" => "Home",
      "UP" => "Up",
      "PGUP" => "PageUp",
      "LEFT" => "Left",
      "RIGHT" => "Right",
      "END" => "End",
      "DOWN" => "Down",
      "PGDN" => "PageDown",
      "INSERT" => "Insert",
      "DELETE" => "Delete",
      "APPS" => "Application",
      _ => return None,
    };

    Some(sdl)
  }
}

/// Physical key, numbered as in SDL and the USB HID usage tables: `4` is the key a US layout labels A.
///
/// X-Ray 16's key codes use the same numbers. The keys the game reads directly are named here.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct PlatformScancode(pub u16);

impl PlatformScancode {
  /// Key left of 1, which opens the console.
  pub const GRAVE: Self = Self(53);

  /// Escape, which backs out of the console, tools mode, free camera, then pause.
  pub const ESCAPE: Self = Self(41);

  /// I, the inventory key, as in X-Ray's trees.
  pub const I: Self = Self(12);

  /// F1 to F4, the quick slots' keys, as in X-Ray's trees.
  pub const F1: Self = Self(58);
  pub const F2: Self = Self(59);
  pub const F3: Self = Self(60);
  pub const F4: Self = Self(61);

  /// F5 and F9, the quick save and quick load keys, as in X-Ray's trees.
  pub const F5: Self = Self(62);
  pub const F9: Self = Self(66);

  /// F10, which toggles tools mode, and with Control and Shift reclaims window input.
  pub const F10: Self = Self(67);

  /// F12, the default screenshot key, as in X-Ray's trees.
  pub const F12: Self = Self(69);

  /// Pause/Break, the default pause key, as in X-Ray's trees.
  pub const PAUSE: Self = Self(72);

  /// Left Control, crouch by default.
  pub const LEFT_CONTROL: Self = Self(224);

  /// Right Control.
  pub const RIGHT_CONTROL: Self = Self(228);

  /// Left Shift, slow walk by default.
  pub const LEFT_SHIFT: Self = Self(225);

  /// Right Shift.
  pub const RIGHT_SHIFT: Self = Self(229);

  /// Left Alt.
  pub const LEFT_ALT: Self = Self(226);

  /// Right Alt.
  pub const RIGHT_ALT: Self = Self(230);

  /// W, forward by default.
  pub const W: Self = Self(26);

  /// A, strafe left by default.
  pub const A: Self = Self(4);

  /// S, back by default.
  pub const S: Self = Self(22);

  /// D, strafe right by default.
  pub const D: Self = Self(7);

  /// X, sprint toggle by default.
  pub const X: Self = Self(27);

  /// Q, lean left by default.
  pub const Q: Self = Self(20);

  /// E, lean right by default.
  pub const E: Self = Self(8);

  /// F, use by default, which takes the item looked at.
  pub const F: Self = Self(9);

  /// G, drop by default, for the item in hand.
  pub const G: Self = Self(10);

  /// N, fly toggle by default.
  pub const N: Self = Self(17);

  /// Space bar, jump by default.
  pub const SPACE: Self = Self(44);

  /// R, reload by default.
  pub const R: Self = Self(21);

  /// Y, the next ammo type by default.
  pub const Y: Self = Self(28);

  /// Attack switch.
  pub const V: Self = Self(25);

  /// Digits of the main block: by default 1 to 6 take a slot in hand, 0 and 9 change the fire mode.
  pub const DIGIT_1: Self = Self(30);
  pub const DIGIT_2: Self = Self(31);
  pub const DIGIT_3: Self = Self(32);
  pub const DIGIT_4: Self = Self(33);
  pub const DIGIT_5: Self = Self(34);
  pub const DIGIT_6: Self = Self(35);
  pub const DIGIT_9: Self = Self(38);
  pub const DIGIT_0: Self = Self(39);

  /// Code of A, the first letter; `FIRST_DIGIT` is the code of 1.
  const LETTER_A: u16 = 4;
  const FIRST_DIGIT: u16 = 30;
  const FIRST_FUNCTION: u16 = 58;
  const KEYPAD_1: u16 = 89;

  /// Returns the key with SDL's `name`, ignoring case, such as `W`, `Return`, `Left Shift` or `` ` `` (also `Grave`).
  ///
  /// Returns `None` for an unknown name. It uses a separate table, so controls can be read before SDL starts.
  pub fn from_name(name: &str) -> Option<Self> {
    let name: String = name.trim().to_ascii_lowercase();

    Self::of_character(&name)
      .or_else(|| Self::of_numbered(&name))
      .or_else(|| Self::of_word(&name))
      .map(Self)
  }

  /// Returns the code of a main-block letter or digit.
  fn of_character(name: &str) -> Option<u16> {
    let [character] = name.as_bytes() else {
      return None;
    };

    match character {
      b'a'..=b'z' => Some(Self::LETTER_A + u16::from(character - b'a')),
      b'1'..=b'9' => Some(Self::FIRST_DIGIT + u16::from(character - b'1')),
      b'0' => Some(Self::FIRST_DIGIT + 9),
      _ => None,
    }
  }

  /// Returns the code of `F1` to `F12` or `Keypad 0` to `Keypad 9`.
  fn of_numbered(name: &str) -> Option<u16> {
    if let Some(number) = name.strip_prefix('f').and_then(|number| number.parse::<u16>().ok()) {
      return (1..=12).contains(&number).then(|| Self::FIRST_FUNCTION + number - 1);
    }

    match name.strip_prefix("keypad ")?.parse::<u16>().ok()? {
      0 => Some(Self::KEYPAD_1 + 9),
      digit @ 1..=9 => Some(Self::KEYPAD_1 + digit - 1),
      _ => None,
    }
  }

  /// Returns the code of a key that SDL names by a word or symbol.
  fn of_word(name: &str) -> Option<u16> {
    let code: u16 = match name {
      "return" => 40,
      "escape" => 41,
      "backspace" => 42,
      "tab" => 43,
      "space" => 44,
      "-" => 45,
      "=" => 46,
      "[" => 47,
      "]" => 48,
      "\\" => 49,
      ";" => 51,
      "'" => 52,
      "`" | "grave" => 53,
      "," => 54,
      "." => 55,
      "/" => 56,
      "capslock" => 57,
      "printscreen" => 70,
      "scrolllock" => 71,
      "pause" => 72,
      "insert" => 73,
      "home" => 74,
      "pageup" => 75,
      "delete" => 76,
      "end" => 77,
      "pagedown" => 78,
      "right" => 79,
      "left" => 80,
      "down" => 81,
      "up" => 82,
      "numlock" => 83,
      "keypad /" => 84,
      "keypad *" => 85,
      "keypad -" => 86,
      "keypad +" => 87,
      "keypad enter" => 88,
      "keypad ." => 99,
      "application" => 101,
      "left ctrl" => 224,
      "left shift" => 225,
      "left alt" => 226,
      "left gui" => 227,
      "right ctrl" => 228,
      "right shift" => 229,
      "right alt" => 230,
      "right gui" => 231,
      _ => return None,
    };

    Some(code)
  }
}

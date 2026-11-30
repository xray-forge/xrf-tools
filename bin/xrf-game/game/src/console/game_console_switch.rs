use xrf_game_console::ConsoleAnswer;

/// The `on|off` word a switch command takes, as `pause`, `free_camera`, `window_input`, `tools`, `panel` and `draw`
/// read it: one rule for every switch, its refusal said once.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum GameConsoleSwitch {
  /// `on`: the thing switched is on, held or shown.
  On,
  /// `off`: the thing switched is off, let go or hidden.
  Off,
}

impl GameConsoleSwitch {
  /// The switch for `is_on`.
  pub(crate) fn of(is_on: bool) -> Self {
    if is_on { Self::On } else { Self::Off }
  }

  /// The switch `word` names, any case, trimmed; none for an empty word, as a command given no switch.
  ///
  /// # Errors
  ///
  /// Returns the refusal of a word that is neither `on` nor `off`.
  pub(crate) fn read(word: &str) -> Result<Option<Self>, ConsoleAnswer> {
    match word.trim().to_ascii_lowercase().as_str() {
      "" => Ok(None),
      "on" => Ok(Some(Self::On)),
      "off" => Ok(Some(Self::Off)),
      other => Err(ConsoleAnswer::fail(format!("'{other}' is neither on nor off"))),
    }
  }

  /// Whether it switches on.
  pub(crate) fn is_on(self) -> bool {
    self == Self::On
  }

  /// The word a line writes for it.
  pub(crate) fn get_word(self) -> &'static str {
    match self {
      Self::On => "on",
      Self::Off => "off",
    }
  }
}

use xrf_game_console::{ConsoleAnswer, ConsoleArgument, ConsoleValue};

/// `on|off` word of switch commands (`pause`, `free_camera`, `window_input`, `tools`, `panel`, `draw`): one parse rule,
/// one refusal and one argument list (`create_argument`) for `help` and completion.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum GameConsoleSwitch {
  /// On, held or shown.
  On,
  /// Off, released or hidden.
  Off,
}

impl GameConsoleSwitch {
  /// Both switches in list order.
  pub(crate) const ALL: [Self; 2] = [Self::On, Self::Off];

  /// Creates the switch argument for `help` and completion.
  pub(crate) fn create_argument() -> ConsoleArgument {
    ConsoleArgument::new(
      "switch",
      Self::ALL.map(|switch| ConsoleValue::new(switch.get_word(), switch.describe())),
    )
  }

  /// Returns the completion hint.
  fn describe(self) -> &'static str {
    match self {
      Self::On => ConsoleArgument::SWITCH_ON_HINT,
      Self::Off => ConsoleArgument::SWITCH_OFF_HINT,
    }
  }

  /// Returns the switch for `is_on`.
  pub(crate) fn of(is_on: bool) -> Self {
    if is_on { Self::On } else { Self::Off }
  }

  /// Parses `word`, trimmed and ignoring case; `None` for an empty word.
  ///
  /// # Errors
  ///
  /// Returns a refusal when the word is neither `on` nor `off`.
  pub(crate) fn read(word: &str) -> Result<Option<Self>, ConsoleAnswer> {
    let word: String = word.trim().to_ascii_lowercase();

    if word.is_empty() {
      return Ok(None);
    }

    Self::ALL
      .into_iter()
      .find(|switch| switch.get_word() == word)
      .map(Some)
      .ok_or_else(|| ConsoleAnswer::fail(format!("'{word}' is neither on nor off")))
  }

  /// Whether it switches on.
  pub(crate) fn is_on(self) -> bool {
    self == Self::On
  }

  /// Returns the word a line writes.
  pub(crate) fn get_word(self) -> &'static str {
    match self {
      Self::On => "on",
      Self::Off => "off",
    }
  }
}

use xrf_game_console::{ConsoleAnswer, ConsoleArgument, ConsoleValue};

/// The `on|off` word a switch command takes, as `pause`, `free_camera`, `window_input`, `tools`, `panel` and `draw`
/// read it: one rule for every switch, its refusal said once, and one list (`create_argument`) that `help` and
/// completion offer.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum GameConsoleSwitch {
  /// `on`: the thing switched is on, held or shown.
  On,
  /// `off`: the thing switched is off, let go or hidden.
  Off,
}

impl GameConsoleSwitch {
  /// Both switches, in the order a list offers them.
  pub(crate) const ALL: [Self; 2] = [Self::On, Self::Off];

  /// The word a switch command takes, as its `help` lists it and completion offers it: every switch by its word.
  pub(crate) fn create_argument() -> ConsoleArgument {
    ConsoleArgument::new(
      "switch",
      Self::ALL.map(|switch| ConsoleValue::new(switch.get_word(), switch.describe())),
    )
  }

  /// What it does, as completion hints it.
  fn describe(self) -> &'static str {
    match self {
      Self::On => "switches it on",
      Self::Off => "switches it off",
    }
  }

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

  /// The word a line writes for it.
  pub(crate) fn get_word(self) -> &'static str {
    match self {
      Self::On => "on",
      Self::Off => "off",
    }
  }
}

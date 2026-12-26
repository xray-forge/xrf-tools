use crate::launch::windowed::game_window_options::GameWindowOptions;

/// Launch option that only a development run takes. `GameLaunchPlan::read` refuses it in any other run with the usage,
/// and the game's description marks it `development`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GameDevelopmentOption {
  /// `--mode`, which can start games in free flight instead of walking.
  Mode,
  /// `--paused`, which holds the game until stepped. A new game first ticks once, so that its objects come online.
  Paused,
}

impl GameDevelopmentOption {
  /// Every development option, by name.
  pub(crate) const ALL: [Self; 2] = [Self::Mode, Self::Paused];

  /// Returns the long name without dashes, which is also clap's id.
  pub(crate) fn get_name(self) -> &'static str {
    match self {
      Self::Mode => "mode",
      Self::Paused => "paused",
    }
  }

  /// Returns the development option with clap's id `name`; `None` for any other argument.
  pub(crate) fn of_name(name: &str) -> Option<Self> {
    Self::ALL.into_iter().find(|option| option.get_name() == name)
  }

  /// Accepts the option when it is not given, or when `window` is a development run's.
  ///
  /// # Errors
  ///
  /// Returns the reason when it is given in a run that is not a development one.
  pub(crate) fn check(self, is_given: bool, window: &GameWindowOptions) -> Result<(), String> {
    if is_given && !window.is_development {
      return Err(format!(
        "'--{}' is a development option; this run starts without --development",
        self.get_name()
      ));
    }

    Ok(())
  }
}

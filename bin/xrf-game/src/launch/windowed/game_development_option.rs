use crate::launch::windowed::game_window_options::GameWindowOptions;

/// A launch option only a development run takes, as a development command only a development run runs: refused in any
/// other with the usage (`GameLaunchPlan::read`), and described `development` in the game's description. Each holds
/// the game as a player cannot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GameDevelopmentOption {
  /// `--mode`, which a run names to fly through everything in place of the walk every game plays without it.
  Mode,
  /// `--paused`, holding the game still until stepped, after the first tick puts a new game's objects online.
  Paused,
}

impl GameDevelopmentOption {
  /// Every development option, by name.
  pub(crate) const ALL: [Self; 2] = [Self::Mode, Self::Paused];

  /// Its long name, written after two dashes, which is also clap's id of it.
  pub(crate) fn get_name(self) -> &'static str {
    match self {
      Self::Mode => "mode",
      Self::Paused => "paused",
    }
  }

  /// The development option clap's id `name` is; none for any other option or argument.
  pub(crate) fn of_name(name: &str) -> Option<Self> {
    Self::ALL.into_iter().find(|option| option.get_name() == name)
  }

  /// Takes it where it is not given or `window` is a development run's.
  ///
  /// # Errors
  ///
  /// Refuses it, given in a run that is not a development one, saying so.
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

use clap::Args;

/// Level of a run: `--development` or `--no-development`, the last named winning, else the build's.
#[derive(Clone, Debug, Default, PartialEq, Eq, Args)]
pub struct GameDevelopmentArguments {
  /// Makes this a development run, which takes the development commands and options (`--mode`, `--paused`).
  ///
  /// In other runs, `help` marks these commands. Without this flag or `--no-development`, a build with debug assertions
  /// (`dev`, `dev-optimized`) makes a development run and a release build does not. When both flags are given, the last
  /// one wins.
  #[arg(long, overrides_with = "no_development")]
  pub development: bool,
  /// Makes this a release run, which refuses the development commands and options.
  ///
  /// A release build does so by default. When `--development` is given too, the last one wins.
  #[arg(long, overrides_with = "development")]
  pub no_development: bool,
}

impl GameDevelopmentArguments {
  /// Whether a run is a development one when its command line names neither flag: true in a build with debug assertions
  /// (`dev`, `dev-optimized`), false in a release build.
  pub const IS_DEVELOPMENT_UNNAMED: bool = cfg!(debug_assertions);

  /// Returns whether the run is a development one, by the last of the two flags named, else by
  /// [`Self::IS_DEVELOPMENT_UNNAMED`].
  pub fn is_development(&self) -> bool {
    self.development || (!self.no_development && Self::IS_DEVELOPMENT_UNNAMED)
  }
}

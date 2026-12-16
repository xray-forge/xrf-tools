use clap::Args;

/// The run's level as every verb running a game takes it: the paired `--development` and `--no-development`, the last
/// named winning, else the build's.
#[derive(Clone, Debug, Default, PartialEq, Eq, Args)]
pub struct GameDevelopmentArguments {
  /// Runs as a development run: it runs the development commands, which `help` marks in any other run, and takes the
  /// development options (`--mode`, `--paused`). With neither this nor `--no-development` named, a build with debug
  /// assertions (`dev`, `dev-optimized`) runs as one and a release build does not; of the two, the last named wins.
  #[arg(long, overrides_with = "no_development")]
  pub development: bool,
  /// Runs as a release run, refusing the development commands and options, as a release build does unless
  /// `--development` is named; of the two, the last named wins.
  #[arg(long, overrides_with = "development")]
  pub no_development: bool,
}

impl GameDevelopmentArguments {
  /// Whether a run is a development one when its command line names neither `--development` nor `--no-development`:
  /// in a build with debug assertions (`dev`, `dev-optimized`), not in a release build.
  pub const IS_DEVELOPMENT_UNNAMED: bool = cfg!(debug_assertions);

  /// Returns whether the run is a development one: the one of the two flags clap kept, the last named, else
  /// [`Self::IS_DEVELOPMENT_UNNAMED`].
  pub fn is_development(&self) -> bool {
    self.development || (!self.no_development && Self::IS_DEVELOPMENT_UNNAMED)
  }
}

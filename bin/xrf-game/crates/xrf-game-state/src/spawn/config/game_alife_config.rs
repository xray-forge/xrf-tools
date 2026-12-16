use xrf_game_alife::AlifeSettings;
use xrf_game_config::{ConfigFile, ConfigIssues, ConfigSource};

use crate::time::game_clock::GameClock;

/// Tree's `[alife]` settings: A-Life's own and the game clock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GameAlifeConfig {
  pub(crate) settings: AlifeSettings,
  pub(crate) clock: GameClock,
}

impl GameAlifeConfig {
  /// Config holding `[alife]`.
  const FILE: &'static str = "alife.ltx";

  /// Reads `[alife]` with mod overrides applied: A-Life settings and game clock, using Call of Pripyat values for
  /// failures, each an issue in `issues`.
  pub(crate) fn read(configs: &dyn ConfigSource, issues: &mut ConfigIssues) -> Self {
    let defaults: Self = Self {
      settings: AlifeSettings::default(),
      clock: GameClock::default(),
    };
    let file: ConfigFile = match configs.read_file(Self::FILE) {
      Ok(file) => file,
      Err(error) => {
        issues.push_file(
          Self::FILE,
          format!("does not read, A-Life runs on Call of Pripyat's: {error}"),
        );

        return defaults;
      }
    };

    file
      .require_section(AlifeSettings::SECTION, issues)
      .map_or(defaults, |mut section| Self {
        settings: AlifeSettings::read(&mut section),
        clock: GameClock::read(&mut section),
      })
  }
}

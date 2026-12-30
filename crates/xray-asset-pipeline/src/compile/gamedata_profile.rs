use serde::{Deserialize, Serialize};
use xray_level_compiler::LightQuality;

/// Quality of a compile. Only levels differ between the two.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GamedataProfile {
  /// Levels are lit as their scenes ask, for the game people play.
  #[default]
  Release,
  /// Levels are lit by a quick estimate, for checking a change.
  Dev,
}

impl GamedataProfile {
  /// Every profile, in the order a command line lists them.
  pub const ALL: [Self; 2] = [Self::Release, Self::Dev];

  /// Returns the profile's command-line name, `release` or `dev`.
  pub const fn as_str(self) -> &'static str {
    match self {
      Self::Release => "release",
      Self::Dev => "dev",
    }
  }

  /// Finds the profile with this command-line name.
  pub fn from_name(name: &str) -> Option<Self> {
    Self::ALL.into_iter().find(|profile| profile.as_str() == name)
  }

  pub(crate) fn get_light_quality(self) -> LightQuality {
    match self {
      Self::Release => LightQuality::Scene,
      Self::Dev => LightQuality::Draft,
    }
  }
}

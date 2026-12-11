use serde::{Deserialize, Serialize};
use xrf_level_compiler::LightQuality;

/// How finely a gamedata is compiled. Only levels tell the two apart.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GamedataProfile {
  /// A level lit as its scene asks, for the game people play.
  #[default]
  Release,
  /// A level lit by a quick estimate, for looking at a change.
  Dev,
}

impl GamedataProfile {
  /// Every profile, in the order a command line lists them.
  pub const ALL: [Self; 2] = [Self::Release, Self::Dev];

  /// The profile's name on a command line, `release` or `dev`.
  pub const fn as_str(self) -> &'static str {
    match self {
      Self::Release => "release",
      Self::Dev => "dev",
    }
  }

  /// The profile a command line names, by [`Self::as_str`]; none for another name.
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

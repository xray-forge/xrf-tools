use serde::{Deserialize, Serialize};

/// Covers the AI map compiler computes.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AiMapCovers {
  /// Every cover 0, as xrAI's `-draft` leaves them; needs no `build.cform`.
  None,
  /// Corner nodes traced against `build.cform` and the other nodes mixed from them, as xrAI's full run does.
  #[default]
  Full,
}

impl AiMapCovers {
  /// Every choice, in command line order.
  pub const ALL: [Self; 2] = [Self::None, Self::Full];

  /// Returns the command line name, `none` or `full`.
  pub fn get_name(self) -> &'static str {
    match self {
      Self::None => "none",
      Self::Full => "full",
    }
  }

  /// Returns the choice with the given [`Self::get_name`], or `None` for an unknown name.
  pub fn from_name(name: &str) -> Option<Self> {
    Self::ALL.into_iter().find(|covers| covers.get_name() == name)
  }
}

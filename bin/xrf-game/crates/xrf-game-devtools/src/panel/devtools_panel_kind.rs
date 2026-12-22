use serde::{Deserialize, Serialize};

/// Developer panel, opened with the console's `panel` command, which takes it by the name serde reads it by, its
/// console name ([`Self::get_name`]).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DevtoolsPanelKind {
  /// Frame costs and rendering: recent frame times, phases, pass GPU times, sizes, counts, memory, render graph and
  /// editable render settings.
  Graphics,
  /// A-Life status: counts, distances, last update, and the nearest online objects and squads.
  Alife,
  /// Day and weather state, with controls for cycle, effect, time of day and time factor.
  Weather,
  /// One registry object, picked on the view or chosen from an A-Life row or `inspect`.
  Inspector,
  /// Level sound: listener, voices, music and ambient, mixer and acoustics.
  Audio,
  /// Every item section by category, with pictures, given to the player from a row.
  Items,
  /// Creatures sent somewhere: how each gets on, who moves it and who is in its way.
  Paths,
  /// Creatures knocked down, dead or staggering: what each does, how fast and what it waits for.
  Falls,
}

impl DevtoolsPanelKind {
  /// Every panel, in listing and initial placement order.
  pub const ALL: [Self; 8] = [
    Self::Graphics,
    Self::Alife,
    Self::Weather,
    Self::Inspector,
    Self::Audio,
    Self::Items,
    Self::Paths,
    Self::Falls,
  ];

  /// Returns the console name.
  pub fn get_name(self) -> &'static str {
    match self {
      Self::Graphics => "graphics",
      Self::Alife => "alife",
      Self::Weather => "weather",
      Self::Inspector => "inspector",
      Self::Audio => "audio",
      Self::Items => "items",
      Self::Paths => "paths",
      Self::Falls => "falls",
    }
  }

  /// Returns the window title.
  pub fn get_title(self) -> &'static str {
    match self {
      Self::Graphics => "Graphics",
      Self::Alife => "A-Life",
      Self::Weather => "Weather and time",
      Self::Inspector => "Inspector",
      Self::Audio => "Audio",
      Self::Items => "Items",
      Self::Paths => "Creature paths",
      Self::Falls => "Creature falls",
    }
  }
}

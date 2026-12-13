/// Developer panel, opened with the console's `panel` command.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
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
}

impl DevtoolsPanelKind {
  /// Every panel, in listing and initial placement order.
  pub const ALL: [Self; 6] = [
    Self::Graphics,
    Self::Alife,
    Self::Weather,
    Self::Inspector,
    Self::Audio,
    Self::Items,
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
    }
  }

  /// Parses a console panel name, ignoring case.
  pub fn of_name(name: &str) -> Option<Self> {
    Self::ALL
      .into_iter()
      .find(|kind| kind.get_name().eq_ignore_ascii_case(name))
  }
}

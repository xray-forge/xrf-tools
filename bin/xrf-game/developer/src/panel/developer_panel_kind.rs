/// The developer layer's panels, each a window over the game opened by the console's `panel` command.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum DeveloperPanelKind {
  /// What the frames cost and what draws them: the recent frame times, the phases, the passes' GPU time, sizes,
  /// counts, memory, the render graph, and the render settings to edit.
  Graphics,
  /// Where A-Life stands: its counts and distances, its last update, and the online objects and squads nearest the
  /// player.
  Alife,
  /// Where the day and the weather stand, and the controls that set the cycle, the effect, the time of day and the time
  /// factor.
  Weather,
}

impl DeveloperPanelKind {
  /// Every panel, in the order they are listed and first placed.
  pub const ALL: [Self; 3] = [Self::Graphics, Self::Alife, Self::Weather];

  /// The name the console opens it by.
  pub fn get_name(self) -> &'static str {
    match self {
      Self::Graphics => "graphics",
      Self::Alife => "alife",
      Self::Weather => "weather",
    }
  }

  /// The title its window shows.
  pub fn get_title(self) -> &'static str {
    match self {
      Self::Graphics => "Graphics",
      Self::Alife => "A-Life",
      Self::Weather => "Weather and time",
    }
  }

  /// The panel `name` names, as the console's `panel` takes it, case aside.
  pub fn of_name(name: &str) -> Option<Self> {
    Self::ALL
      .into_iter()
      .find(|kind| kind.get_name().eq_ignore_ascii_case(name))
  }
}

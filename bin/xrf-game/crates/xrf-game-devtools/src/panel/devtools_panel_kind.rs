use serde::{Deserialize, Serialize};

/// Developer panel, opened by the console's `panel` command. Serde reads it by its console name ([`Self::get_name`]),
/// and the panels are declared and ordered by it.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DevtoolsPanelKind {
  /// The running instance: its build, machine, launch, game, settings, files and environment variables.
  About,
  /// A-Life status: counts, distances, last update, and the nearest online objects and squads.
  Alife,
  /// Level sound: listener, voices, music and ambient, mixer and acoustics.
  Audio,
  /// The game's caches: what each store gave this run and what it holds on disk.
  Cache,
  /// Creatures knocked down, dead or staggering: the state and speed of each, and the event it waits for.
  Falls,
  /// Frame costs and rendering: recent frame times, phases, pass GPU times, sizes, counts, memory, render graph and
  /// editable render settings.
  Graphics,
  /// One object of the registry, picked in the view, from an A-Life row or by `inspect`.
  Inspector,
  /// Every item section by category, with pictures and a button that gives it to the player.
  Items,
  /// Creatures sent somewhere: their progress, who moves each and who is in its way.
  Paths,
  /// State machines of the world, such as quests: the state of each, and one drawn as a graph.
  #[serde(rename = "state_machines")]
  StateMachines,
  /// Day and weather state, with controls for cycle, effect, time of day and time factor.
  Weather,
}

impl DevtoolsPanelKind {
  /// Every panel, in listing and initial placement order.
  pub const ALL: [Self; 11] = [
    Self::About,
    Self::Alife,
    Self::Audio,
    Self::Cache,
    Self::Falls,
    Self::Graphics,
    Self::Inspector,
    Self::Items,
    Self::Paths,
    Self::StateMachines,
    Self::Weather,
  ];

  /// Returns the console name.
  pub fn get_name(self) -> &'static str {
    match self {
      Self::About => "about",
      Self::Alife => "alife",
      Self::Audio => "audio",
      Self::Cache => "cache",
      Self::Falls => "falls",
      Self::Graphics => "graphics",
      Self::Inspector => "inspector",
      Self::Items => "items",
      Self::Paths => "paths",
      Self::StateMachines => "state_machines",
      Self::Weather => "weather",
    }
  }

  /// Returns the window title.
  pub fn get_title(self) -> &'static str {
    match self {
      Self::About => "About",
      Self::Alife => "A-Life",
      Self::Audio => "Audio",
      Self::Cache => "Cache",
      Self::Falls => "Creature falls",
      Self::Graphics => "Graphics",
      Self::Inspector => "Inspector",
      Self::Items => "Items",
      Self::Paths => "Creature paths",
      Self::StateMachines => "State machines",
      Self::Weather => "Weather and time",
    }
  }
}

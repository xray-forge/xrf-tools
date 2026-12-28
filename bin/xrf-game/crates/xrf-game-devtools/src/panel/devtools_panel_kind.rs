use serde::{Deserialize, Serialize};

/// Developer panel, opened by the console's `panel` command. Serde reads it by its console name ([`Self::get_name`]).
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
  /// One object of the registry, picked in the view, from an A-Life row or by `inspect`.
  Inspector,
  /// Level sound: listener, voices, music and ambient, mixer and acoustics.
  Audio,
  /// Every item section by category, with pictures and a button that gives it to the player.
  Items,
  /// Creatures sent somewhere: their progress, who moves each and who is in its way.
  Paths,
  /// Creatures knocked down, dead or staggering: the state and speed of each, and the event it waits for.
  Falls,
  /// State machines of the world, such as quests: the state of each, and one drawn as a graph.
  #[serde(rename = "state_machines")]
  StateMachines,
  /// The game's caches: what each store gave this run and what it holds on disk.
  Cache,
  /// The running instance: its build, machine, launch, game, settings, files and environment variables.
  About,
}

impl DevtoolsPanelKind {
  /// Every panel, in listing and initial placement order.
  pub const ALL: [Self; 11] = [
    Self::Graphics,
    Self::Alife,
    Self::Weather,
    Self::Inspector,
    Self::Audio,
    Self::Items,
    Self::Paths,
    Self::Falls,
    Self::StateMachines,
    Self::Cache,
    Self::About,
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
      Self::StateMachines => "state_machines",
      Self::Cache => "cache",
      Self::About => "about",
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
      Self::StateMachines => "State machines",
      Self::Cache => "Cache",
      Self::About => "About",
    }
  }
}

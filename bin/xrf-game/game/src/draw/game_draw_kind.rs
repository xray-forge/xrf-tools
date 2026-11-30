/// What the developer's tools can draw into the game's view of what A-Life and the level know, each switched on and
/// off by the console's `draw` and the tools bar's View menu, all off at start, held by presentation and never saved.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum GameDrawKind {
  /// A point at each squad on the shown level and a line to the smart terrain it is assigned to.
  Squads,
  /// A post at each smart terrain on the shown level.
  Smarts,
  /// The online and offline distances round the actor's record, and the level's objects that switch by them.
  Switch,
  /// The game graph's vertices and edges on the shown level.
  Graph,
  /// The level's smart terrain, restrictor, anomaly and level changer volumes.
  Volumes,
}

impl GameDrawKind {
  /// Every kind, in the order the console lists them and the View menu shows them after the free camera: the one list
  /// both are built from, so a kind added here is listed and offered with no other change.
  pub(crate) const ALL: [Self; 5] = [Self::Squads, Self::Smarts, Self::Switch, Self::Graph, Self::Volumes];

  /// Its name, as `draw` takes it and the status read writes it.
  pub(crate) fn get_name(self) -> &'static str {
    match self {
      Self::Squads => "squads",
      Self::Smarts => "smarts",
      Self::Switch => "switch",
      Self::Graph => "graph",
      Self::Volumes => "volumes",
    }
  }

  /// Its title in the View menu.
  pub(crate) fn get_title(self) -> &'static str {
    match self {
      Self::Squads => "Squads",
      Self::Smarts => "Smart terrains",
      Self::Switch => "Switch distances",
      Self::Graph => "Game graph",
      Self::Volumes => "Volumes",
    }
  }

  /// What it draws, its colours in words, as `draw` lists it.
  pub(crate) fn describe(self) -> &'static str {
    match self {
      Self::Squads => {
        "a magenta point at each squad, dim purple while none of its members is online, and a line from it to its \
         smart terrain, magenta fading to blue"
      }
      Self::Smarts => "a blue post 15 m tall at each smart terrain",
      Self::Switch => {
        "a green ring at the online distance and a red ring at the offline distance round the actor's record, and a \
         point at each object of the level switching by them: green online, grey offline"
      }
      Self::Graph => "the game graph's vertices on the level as pale grey points and its edges as pale grey lines",
      Self::Volumes => {
        "the level's smart terrain, restrictor, anomaly and level changer volumes, in the level viewer's colours"
      }
    }
  }

  /// The kind `name` names, case aside; none for a name no kind has.
  pub(crate) fn of_name(name: &str) -> Option<Self> {
    Self::ALL
      .into_iter()
      .find(|kind| kind.get_name().eq_ignore_ascii_case(name))
  }
}

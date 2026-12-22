use serde::{Deserialize, Serialize};

/// A-Life and level data tools can draw into the view, switched by `draw` and the View menu, off at start and never
/// saved. `draw` takes it by the name serde reads it by, `get_name`'s.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum GameDrawKind {
  /// Squad points on the shown level, with lines to their assigned smart terrains.
  Squads,
  /// Smart terrain posts on the shown level.
  Smarts,
  /// Online and offline distances around the actor's record and the objects switching by them.
  Switch,
  /// Game graph vertices and edges on the shown level.
  Graph,
  /// Smart terrain, restrictor, anomaly and level changer volumes.
  Volumes,
  /// Ladders of the shown level: their boxes and the side each is climbed from.
  Ladders,
  /// Ways of the creatures sent somewhere, coloured by how they get on.
  Paths,
  /// Bodies of creatures off their feet, coloured by what they do.
  Falls,
}

impl GameDrawKind {
  /// Every kind in console and View menu order; adding one here lists it everywhere.
  pub(crate) const ALL: [Self; 8] = [
    Self::Squads,
    Self::Smarts,
    Self::Switch,
    Self::Graph,
    Self::Volumes,
    Self::Ladders,
    Self::Paths,
    Self::Falls,
  ];

  /// Returns the name `draw` takes and the status read writes.
  pub(crate) fn get_name(self) -> &'static str {
    match self {
      Self::Squads => "squads",
      Self::Smarts => "smarts",
      Self::Switch => "switch",
      Self::Graph => "graph",
      Self::Volumes => "volumes",
      Self::Ladders => "ladders",
      Self::Paths => "paths",
      Self::Falls => "falls",
    }
  }

  /// Returns the View menu title.
  pub(crate) fn get_title(self) -> &'static str {
    match self {
      Self::Squads => "Squads",
      Self::Smarts => "Smart terrains",
      Self::Switch => "Switch distances",
      Self::Graph => "Game graph",
      Self::Volumes => "Volumes",
      Self::Ladders => "Ladders",
      Self::Paths => "Creature paths",
      Self::Falls => "Creature falls",
    }
  }

  /// Describes what it draws and its colours, as `draw` lists it.
  pub(crate) fn describe(self) -> &'static str {
    match self {
      Self::Squads => {
        "a magenta point at each squad, dim purple while none of its members is online, and a line from it to its \
         smart terrain, magenta fading to blue"
      }
      Self::Smarts => "a tall blue post at each smart terrain",
      Self::Switch => {
        "a green ring at the online distance and a red ring at the offline distance round the actor's record, and a \
         point at each object of the level switching by them: green online, grey offline"
      }
      Self::Graph => "the game graph's vertices on the level as pale grey points and its edges as pale grey lines",
      Self::Volumes => {
        "the level's smart terrain, restrictor, anomaly and level changer volumes, in the level viewer's colours"
      }
      Self::Ladders => {
        "each ladder's box in yellow, through walls, with a white line out of the side it is climbed from and white \
         points at its lower and upper climbing points"
      }
      Self::Paths => {
        "the way of each creature sent somewhere, turn by turn to a point at its goal, with a ring as wide as its body: \
         teal walking, orange making way for another with a line to that one, red blocked or with no way; its ring \
         alone where it arrived"
      }
      Self::Falls => {
        "the joints of each body off its feet, through walls: red falling, orange lying alive, white getting up, grey \
         dead; a point at the feet of each creature staggering, violet, or worn down by hits, dim violet"
      }
    }
  }
}

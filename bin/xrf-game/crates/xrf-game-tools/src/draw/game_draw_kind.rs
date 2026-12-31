use serde::{Deserialize, Serialize};

/// A-Life and level data the tools can draw into the view, off at start and never saved.
///
/// `draw` and the View menu switch each kind; `draw` names it by the serde name that [`Self::get_name`] returns.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum GameDrawKind {
  /// Squads on the shown level, with lines to their assigned smart terrains.
  Squads,
  /// Smart terrains on the shown level, as posts.
  Smarts,
  /// Online and offline distances around the actor's record, and the objects that switch by them.
  Switch,
  /// Vertices and edges of the game graph on the shown level.
  Graph,
  /// Volumes near the view: smart terrains, quest zones, anomalies and the like.
  Volumes,
  /// Ladders of the shown level: their boxes and climbing sides.
  Ladders,
  /// Paths of creatures sent somewhere, coloured by progress.
  Paths,
  /// Bodies of creatures off their feet, coloured by state, and loose items that fall.
  Falls,
  /// Projectiles in flight, coloured by stage.
  Projectiles,
  /// Navigation mesh near the player: walkable ground by floor, what is out of reach, walls and links.
  Navigation,
}

impl GameDrawKind {
  /// Every kind in console and View menu order.
  pub(crate) const ALL: [Self; 10] = [
    Self::Squads,
    Self::Smarts,
    Self::Switch,
    Self::Graph,
    Self::Volumes,
    Self::Ladders,
    Self::Paths,
    Self::Falls,
    Self::Projectiles,
    Self::Navigation,
  ];

  /// Returns the name in `draw` and the status read.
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
      Self::Projectiles => "projectiles",
      Self::Navigation => "navigation",
    }
  }

  /// Returns the title for the View menu.
  pub(crate) fn get_title(self) -> &'static str {
    match self {
      Self::Squads => "Squads",
      Self::Smarts => "Smart terrains",
      Self::Switch => "Switch distances",
      Self::Graph => "Game graph",
      Self::Volumes => "Volumes",
      Self::Ladders => "Ladders",
      Self::Paths => "Creature paths",
      Self::Falls => "Falls",
      Self::Projectiles => "Projectiles",
      Self::Navigation => "Navigation mesh",
    }
  }

  /// Describes the drawing and its colours for `draw`.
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
        "the balls and boxes of the level's volumes within 150 m of the view, such as smart terrains, quest zones and \
         anomalies: light blue, or lime while a creature is inside"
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
      Self::Projectiles => {
        "a point at each projectile, through walls, with a line as far as it flies in a quarter of a second: red while \
         its engine burns, yellow flying, grey lying still"
      }
      Self::Navigation => {
        "the navigation mesh within 50 m of the player: walkable ground filled green on the lowest floor, then blue, \
         yellow and violet, or red where nobody gets on foot from the level's main ground; lines thin where a step \
         leads on and thick at a wall; links end in a point, orange where a creature may drop, red where nobody walks \
         across"
      }
    }
  }
}

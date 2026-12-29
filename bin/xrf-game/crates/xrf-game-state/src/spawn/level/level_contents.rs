use std::sync::Arc;

use xrf_game_definition::{DefinitionKind, DefinitionLoader};
use xrf_game_graph::{GamePatrols, WorldGraph};
use xrf_game_movement::MovementLadder;

use crate::spawn::game_definitions::GameDefinitions;
use crate::spawn::game_placements::GamePlacements;
use crate::spawn::patrol::patrol_definitions::PatrolDefinitions;
use crate::spawn::patrol::patrol_kind::PatrolKind;
use crate::spawn::placement::placement_definitions::PlacementDefinitions;
use crate::spawn::placement::placement_kind::PlacementKind;
use crate::spawn::placement::placement_lights::PlacementLights;

/// Contents of one level, from definition files of its own that are read with it. A game keeps those of the level it
/// plays.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LevelContents {
  pub patrols: Arc<GamePatrols>,
  /// Objects that exist only while the level is played.
  pub placements: Arc<PlacementDefinitions>,
  /// Ladders of those objects, which never move.
  pub ladders: Arc<[MovementLadder]>,
  /// Lights that those objects give.
  pub(crate) lights: Arc<PlacementLights>,
}

impl LevelContents {
  /// Kinds of definition that stand in the files of a level.
  const KINDS: [&'static str; 2] = [PatrolKind::NAME, PlacementKind::NAME];

  /// Reads the contents of `level` from `loader`, made for [`GameDefinitions::list_kinds`] and the files of that level
  /// alone, for the game of `definitions`. It keeps the issues, among them a definition of another level or of a kind
  /// that no level's files hold. Finish it among [`GameDefinitions::get_names`], which the level's definitions name.
  pub fn read(loader: &mut DefinitionLoader, level: &str, definitions: &GameDefinitions) -> Self {
    loader.refuse_other_kinds(
      |kind| Self::KINDS.contains(&kind),
      &format!(
        "is not read here: the files of the level '{level}' hold only definitions of the kinds '{}'",
        Self::KINDS.join("' and '")
      ),
    );

    let placements: PlacementDefinitions = PlacementDefinitions::read_level(loader, level, definitions);

    Self {
      patrols: Arc::new(PatrolDefinitions::read_level(loader, level)),
      ladders: Arc::from(placements.create_ladders(level)),
      lights: Arc::new(placements.create_lights()),
      placements: Arc::new(placements),
    }
  }

  /// Returns whether definitions of `kind` stand in the files of their level alone. A placement may be of the whole
  /// world too.
  pub(crate) fn owns_kind(kind: &str) -> bool {
    kind == PatrolKind::NAME
  }

  /// Places its objects on the vertices of `graph`, logging those left out.
  pub(crate) fn place(&self, graph: &WorldGraph) -> GamePlacements {
    let mut placed: GamePlacements = GamePlacements::default();

    self.placements.place(graph, &mut placed);

    for line in &placed.left_out {
      log::warn!("Level: {line}");
    }

    placed
  }
}

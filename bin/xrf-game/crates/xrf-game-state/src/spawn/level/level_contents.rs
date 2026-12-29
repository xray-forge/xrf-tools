use std::sync::Arc;

use xrf_game_definition::{DefinitionKind, DefinitionLoader};
use xrf_game_graph::GamePatrols;

use crate::spawn::patrol::patrol_definitions::PatrolDefinitions;
use crate::spawn::patrol::patrol_kind::PatrolKind;

/// Contents of one level, from definition files of its own that are read with it. A game keeps those of the level it
/// plays.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LevelContents {
  pub patrols: Arc<GamePatrols>,
}

impl LevelContents {
  /// Kinds of definition that stand in the files of their level.
  const KINDS: [&'static str; 1] = [PatrolKind::NAME];

  /// Reads the contents of `level` from `loader`, made for [`GameDefinitions::list_kinds`] and the files of that level
  /// alone. It keeps the issues, among them a definition of another level or of a kind that no level's files hold.
  ///
  /// [`GameDefinitions::list_kinds`]: crate::GameDefinitions::list_kinds
  pub fn read(loader: &mut DefinitionLoader, level: &str) -> Self {
    loader.refuse_other_kinds(
      Self::has_kind,
      &format!(
        "is not read here: the files of the level '{level}' hold only definitions of the kind '{}'",
        Self::KINDS.join("', '")
      ),
    );

    Self {
      patrols: Arc::new(PatrolDefinitions::read_level(loader, level)),
    }
  }

  /// Returns whether definitions of `kind` are read with their level, and not with the game's own.
  pub(crate) fn has_kind(kind: &str) -> bool {
    Self::KINDS.contains(&kind)
  }
}

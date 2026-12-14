use std::sync::Arc;

use xrf_game_archive::Archived;

/// Visual row (`CSE_Visual::visual_name`): the model an object stands in, a creature's the one its body and look are read
/// from. The spawn names it, a created creature's or item's section does (`visual`), and a picked specific character
/// replaces a stalker's with its own (`CSE_ALifeTraderAbstract::set_specific_character`).
#[derive(Clone, Debug, Eq, PartialEq, Archived)]
pub struct ObjectVisual {
  /// Model name in the meshes directory, without its extension, as `CSE_Visual::set_visual` keeps it; shared, so the
  /// frames presentation draws from name it without copying.
  pub name: Arc<str>,
}

impl ObjectVisual {
  /// Extension a model name may carry, which `set_visual` drops.
  const EXTENSION: &'static str = ".ogf";

  /// The visual of model `name` trimmed and without its extension; `None` for a name left empty.
  pub fn of_name(name: &str) -> Option<Self> {
    let name: &str = name.trim();
    let stem: usize = name.len().saturating_sub(Self::EXTENSION.len());
    let name: &str = match (name.get(..stem), name.get(stem..)) {
      (Some(stem), Some(extension)) if extension.eq_ignore_ascii_case(Self::EXTENSION) => stem,
      _ => name,
    };

    (!name.is_empty()).then(|| Self { name: Arc::from(name) })
  }
}

use std::sync::Arc;

use xrf_game_serialization::StateSerialize;

/// Visual row (`CSE_Visual::visual_name`): the model an object is drawn with, and a creature's body is read from.
///
/// The placement or the entity names it. A specific character picked for a stalker replaces it
/// (`CSE_ALifeTraderAbstract::set_specific_character`).
#[derive(Clone, Debug, Eq, PartialEq, StateSerialize)]
pub struct ObjectVisual {
  /// Model name below the directory of models, without its extension (`CSE_Visual::set_visual`); shared, so frames use
  /// it without copying.
  pub name: Arc<str>,
}

impl ObjectVisual {
  /// Extension dropped from a model name.
  const EXTENSION: &'static str = ".ogf";

  /// Creates the visual of model `name`, trimmed and without its extension; `None` when nothing is left.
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

use serde::Serialize;
use xrf_collections::BTreeMap;

use crate::definition::creature_visual_definition::CreatureVisualDefinition;
use crate::definition::defined_visual::DefinedVisual;

/// Visuals of a game that protect the stalkers that wear them, by the name of their definition.
#[derive(Clone, Debug, Default, Serialize)]
#[serde(transparent)]
pub struct DefinedVisuals {
  visuals: BTreeMap<String, DefinedVisual>,
}

impl DefinedVisuals {
  /// Creates a table of `visuals` by the name of their definition.
  pub fn new(visuals: impl IntoIterator<Item = (String, DefinedVisual)>) -> Self {
    Self {
      visuals: visuals.into_iter().collect(),
    }
  }

  /// Returns what `visual`, a model's name below the directory of models, gives; `None` for one that no definition
  /// names.
  pub fn get(&self, visual: &str) -> Option<&DefinedVisual> {
    self.visuals.get(&CreatureVisualDefinition::get_name_of(visual))
  }

  pub fn len(&self) -> usize {
    self.visuals.len()
  }

  pub fn is_empty(&self) -> bool {
    self.visuals.is_empty()
  }
}

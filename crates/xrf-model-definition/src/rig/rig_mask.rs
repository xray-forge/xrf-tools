use xrf_definition::DefinitionEntry;

use crate::rig::rig_definition::RigDefinition;

/// Part of the body that a clip can move alone.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct RigMask {
  pub name: String,
  pub bones: Vec<String>,
}

impl RigMask {
  /// Reads the masks of a rig, in the order of their names.
  pub(crate) fn read_list(rig: &DefinitionEntry) -> Vec<Self> {
    rig
      .list_names(RigDefinition::MASKS)
      .into_iter()
      .map(|name| Self {
        name: String::from(name),
        bones: rig.list_texts(&format!("{}.{name}", RigDefinition::MASKS)),
      })
      .collect()
  }
}

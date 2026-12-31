use xrf_definition::DefinitionEntry;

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
      .list_names("masks")
      .into_iter()
      .map(|name| Self {
        name: String::from(name),
        bones: rig.list_texts(&format!("masks.{name}")),
      })
      .collect()
  }
}

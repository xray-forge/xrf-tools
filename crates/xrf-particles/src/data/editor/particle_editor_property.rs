use serde::{Deserialize, Serialize};

use crate::data::editor::particle_editor_value::ParticleEditorValue;

/// One named property of an editor action, such as a source's `Rate` or a bounce's `Friction`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParticleEditorProperty {
  /// Name shown by the SDK, which also decides its stored order.
  pub name: String,
  pub value: ParticleEditorValue,
}

impl ParticleEditorProperty {
  pub fn new(name: &str, value: ParticleEditorValue) -> Self {
    Self {
      name: String::from(name),
      value,
    }
  }
}

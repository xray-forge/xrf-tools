use xrf_ltx::LtxValue;

use crate::clip_set::clip_definition::ClipDefinition;

/// Field that a clip and its set both have.
#[derive(Clone, Debug)]
pub(crate) struct ClipProperty {
  pub(crate) name: &'static str,
  pub(crate) value: LtxValue,
}

impl ClipProperty {
  /// Returns whether the schema's own default says the same.
  pub(crate) fn is_default(&self) -> bool {
    matches!(&self.value, LtxValue::Text(text) if Some(text.as_str()) == ClipDefinition::get_default(self.name))
  }
}

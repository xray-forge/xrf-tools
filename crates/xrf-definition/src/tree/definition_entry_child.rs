use crate::tree::definition_entry_field::DefinitionEntryField;

/// What stands under one name directly in a part of a definition.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct DefinitionEntryChild<'a> {
  /// Value written at the name itself.
  pub(crate) field: Option<&'a DefinitionEntryField>,
  /// Whether fields are written under the name.
  pub(crate) is_part: bool,
}

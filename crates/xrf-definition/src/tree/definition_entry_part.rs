use crate::issue::definition_location::DefinitionLocation;

/// Part of a merged definition, a record of a list among them, as it was first written.
#[derive(Clone, Debug)]
pub(crate) struct DefinitionEntryPart {
  /// Index in the load order of the layer that wrote it.
  pub(crate) layer: usize,
  /// Its place among the parts of the definition, in the order written.
  pub(crate) place: usize,
  pub(crate) location: DefinitionLocation,
}

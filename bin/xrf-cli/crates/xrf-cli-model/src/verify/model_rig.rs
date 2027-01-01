use xrf_definition::DefinitionEntry;

/// Rig that a model names.
#[derive(Clone, Copy)]
pub(crate) struct ModelRig<'a> {
  pub(crate) name: &'a str,
  pub(crate) entry: &'a DefinitionEntry,
}

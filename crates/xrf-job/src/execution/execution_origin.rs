use serde::Serialize;

/// Source of a plan's worker count.
///
/// Under [`Self::Auto`] an operation may use fewer workers when a measurement justifies it, such as overlapping phases
/// whose peak memory adds up. A [`Self::Requested`] count was chosen by a person and is used as given.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ExecutionOrigin {
  /// Resolved from the machine, as the caller had no preference.
  #[default]
  Auto,
  /// Named by the caller, as a worker count or a share of the machine.
  Requested,
}

impl ExecutionOrigin {
  /// Returns the word console lines print, equal to the serialized form.
  pub const fn as_str(&self) -> &'static str {
    match self {
      Self::Auto => "auto",
      Self::Requested => "requested",
    }
  }
}

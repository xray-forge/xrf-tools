use serde::Serialize;
use xrf_collections::HashSet;

/// Effect that a group names, and whether this library defines it.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveParticlesEffectName {
  pub name: String,
  pub is_defined: bool,
}

impl ArchiveParticlesEffectName {
  pub(super) fn of(name: &str, effects: &HashSet<&str>) -> Self {
    Self {
      name: name.to_owned(),
      is_defined: effects.contains(name),
    }
  }

  /// Looks up the effect of an optional child slot, or returns `None` for an empty name, as most child slots have.
  pub(super) fn of_optional(name: &str, effects: &HashSet<&str>) -> Option<Self> {
    (!name.is_empty()).then(|| Self::of(name, effects))
  }
}

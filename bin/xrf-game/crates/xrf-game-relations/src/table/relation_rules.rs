use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_game_definition::{DefinitionKind, DefinitionReferenceMap};

/// Rules of one faction or species about its relations.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub(crate) struct RelationRules {
  /// Name of the definition whose rules apply where these say nothing.
  pub(crate) derives_from: Option<String>,
  /// Regard for each other that `regards` leaves out.
  pub(crate) others: Option<f32>,
  /// Regard by each other that says nothing of this one.
  pub(crate) from_others: Option<f32>,
  /// Regard for each one named.
  pub(crate) regards: BTreeMap<String, f32>,
}

impl RelationRules {
  /// Returns the values of `regards` by name.
  pub(crate) fn collect_regards<K: DefinitionKind>(regards: &DefinitionReferenceMap<K, f32>) -> BTreeMap<String, f32> {
    regards
      .iter()
      .map(|(name, value)| (String::from(name), *value))
      .collect()
  }
}

use serde::Serialize;
use xrf_game_definition::{Definition, DefinitionReference, DefinitionReferenceMap};

use crate::faction::faction_kind::FactionKind;
use crate::table::relation_rules::RelationRules;

/// A faction that people belong to, and how it regards the others. X-Ray's community.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
#[definition(kind = FactionKind)]
pub struct FactionDefinition {
  /// Faction whose relations this one has, both ways, where it says nothing itself. That one derives from none.
  pub derives_from: Option<DefinitionReference<FactionKind>>,
  /// Regard for each faction that `regards` leaves out, but for itself and those it shares a base with.
  pub others: Option<f32>,
  /// Regard for this faction by each one that says nothing of it, but for itself and those it shares a base with.
  pub from_others: Option<f32>,
  /// Regard for each faction named, this one among them: the higher the number, the friendlier.
  pub regards: DefinitionReferenceMap<FactionKind, f32>,
}

impl From<FactionDefinition> for RelationRules {
  fn from(definition: FactionDefinition) -> Self {
    let FactionDefinition {
      derives_from,
      others,
      from_others,
      regards,
    } = definition;

    Self {
      derives_from: derives_from.map(|base| String::from(base.get_name())),
      others,
      from_others,
      regards: Self::collect_regards(&regards),
    }
  }
}

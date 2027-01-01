use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_game_definition::{DefinitionKind, DefinitionLoader, DefinitionType};

use crate::faction::faction_definition::FactionDefinition;
use crate::faction::faction_kind::FactionKind;
use crate::scale::relation_scale::RelationScale;
use crate::scale::relation_scale_definition::RelationScaleDefinition;
use crate::scale::relation_scale_kind::RelationScaleKind;
use crate::species::species_definition::SpeciesDefinition;
use crate::species::species_kind::SpeciesKind;
use crate::table::relation_table::RelationTable;

/// Relations that a game's definitions declare. They are read once at its start and never saved or digested.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct RelationDefinitions {
  /// Relations between two people, by their factions.
  pub factions: RelationTable,
  /// Relations of every other pair, by their species.
  pub species: RelationTable,
}

impl RelationDefinitions {
  /// Reads every scale, faction and species of `loader`.
  ///
  /// It is a failure to declare factions or species without their scale. A scale of another name is a warning.
  pub fn read(loader: &mut DefinitionLoader) -> Self {
    let mut scales: BTreeMap<String, RelationScale> = BTreeMap::new();

    for (name, definition) in loader.read::<RelationScaleDefinition>() {
      if ![FactionKind::NAME, SpeciesKind::NAME].contains(&name.as_str()) {
        loader.push_warning::<RelationScaleDefinition>(
          &name,
          format!(
            "nothing reads it: a scale is '{}' or '{}'",
            FactionKind::NAME,
            SpeciesKind::NAME
          ),
        );
      }

      let scale: RelationScale = RelationScale::read(loader, &name, definition);

      scales.insert(name, scale);
    }

    Self::check_scale::<FactionDefinition>(loader);
    Self::check_scale::<SpeciesDefinition>(loader);

    Self {
      factions: RelationTable::read::<FactionDefinition>(loader, scales.remove(FactionKind::NAME).unwrap_or_default()),
      species: RelationTable::read::<SpeciesDefinition>(loader, scales.remove(SpeciesKind::NAME).unwrap_or_default()),
    }
  }

  /// Reports definitions of `D` without the scale of their kind, once, at the first of them.
  fn check_scale<D: DefinitionType>(loader: &mut DefinitionLoader) {
    let kind: &str = <D::Kind as DefinitionKind>::NAME;

    let has_scale: bool = loader
      .list_names::<RelationScaleDefinition>()
      .any(|scale| scale == kind);
    let first: Option<String> = loader.list_names::<D>().next().map(String::from);

    if let Some(first) = first
      && !has_scale
    {
      loader.push_definition_failure::<D>(
        &first,
        format!(
          "its relations have no levels: nothing declares [{}.{kind}]",
          RelationScaleKind::NAME
        ),
      );
    }
  }
}

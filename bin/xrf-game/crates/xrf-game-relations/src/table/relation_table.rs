use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_game_definition::{DefinitionLoader, DefinitionType};
use xrf_text::EditDistance;

use crate::scale::relation_scale::RelationScale;
use crate::table::relation::Relation;
use crate::table::relation_rules::RelationRules;
use crate::table::relation_source::RelationSource;

/// Relations between every two definitions of one kind.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct RelationTable {
  rules: BTreeMap<String, RelationRules>,
  scale: RelationScale,
}

impl RelationTable {
  /// Reads every definition of `D`, whose relations `scale` cuts into levels.
  ///
  /// It is a failure to derive from one that derives from another.
  pub(crate) fn read<D: DefinitionType + Into<RelationRules>>(
    loader: &mut DefinitionLoader,
    scale: RelationScale,
  ) -> Self {
    let rules: BTreeMap<String, RelationRules> = loader
      .read::<D>()
      .into_iter()
      .map(|(name, definition)| (name, definition.into()))
      .collect();

    for (name, derived) in &rules {
      if let Some(base) = &derived.derives_from
        && rules.get(base).is_some_and(|base| base.derives_from.is_some())
      {
        loader.push_failure::<D>(
          name,
          "derives_from",
          format!("is '{base}', which derives from another itself: name one that does not"),
        );
      }
    }

    Self { rules, scale }
  }

  /// Returns how `holder` regards `target`, or `None` for a name that nothing declares and in a table without
  /// levels, which a load refuses.
  ///
  /// The holder's own rules come before those of its base, and both before what the target says of others' regard.
  pub fn find(&self, holder: &str, target: &str) -> Option<Relation<'_>> {
    let holders: Vec<&str> = self.list_with_base(holder)?;
    let targets: Vec<&str> = self.list_with_base(target)?;
    // The last of each is the base, or the definition itself without one. No default applies between kin.
    let is_kin: bool = holders.last() == targets.last();

    for name in holders {
      let rules: &RelationRules = self.rules.get(name)?;

      for target in &targets {
        if let Some(value) = rules.regards.get(*target) {
          return self.create_relation(*value, RelationSource::Regards { name, target });
        }
      }

      if let Some(value) = rules.others
        && !is_kin
      {
        return self.create_relation(value, RelationSource::Others { name });
      }
    }

    for name in targets {
      if let Some(value) = self.rules.get(name)?.from_others
        && !is_kin
      {
        return self.create_relation(value, RelationSource::FromOthers { name });
      }
    }

    self.create_relation(0.0, RelationSource::Undeclared)
  }

  /// Returns the name of every definition, in order.
  pub fn iter_names(&self) -> impl Iterator<Item = &str> {
    self.rules.keys().map(String::as_str)
  }

  pub fn contains(&self, name: &str) -> bool {
    self.rules.contains_key(name)
  }

  /// Returns the declared name closest to the misspelt `name`, if any is close.
  pub fn find_closest(&self, name: &str) -> Option<&str> {
    EditDistance::find_closest(name, self.iter_names())
  }

  /// Creates the relation of `value`, which `source` decided, or `None` without a scale.
  fn create_relation<'a>(&'a self, value: f32, source: RelationSource<'a>) -> Option<Relation<'a>> {
    Some(Relation {
      value,
      level: self.scale.get_level(value)?,
      source,
    })
  }

  /// Returns the name of the definition `name`, then that of its base, or `None` when nothing declares it.
  fn list_with_base(&self, name: &str) -> Option<Vec<&str>> {
    let (name, rules) = self.rules.get_key_value(name)?;

    Some(
      std::iter::once(name.as_str())
        .chain(rules.derives_from.as_deref())
        .collect(),
    )
  }
}

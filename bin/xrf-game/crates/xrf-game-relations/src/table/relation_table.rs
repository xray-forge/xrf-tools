use serde::Serialize;
use xrf_game_definition::{DefinitionId, DefinitionLoader, DefinitionTable, DefinitionType};
use xrf_game_serialization::StateKeySpace;

use crate::scale::relation_scale::RelationScale;
use crate::table::relation::Relation;
use crate::table::relation_rules::RelationRules;
use crate::table::relation_source::RelationSource;

/// Relations between every two definitions of one kind, by their ids.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(bound = "I: DefinitionId")]
pub struct RelationTable<I> {
  /// Rules of each definition, in name order.
  rules: DefinitionTable<I, RelationRules>,
  scale: RelationScale,
  /// Number at which each holder regards each target, a row for each holder, worked out from `rules` once.
  #[serde(skip)]
  values: Vec<f32>,
}

impl<I> Default for RelationTable<I>
where
  DefinitionTable<I, RelationRules>: Default,
{
  fn default() -> Self {
    Self {
      rules: DefinitionTable::default(),
      scale: RelationScale::default(),
      values: Vec::new(),
    }
  }
}

impl<I: DefinitionId> RelationTable<I> {
  /// Number of a relation that nothing is said of.
  const UNDECLARED: f32 = 0.0;

  /// Reads every definition of `D`, whose relations `scale` cuts into levels.
  ///
  /// It is a failure to derive from one that derives from another.
  pub(crate) fn read<D: DefinitionType + Into<RelationRules>>(
    loader: &mut DefinitionLoader,
    scale: RelationScale,
  ) -> Self {
    let rules: DefinitionTable<I, RelationRules> = loader
      .read::<D>()
      .into_iter()
      .map(|(name, definition)| (name, definition.into()))
      .collect();

    for (name, (_, derived)) in rules.iter_names().zip(rules.iter()) {
      if let Some(base) = &derived.derives_from
        && Self::find_rules(&rules, base).is_some_and(|base| base.derives_from.is_some())
      {
        loader.push_failure::<D>(
          name,
          "derives_from",
          format!("is '{base}', which derives from another itself: name one that does not"),
        );
      }
    }

    let values: Vec<f32> = rules
      .iter()
      .flat_map(|(holder, _)| rules.iter().map(move |(target, _)| (holder, target)))
      .map(|(holder, target)| Self::decide(&rules, holder, target).map_or(Self::UNDECLARED, |(value, _)| value))
      .collect();

    Self { rules, scale, values }
  }

  /// Returns how `holder` regards `target`, or `None` for an id past the last definition and in a table without levels,
  /// which a load refuses.
  pub fn get(&self, holder: I, target: I) -> Option<Relation<'_>> {
    let [holder, target] = [holder, target].map(|id| id.get_key().get_index() as usize);
    let count: usize = self.rules.len();

    if target >= count {
      return None;
    }

    self.create_relation(*self.values.get(holder * count + target)?)
  }

  /// Returns the relation of two that nothing is said of, or `None` in a table without levels.
  pub(crate) fn get_undeclared(&self) -> Option<Relation<'_>> {
    self.create_relation(Self::UNDECLARED)
  }

  /// Returns the field that decides how `holder` regards `target`, or `None` for an id past the last definition.
  pub fn get_source(&self, holder: I, target: I) -> Option<RelationSource<'_>> {
    Self::decide(&self.rules, holder, target).map(|(_, source)| source)
  }

  /// Returns the id of the definition `name`, or `None` for a name that nothing declares.
  pub fn find(&self, name: &str) -> Option<I> {
    self.rules.find(name)
  }

  /// Returns the name of the definition `id`, or `None` for an id past the last definition.
  pub fn get_name(&self, id: I) -> Option<&str> {
    self.rules.get_name(id)
  }

  /// Returns the name of every definition, in order.
  pub fn iter_names(&self) -> impl Iterator<Item = &str> {
    self.rules.iter_names()
  }

  /// Returns the declared name closest to the misspelt `name`, if any is close.
  pub fn find_closest(&self, name: &str) -> Option<&str> {
    self.rules.find_closest(name)
  }

  /// Returns the key space by which a save names the definitions.
  pub fn get_key_space(&self) -> &dyn StateKeySpace {
    &self.rules
  }

  pub fn is_empty(&self) -> bool {
    self.rules.is_empty()
  }

  fn create_relation(&self, value: f32) -> Option<Relation<'_>> {
    Some(Relation {
      value,
      level: self.scale.get_level(value)?,
    })
  }

  /// Returns the number at which `holder` regards `target` by `rules`, with the field that decides it.
  ///
  /// The holder's own rules come before those of its base, and both before what the target says of others' regard.
  fn decide(rules: &DefinitionTable<I, RelationRules>, holder: I, target: I) -> Option<(f32, RelationSource<'_>)> {
    let holders: Vec<&str> = Self::list_with_base(rules, holder)?;
    let targets: Vec<&str> = Self::list_with_base(rules, target)?;
    // The last of each is the base, or the definition itself without one. No default applies between kin.
    let is_kin: bool = holders.last() == targets.last();

    for name in holders {
      let rules: &RelationRules = Self::find_rules(rules, name)?;

      for target in &targets {
        if let Some(value) = rules.regards.get(*target) {
          return Some((*value, RelationSource::Regards { name, target }));
        }
      }

      if let Some(value) = rules.others
        && !is_kin
      {
        return Some((value, RelationSource::Others { name }));
      }
    }

    for name in targets {
      if let Some(value) = Self::find_rules(rules, name)?.from_others
        && !is_kin
      {
        return Some((value, RelationSource::FromOthers { name }));
      }
    }

    Some((Self::UNDECLARED, RelationSource::Undeclared))
  }

  /// Returns the name of the definition `id`, then that of its base, or `None` for an id past the last
  /// definition.
  fn list_with_base(rules: &DefinitionTable<I, RelationRules>, id: I) -> Option<Vec<&str>> {
    Some(
      std::iter::once(rules.get_name(id)?)
        .chain(rules.get(id)?.derives_from.as_deref())
        .collect(),
    )
  }

  fn find_rules<'a>(rules: &'a DefinitionTable<I, RelationRules>, name: &str) -> Option<&'a RelationRules> {
    rules.get(rules.find(name)?)
  }
}

use xrf_collections::{BTreeMap, BTreeSet};
use xrf_game_definition::{DefinitionKind, DefinitionLoader, DefinitionReference, DefinitionType};
use xrf_game_objects::EntityName;

/// Definition of kind `K` that each entity refers to. Several entities may refer to one.
///
/// A system finds what it knows of an object by its entity, so it keys what it reads through this.
#[derive(Clone, Debug)]
pub struct EntityReferences<K: DefinitionKind> {
  entities: BTreeMap<EntityName, DefinitionReference<K>>,
}

impl<K: DefinitionKind> EntityReferences<K> {
  /// Creates the references of the `entities` that have one of this kind.
  pub fn new(entities: impl IntoIterator<Item = (EntityName, DefinitionReference<K>)>) -> Self {
    Self {
      entities: entities.into_iter().collect(),
    }
  }

  /// Returns the one of `definitions`, given by name, that each entity refers to, by entity.
  ///
  /// The loader reports an undeclared name as a failure, and here its entity is left out.
  pub fn key_by_entity<T: Clone>(&self, definitions: &BTreeMap<String, T>) -> BTreeMap<EntityName, T> {
    self
      .entities
      .iter()
      .filter_map(|(entity, reference)| Some((entity.clone(), definitions.get(reference.get_name())?.clone())))
      .collect()
  }

  /// Returns every entity that refers to a definition, with the definition's name.
  pub fn iter(&self) -> impl Iterator<Item = (&EntityName, &str)> {
    self
      .entities
      .iter()
      .map(|(entity, reference)| (entity, reference.get_name()))
  }

  /// Returns the names of the definitions that entities refer to.
  pub fn list_names(&self) -> BTreeSet<&str> {
    self.entities.values().map(DefinitionReference::get_name).collect()
  }

  /// Warns of each of `definitions` that no entity refers to, as nothing in the game is then made with it. After a
  /// failure it says nothing, since the entity may be what was refused.
  pub fn check_used<T: DefinitionType>(&self, loader: &mut DefinitionLoader, definitions: &BTreeMap<String, T>) {
    self.check_used_beside(loader, definitions, &BTreeSet::new());
  }

  /// Warns as [`Self::check_used`] does, but not of the definitions named in `others`, which other definitions use.
  pub fn check_used_beside<T: DefinitionType>(
    &self,
    loader: &mut DefinitionLoader,
    definitions: &BTreeMap<String, T>,
    others: &BTreeSet<&str>,
  ) {
    if loader.has_failures() {
      return;
    }

    let used: BTreeSet<&str> = self.list_names();

    for name in definitions
      .keys()
      .map(String::as_str)
      .filter(|name| !used.contains(name) && !others.contains(name))
    {
      loader.push_warning::<T>(name, "is named by no entity, so nothing in the game is made with it");
    }
  }
}

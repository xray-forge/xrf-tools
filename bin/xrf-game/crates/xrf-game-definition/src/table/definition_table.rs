use serde::{Serialize, Serializer};
use xrf_collections::{BTreeMap, HashMap};
use xrf_game_serialization::{StateKey, StateKeySpace};
use xrf_text::EditDistance;

use crate::load::definition_loader::DefinitionLoader;
use crate::read::definition_type::DefinitionType;
use crate::table::definition_id::DefinitionId;
use crate::table::definition_table_entry::DefinitionTableEntry;

/// Definitions of one kind, by id and by name, as their system keeps them. They are read once at a game's start and
/// never saved or digested.
///
/// It is the key space of its ids, so a save names a definition where the state holds an id.
#[derive(Clone, Debug, PartialEq)]
pub struct DefinitionTable<I, T> {
  /// Each definition at the index of its id.
  entries: Vec<DefinitionTableEntry<I, T>>,
  ids: HashMap<String, I>,
}

impl<I, T> Default for DefinitionTable<I, T> {
  fn default() -> Self {
    Self {
      entries: Vec::new(),
      ids: HashMap::default(),
    }
  }
}

impl<I: DefinitionId, T> DefinitionTable<I, T> {
  /// Creates a table of `definitions` in the order that `get_order` gives, and by name where they share a place.
  pub fn in_order(definitions: BTreeMap<String, T>, get_order: impl Fn(&T) -> u32) -> Self {
    let mut ordered: Vec<(String, T)> = definitions.into_iter().collect();

    // The names are in order already, and the sort keeps them so.
    ordered.sort_by_key(|(_, definition)| get_order(definition));

    ordered.into_iter().collect()
  }

  /// Adds `definition` under `name`, which the table does not have yet, after the others.
  pub fn push(&mut self, name: String, definition: T) -> I {
    // A tree has far fewer definitions than a `u32` counts.
    let index: u32 = u32::try_from(self.entries.len()).unwrap_or(u32::MAX);
    let id: I = I::from_key(StateKey::named(index, &name));

    debug_assert!(!self.ids.contains_key(&name), "'{name}' is in the table already");

    self.ids.insert(name.clone(), id);
    self.entries.push(DefinitionTableEntry {
      id,
      name,
      definition,
      fingerprint: None,
    });

    id
  }

  /// Takes the fingerprint of each definition that `loader` read as a `D`, so a load finds those that changed since the
  /// save (`DefinitionLoader::find_fingerprint`). One that the game declares itself has none. Called once for each
  /// type, where several share the table.
  pub fn read_fingerprints<D: DefinitionType>(&mut self, loader: &DefinitionLoader) {
    for entry in &mut self.entries {
      entry.fingerprint = loader.find_fingerprint::<D>(&entry.name).or(entry.fingerprint);
    }
  }

  /// Returns the definition `id`, or `None` for an id past the last definition.
  pub fn get(&self, id: I) -> Option<&T> {
    self.get_entry(id.get_key().get_index()).map(|entry| &entry.definition)
  }

  /// Returns the name of the definition `id`, or `None` for an id past the last definition.
  pub fn get_name(&self, id: I) -> Option<&str> {
    self.find_key(id.get_key().get_index())
  }

  /// Returns the id of the definition at `index`, or `None` past the last.
  pub fn get_id(&self, index: u32) -> Option<I> {
    self.get_entry(index).map(|entry| entry.id)
  }

  /// Returns the id of the definition `name`, or `None` for a name that nothing declares.
  pub fn find(&self, name: &str) -> Option<I> {
    self.ids.get(name).copied()
  }

  /// Returns the declared name closest to the misspelt `name`, if any is close.
  pub fn find_closest(&self, name: &str) -> Option<&str> {
    EditDistance::find_closest(name, self.iter_names())
  }

  /// Returns every definition with its id, in the order of the ids.
  pub fn iter(&self) -> impl Iterator<Item = (I, &T)> {
    self.entries.iter().map(|entry| (entry.id, &entry.definition))
  }

  /// Returns the name of every definition, in the order of the ids.
  pub fn iter_names(&self) -> impl Iterator<Item = &str> {
    self.entries.iter().map(|entry| entry.name.as_str())
  }

  pub fn len(&self) -> usize {
    self.entries.len()
  }

  pub fn is_empty(&self) -> bool {
    self.entries.is_empty()
  }

  fn get_entry(&self, index: u32) -> Option<&DefinitionTableEntry<I, T>> {
    self.entries.get(usize::try_from(index).ok()?)
  }
}

impl<I: DefinitionId, T> FromIterator<(String, T)> for DefinitionTable<I, T> {
  /// Creates a table of definitions by name, no name twice, in the order given.
  fn from_iter<D: IntoIterator<Item = (String, T)>>(definitions: D) -> Self {
    let mut table: Self = Self::default();

    for (name, definition) in definitions {
      table.push(name, definition);
    }

    table
  }
}

impl<I: DefinitionId, T: Serialize> Serialize for DefinitionTable<I, T> {
  /// Writes each definition under its name, in the order of the ids.
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.collect_map(self.entries.iter().map(|entry| (&entry.name, &entry.definition)))
  }
}

impl<I: DefinitionId, T> StateKeySpace for DefinitionTable<I, T> {
  fn get_space(&self) -> &'static str {
    I::SPACE
  }

  fn find_key(&self, index: u32) -> Option<&str> {
    self.get_entry(index).map(|entry| entry.name.as_str())
  }

  fn find_index(&self, key: &str) -> Option<u32> {
    self.find(key).map(|id| id.get_key().get_index())
  }

  fn find_fingerprint(&self, index: u32) -> Option<u64> {
    self.get_entry(index)?.fingerprint
  }

  fn get_count(&self) -> u32 {
    // Indexes are `u32`, so a table never holds more definitions.
    u32::try_from(self.entries.len()).unwrap_or(u32::MAX)
  }
}

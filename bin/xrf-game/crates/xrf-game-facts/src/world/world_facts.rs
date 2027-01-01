use xrf_collections::BTreeSet;
use xrf_game_expression::ExpressionNames;
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_serialization::StateSerialize;

use crate::definition::declared_fact::DeclaredFact;
use crate::definition::fact_definitions::FactDefinitions;
use crate::definition::fact_id::FactId;
use crate::value::fact_value::FactValue;
use crate::world::fact_error::FactError;
use crate::world::stored_fact::StoredFact;

/// Values of the facts a game has set, in name order. Saves and digests keep them.
///
/// A value that equals the default is kept too: a later change of the default then moves only the facts the game never
/// set, not what already happened in it.
///
/// Every value is one its fact takes, once a load has reconciled a save's.
#[derive(Clone, Debug, Default, Eq, PartialEq, StateSerialize)]
pub struct WorldFacts {
  /// Sorted by fact, so a digest does not depend on the order of writes.
  stored: Vec<StoredFact>,
  /// Facts whose value changed since [`Self::take_changed`], each once and sorted. Saved, as what waits for a change is
  /// told of it in the next tick.
  changed: Vec<FactId>,
}

impl WorldFacts {
  /// Returns the value of `fact` when the game has set it.
  pub fn get_stored(&self, fact: FactId) -> Option<&FactValue> {
    self.find_row(fact).ok().map(|index| &self.stored[index].value)
  }

  /// Sets the fact `name` to the value `text` writes, `true` for a boolean without one.
  ///
  /// # Errors
  ///
  /// Returns an error, with nothing changed, when no definition declares the fact or it does not take the value.
  pub fn set(&mut self, definitions: &FactDefinitions, name: &str, text: Option<&str>) -> Result<(), FactError> {
    let (fact, declared): (FactId, &DeclaredFact) = Self::find_declared(definitions, name)?;
    let value: FactValue = definitions
      .read_value(declared, text)
      .map_err(|problem| FactError::Value {
        fact: String::from(name),
        problem,
      })?;

    self.store(fact, declared, value);

    Ok(())
  }

  /// Sets the fact `name` to `entity`.
  ///
  /// # Errors
  ///
  /// Returns an error, with nothing changed, when no definition declares the fact or it holds no entity.
  pub fn set_entity(&mut self, definitions: &FactDefinitions, name: &str, entity: ObjectId) -> Result<(), FactError> {
    let (fact, declared): (FactId, &DeclaredFact) = Self::find_declared(definitions, name)?;
    let value: FactValue = FactValue::Entity(Some(entity));

    if let Some(problem) = definitions.find_problem(declared, &value) {
      return Err(FactError::Value {
        fact: String::from(name),
        problem,
      });
    }

    self.store(fact, declared, value);

    Ok(())
  }

  /// Adds `amount`, which may be below 0, to the integer fact `name`. A sum past the range of an integer stays at its
  /// end.
  ///
  /// # Errors
  ///
  /// Returns an error, with nothing changed, when no definition declares the fact or it is no integer.
  pub fn add(&mut self, definitions: &FactDefinitions, name: &str, amount: i32) -> Result<(), FactError> {
    let (fact, declared): (FactId, &DeclaredFact) = Self::find_declared(definitions, name)?;
    let FactValue::Integer(held) = self.get_stored(fact).unwrap_or(&declared.default) else {
      return Err(FactError::Value {
        fact: String::from(name),
        problem: String::from("is no integer, so nothing is added to it"),
      });
    };
    let value: FactValue = FactValue::Integer(held.saturating_add(amount));

    self.store(fact, declared, value);

    Ok(())
  }

  /// Takes the facts whose value changed since the last call, sorted. A write of the value a fact already has changes
  /// nothing.
  pub fn take_changed(&mut self) -> Vec<FactId> {
    std::mem::take(&mut self.changed)
  }

  /// Returns the objects that facts hold and that are not in `objects` any more.
  pub fn list_gone(&self, objects: &ObjectRegistry) -> BTreeSet<ObjectId> {
    self
      .stored
      .iter()
      .filter_map(|StoredFact { value, .. }| match value {
        FactValue::Entity(entity) => *entity,
        _ => None,
      })
      .filter(|entity| !objects.get_records().contains(*entity))
      .collect()
  }

  /// Has each fact that holds one of `gone` hold none, which changes the fact.
  pub fn forget(&mut self, gone: &BTreeSet<ObjectId>) {
    if gone.is_empty() {
      return;
    }

    let mut changed: Vec<FactId> = Vec::new();

    for StoredFact { fact, value } in &mut self.stored {
      if matches!(value, FactValue::Entity(Some(entity)) if gone.contains(entity)) {
        *value = FactValue::Entity(None);
        changed.push(*fact);
      }
    }

    for fact in changed {
      self.note_change(fact);
    }
  }

  /// Fits the facts of a save to `definitions`, which may declare them otherwise: drops each value that its fact no
  /// longer takes, which changes the fact, and returns a line for each.
  pub fn reconcile(&mut self, definitions: &FactDefinitions) -> Vec<String> {
    let mut dropped: Vec<String> = Vec::new();
    let mut changed: Vec<FactId> = Vec::new();

    self.stored.retain(|StoredFact { fact, value }| {
      // A load names saved facts by the game's definitions, so each is declared.
      let Some(declared) = definitions.get(*fact) else {
        return false;
      };

      if let Some(problem) = definitions.find_problem(declared, value) {
        dropped.push(format!("Fact '{}' starts at its default: {problem}", declared.name));
        changed.push(*fact);

        return false;
      }

      true
    });

    for fact in changed {
      self.note_change(fact);
    }

    dropped
  }

  /// Returns the fact `name` with its declaration.
  ///
  /// # Errors
  ///
  /// Returns an error when no definition declares it.
  fn find_declared<'d>(definitions: &'d FactDefinitions, name: &str) -> Result<(FactId, &'d DeclaredFact), FactError> {
    definitions
      .find(name)
      .and_then(|fact| Some((fact, definitions.get(fact)?)))
      .ok_or_else(|| FactError::Undeclared {
        fact: String::from(name),
        closest: definitions.find_closest_fact(name).map(String::from),
      })
  }

  /// Keeps `value` of `fact`, which `declared` declares and which takes it.
  fn store(&mut self, fact: FactId, declared: &DeclaredFact, value: FactValue) {
    if self.get_stored(fact).unwrap_or(&declared.default) != &value {
      self.note_change(fact);
    }

    match self.find_row(fact) {
      Ok(index) => self.stored[index].value = value,
      Err(index) => self.stored.insert(index, StoredFact { fact, value }),
    }
  }

  fn note_change(&mut self, fact: FactId) {
    if let Err(index) = self.changed.binary_search(&fact) {
      self.changed.insert(index, fact);
    }
  }

  /// Returns the index of the row of `fact`, or the index it would take.
  fn find_row(&self, fact: FactId) -> Result<usize, usize> {
    self.stored.binary_search_by_key(&fact, |row| row.fact)
  }
}

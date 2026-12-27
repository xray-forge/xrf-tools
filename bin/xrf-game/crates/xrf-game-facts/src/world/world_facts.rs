use xrf_game_archive::Archived;
use xrf_game_expression::ExpressionNames;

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
/// Every value is one its fact takes, once a load has settled a save's.
#[derive(Clone, Debug, Default, Eq, PartialEq, Archived)]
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
    let (fact, declared): (FactId, &DeclaredFact) = definitions
      .find(name)
      .and_then(|fact| Some((fact, definitions.get(fact)?)))
      .ok_or_else(|| FactError::Undeclared {
        fact: String::from(name),
        closest: definitions.find_closest_fact(name).map(String::from),
      })?;
    let value: FactValue = definitions
      .read_value(declared, text)
      .map_err(|problem| FactError::Value {
        fact: String::from(name),
        problem,
      })?;

    if self.get_stored(fact).unwrap_or(&declared.default) != &value {
      self.note_change(fact);
    }

    match self.find_row(fact) {
      Ok(index) => self.stored[index].value = value,
      Err(index) => self.stored.insert(index, StoredFact { fact, value }),
    }

    Ok(())
  }

  /// Takes the facts whose value changed since the last call, sorted. A write of the value a fact already has changes
  /// nothing.
  pub fn take_changed(&mut self) -> Vec<FactId> {
    std::mem::take(&mut self.changed)
  }

  /// Drops each value that its fact in `definitions` no longer takes, which changes the fact, and returns a line for
  /// each.
  ///
  /// Call it after loading a save, whose facts may have been declared otherwise.
  pub fn settle(&mut self, definitions: &FactDefinitions) -> Vec<String> {
    let mut dropped: Vec<String> = Vec::new();
    let mut changed: Vec<FactId> = Vec::new();

    self.stored.retain(|StoredFact { fact, value }| {
      // A load names saved facts by the game's definitions, so each is declared.
      let Some(declared) = definitions.get(*fact) else {
        return false;
      };

      if let Some(problem) = definitions.find_problem(declared, value) {
        dropped.push(format!("fact '{}' starts at its default: {problem}", declared.name));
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

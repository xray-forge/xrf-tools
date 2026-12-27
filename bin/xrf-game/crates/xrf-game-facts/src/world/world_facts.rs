use xrf_game_archive::Archived;
use xrf_text::EditDistance;

use crate::definition::declared_fact::DeclaredFact;
use crate::definition::fact_definitions::FactDefinitions;
use crate::definition::fact_id::FactId;
use crate::value::fact_type::FactType;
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
        closest: EditDistance::find_closest(name, definitions.iter().map(|(_, fact)| fact.name.as_str()))
          .map(String::from),
      })?;
    let value: FactValue = Self::read_value(definitions, declared, text).map_err(|problem| FactError::Value {
      fact: String::from(name),
      problem,
    })?;

    match self.find_row(fact) {
      Ok(index) => self.stored[index].value = value,
      Err(index) => self.stored.insert(index, StoredFact { fact, value }),
    }

    Ok(())
  }

  /// Drops each value that its fact in `definitions` no longer takes, and returns a line for each.
  ///
  /// Call it after loading a save, whose facts may have been declared otherwise.
  pub fn settle(&mut self, definitions: &FactDefinitions) -> Vec<String> {
    let mut dropped: Vec<String> = Vec::new();

    self.stored.retain(|StoredFact { fact, value }| {
      // A load names saved facts by the game's definitions, so each is declared.
      let Some(declared) = definitions.get(*fact) else {
        return false;
      };

      if let Some(problem) = definitions.find_problem(declared, value) {
        dropped.push(format!("fact '{}' starts at its default: {problem}", declared.name));

        return false;
      }

      true
    });

    dropped
  }

  /// Returns the index of the row of `fact`, or the index it would take.
  fn find_row(&self, fact: FactId) -> Result<usize, usize> {
    self.stored.binary_search_by_key(&fact, |row| row.fact)
  }

  /// Reads `text` as a value of `declared`.
  ///
  /// # Errors
  ///
  /// Returns the reason the fact does not take it.
  fn read_value(
    definitions: &FactDefinitions,
    declared: &DeclaredFact,
    text: Option<&str>,
  ) -> Result<FactValue, String> {
    let value: FactValue = match text {
      Some(text) => declared.r#type.parse_value(text)?,
      None if declared.r#type == FactType::Boolean => FactValue::Boolean(true),
      None => return Err(String::from("only a boolean is set without a value")),
    };

    match definitions.find_problem(declared, &value) {
      Some(problem) => Err(problem),
      None => Ok(value),
    }
  }
}

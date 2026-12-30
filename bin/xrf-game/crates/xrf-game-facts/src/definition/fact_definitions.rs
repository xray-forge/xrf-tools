use serde::{Serialize, Serializer};
use xrf_definition::{DefinitionKey, DefinitionNames};
use xrf_game_definition::{DefinitionId, DefinitionKind, DefinitionLoader, DefinitionTable};
use xrf_game_expression::{ExpressionFact, ExpressionNames};
use xrf_game_serialization::{StateKeyChanges, StateKeySpace};

use crate::definition::declared_fact::DeclaredFact;
use crate::definition::fact_definition::FactDefinition;
use crate::definition::fact_id::FactId;
use crate::definition::fact_kind::FactKind;
use crate::value::fact_type::FactType;
use crate::value::fact_value::FactValue;

/// Facts of a game by id and by name. They are read once at its start and never saved or digested; `WorldFacts` keeps
/// their values.
#[derive(Clone, Debug, Default)]
pub struct FactDefinitions {
  /// Facts, in name order.
  facts: DefinitionTable<FactId, DeclaredFact>,
  names: DefinitionNames,
}

impl FactDefinitions {
  /// Reads every fact of `loader`. Read them after every other kind, since a fact may name definitions of any.
  ///
  /// It is a failure to have a name no condition can read, a `kind` that no definitions are read of, none for the type
  /// `definition` or one for another type, and a default that the type does not take.
  pub fn read(loader: &mut DefinitionLoader) -> Self {
    let mut declared: Self = Self {
      facts: DefinitionTable::default(),
      names: loader.collect_names(),
    };

    for (name, definition) in loader.read::<FactDefinition>() {
      if let Err(problem) = FactDefinition::check_name(&name) {
        loader.push_definition_failure::<FactDefinition>(&name, problem);

        continue;
      }

      if let Some(problem) = Self::check_kind(loader, &definition) {
        loader.push_failure::<FactDefinition>(&name, "kind", problem);

        continue;
      }

      match Self::read_default(&definition) {
        Ok(default) => {
          if let (Some(kind), FactValue::Definition(Some(target))) = (&definition.kind, &default) {
            loader.push_reference::<FactDefinition>(
              &name,
              "default",
              DefinitionKey {
                kind: kind.clone(),
                name: target.clone(),
              },
            );
          }

          declared.facts.push(
            name.clone(),
            DeclaredFact {
              name,
              r#type: definition.r#type,
              kind: definition.kind,
              default,
            },
          );
        }
        Err(problem) => loader.push_failure::<FactDefinition>(&name, "default", problem),
      }
    }

    declared.facts.read_fingerprints::<FactDefinition>(loader);

    declared
  }

  /// Returns the fact `fact`, or `None` for an id of other definitions.
  pub fn get(&self, fact: FactId) -> Option<&DeclaredFact> {
    self.facts.get(fact)
  }

  /// Returns the fact named `name`.
  pub fn find(&self, name: &str) -> Option<FactId> {
    self.facts.find(name)
  }

  /// Returns whether the fact `name` holds an entity.
  pub fn holds_entity(&self, name: &str) -> bool {
    self
      .find(name)
      .and_then(|fact| self.get(fact))
      .is_some_and(|fact| fact.r#type == FactType::Entity)
  }

  /// Returns the names of the game's definitions, which facts and the arguments of functions name.
  pub fn get_definition_names(&self) -> &DefinitionNames {
    &self.names
  }

  /// Returns the id whose [`FactId::get_number`] is `number`.
  pub(crate) fn find_id(&self, number: u32) -> Option<FactId> {
    self.facts.get_id(number)
  }

  /// Returns the fact whose [`FactId::get_number`] is `number`.
  pub fn find_by_number(&self, number: u32) -> Option<&DeclaredFact> {
    self.get(self.find_id(number)?)
  }

  /// Returns the facts whose declaration `changes` tells of.
  pub fn list_changed(&self, changes: &StateKeyChanges) -> Vec<FactId> {
    changes.iter(FactId::SPACE).filter_map(|name| self.find(name)).collect()
  }

  /// Returns every fact by its id, in name order.
  pub fn iter(&self) -> impl Iterator<Item = (FactId, &DeclaredFact)> {
    self.facts.iter()
  }

  /// Returns the key space by which a save names facts.
  pub fn get_key_space(&self) -> &dyn StateKeySpace {
    &self.facts
  }

  pub fn len(&self) -> usize {
    self.facts.len()
  }

  pub fn is_empty(&self) -> bool {
    self.facts.is_empty()
  }

  /// Reads `text` as a value of `fact`, `true` for a boolean without one.
  ///
  /// # Errors
  ///
  /// Returns the reason the fact does not take it.
  pub(crate) fn read_value(&self, fact: &DeclaredFact, text: Option<&str>) -> Result<FactValue, String> {
    let value: FactValue = match text {
      Some(text) => fact.r#type.parse_value(text)?,
      None if fact.r#type == FactType::Boolean => FactValue::Boolean(true),
      None => return Err(String::from("only a boolean is set without a value")),
    };

    match self.find_problem(fact, &value) {
      Some(problem) => Err(problem),
      None => Ok(value),
    }
  }

  /// Returns the reason `fact` does not take `value`, if any: another type, or a definition the game does not have.
  pub(crate) fn find_problem(&self, fact: &DeclaredFact, value: &FactValue) -> Option<String> {
    if value.get_type() != fact.r#type {
      return Some(format!("'{value}' is of another type"));
    }

    let (Some(kind), FactValue::Definition(Some(target))) = (&fact.kind, value) else {
      return None;
    };

    self
      .names
      .ensure_declared(&DefinitionKey {
        kind: kind.clone(),
        name: target.clone(),
      })
      .err()
  }

  /// Returns the reason the `kind` of `definition` is refused, if any.
  fn check_kind(loader: &DefinitionLoader, definition: &FactDefinition) -> Option<String> {
    match (definition.r#type, &definition.kind) {
      (FactType::Definition, None) => Some(String::from(
        "is missing: a fact that names definitions says of which kind",
      )),
      (FactType::Definition, Some(kind)) => {
        (!loader.get_kinds().contains(kind)).then(|| format!("'{kind}' is no kind of definition"))
      }
      (_, Some(_)) => Some(String::from("counts only for the type 'definition'")),
      (_, None) => None,
    }
  }

  /// Reads the default of `definition`.
  ///
  /// # Errors
  ///
  /// Returns the reason its type does not take it.
  fn read_default(definition: &FactDefinition) -> Result<FactValue, String> {
    let empty: FactValue = definition.r#type.get_empty();
    let Some(text) = &definition.default else {
      return Ok(empty);
    };
    let default: FactValue = definition.r#type.parse_value(text)?;

    if definition.r#type == FactType::Entity && default != empty {
      return Err(String::from(
        "names an object, whose id belongs to one game: leave it out, and set the fact in play",
      ));
    }

    Ok(default)
  }
}

impl Serialize for FactDefinitions {
  /// Writes each fact under its name.
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    self.facts.serialize(serializer)
  }
}

impl ExpressionNames for FactDefinitions {
  fn find_fact(&self, name: &str) -> Option<ExpressionFact> {
    let fact: FactId = self.find(name)?;

    Some(ExpressionFact {
      id: fact.get_number(),
      r#type: self.get(fact)?.r#type.to_expression_type(),
    })
  }

  fn is_refused(&self, name: &str) -> bool {
    let key: DefinitionKey = DefinitionKey {
      kind: String::from(FactKind::NAME),
      name: String::from(name),
    };

    self.find(name).is_none() && self.names.ensure_declared(&key).is_ok()
  }

  fn find_closest_fact(&self, name: &str) -> Option<&str> {
    self.facts.find_closest(name)
  }

  fn find_definition_problem(&self, fact: u32, definition: &str) -> Option<String> {
    let declared: &DeclaredFact = self.find_by_number(fact)?;

    self.find_problem(declared, &FactValue::Definition(Some(String::from(definition))))
  }

  fn find_value_problem(&self, name: &str, text: Option<&str>) -> Option<String> {
    let declared: &DeclaredFact = self.get(self.find(name)?)?;

    match self.read_value(declared, text) {
      Ok(FactValue::Entity(Some(_))) => Some(String::from("an object's id belongs to one game: write 'none'")),
      Ok(_) => None,
      Err(problem) => Some(problem),
    }
  }
}

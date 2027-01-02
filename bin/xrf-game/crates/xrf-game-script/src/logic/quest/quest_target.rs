use std::fmt::{self, Display, Formatter};

use serde::{Serialize, Serializer};
use xrf_game_expression::{ExpressionNames, ExpressionSource};
use xrf_game_facts::{FactDefinitions, FactId, FactValue, WorldFacts};
use xrf_game_objects::{ObjectId, ObjectRegistry};

/// Object that a quest leads the player to.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum QuestTarget {
  /// Object that this fact holds.
  Fact { name: String, fact: FactId },
  /// Object that has this name in the world, its story id.
  Object(String),
}

impl QuestTarget {
  /// Reads the target `text`: `fact.guide` or `object.zat_guide`.
  ///
  /// # Errors
  ///
  /// Returns the reason it is no target.
  pub(crate) fn read(text: &str, facts: &FactDefinitions) -> Result<Self, String> {
    match ExpressionSource::split(text) {
      Some((ExpressionSource::Fact, name)) => match facts.find(name) {
        Some(fact) if facts.holds_object(name) => Ok(Self::Fact {
          name: String::from(name),
          fact,
        }),
        Some(_) => Err(format!("names the fact '{name}', which holds no object")),
        None => Err(match facts.find_closest_fact(name) {
          Some(closest) => format!("no definition declares a fact '{name}'; did you mean 'fact.{closest}'?"),
          None => format!("no definition declares a fact '{name}'"),
        }),
      },
      Some((ExpressionSource::Object, name)) if !name.is_empty() => Ok(Self::Object(String::from(name))),
      _ => Err(format!(
        "'{text}' is no target: write a fact that holds an object as 'fact.<name>', or a placed object as \
         'object.<name>'"
      )),
    }
  }

  /// Returns the name of the placed object it is, if it is one.
  pub fn get_object_name(&self) -> Option<&str> {
    match self {
      Self::Fact { .. } => None,
      Self::Object(name) => Some(name),
    }
  }

  /// Returns the object it is now, or `None` while the fact holds none or the game has none of that name.
  pub fn find(&self, facts: &WorldFacts, objects: &ObjectRegistry) -> Option<ObjectId> {
    match self {
      Self::Fact { fact, .. } => match facts.get_stored(*fact)? {
        FactValue::Object(object) => *object,
        _ => None,
      },
      Self::Object(name) => objects.find_by_story_id(name),
    }
  }
}

impl Display for QuestTarget {
  /// Formats the target as a definition writes it.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    match self {
      Self::Fact { name, .. } => write!(formatter, "fact.{name}"),
      Self::Object(name) => write!(formatter, "object.{name}"),
    }
  }
}

impl Serialize for QuestTarget {
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.collect_str(self)
  }
}

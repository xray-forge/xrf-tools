use serde::Serialize;
use xrf_game_facts::{FactDefinitions, FactId, FactValue, WorldFacts};
use xrf_game_objects::{ObjectId, ObjectRegistry};

/// Object that a quest leads the player to.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum QuestTarget {
  /// Entity that this fact holds.
  Fact {
    name: String,
    #[serde(skip)]
    fact: FactId,
  },
  /// Object of this story id.
  Story(String),
}

impl QuestTarget {
  /// Reads the target `text`: the fact of that name, or else a story id, which only the placed objects of a level know.
  ///
  /// # Errors
  ///
  /// Returns the reason the fact of that name is no target.
  pub(crate) fn read(text: &str, facts: &FactDefinitions) -> Result<Self, String> {
    match facts.find(text) {
      None => Ok(Self::Story(String::from(text))),
      Some(fact) if facts.holds_entity(text) => Ok(Self::Fact {
        name: String::from(text),
        fact,
      }),
      Some(_) => Err(format!("names the fact '{text}', which holds no entity")),
    }
  }

  /// Returns it as written.
  pub fn get_name(&self) -> &str {
    match self {
      Self::Fact { name, .. } => name,
      Self::Story(name) => name,
    }
  }

  /// Returns the object it is now, or `None` while the fact holds none or the game has none of that story id.
  pub fn find(&self, facts: &WorldFacts, objects: &ObjectRegistry) -> Option<ObjectId> {
    match self {
      Self::Fact { fact, .. } => match facts.get_stored(*fact)? {
        FactValue::Entity(entity) => *entity,
        _ => None,
      },
      Self::Story(story_id) => objects.find_by_story_id(story_id),
    }
  }
}

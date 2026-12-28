use xrf_game_objects::{ObjectId, ObjectRegistry};

/// Object as a person, an agent or a pick in the view names it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GameObjectReference {
  Id(ObjectId),
  /// Registry slot at any generation, as a pick in the view names it.
  Slot(u32),
  /// Placement key, or a story id when no object was placed under that key.
  Name(String),
}

impl GameObjectReference {
  /// Reads what a console line or an agent wrote: a number is an id, and anything else a name.
  ///
  /// # Errors
  ///
  /// Returns the reason for a number that no object has as its id.
  pub fn parse(text: &str) -> Result<Self, String> {
    match text.parse::<u64>() {
      Ok(raw) => ObjectId::of_raw(raw).map(Self::Id).ok_or_else(|| {
        format!("'{text}' is no object id: give one as find and the A-Life and inspector panels write it")
      }),
      Err(_) => Ok(Self::Name(String::from(text))),
    }
  }

  /// Finds the object in `objects`; `None` when there is none.
  pub(crate) fn find(&self, objects: &ObjectRegistry) -> Option<ObjectId> {
    match self {
      Self::Id(id) => objects.get_records().contains(*id).then_some(*id),
      Self::Slot(slot) => objects
        .get_records()
        .iter_from(ObjectId::of_index(*slot))
        .next()
        .map(|(id, _)| id)
        .filter(|id| id.get_index() == *slot),
      Self::Name(name) => objects
        .find_by_placement(name)
        .or_else(|| objects.find_by_story_id(name)),
    }
  }

  /// Returns the reason no object was found.
  pub fn describe_missing(&self) -> String {
    match self {
      Self::Id(id) => format!("No object {id}: the registry holds none by that id, or let it go"),
      Self::Slot(slot) => format!("Slot {slot} holds no object now"),
      Self::Name(name) => {
        format!("No object '{name}': the registry holds none by that placement key or story id, or let it go")
      }
    }
  }
}

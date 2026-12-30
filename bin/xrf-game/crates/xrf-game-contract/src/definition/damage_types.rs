use serde::Serialize;

use crate::combat::damage_type_id::DamageTypeId;

/// Names of the damage types a tree defines, in their order, read once at a game's start and shared by its systems.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize)]
#[serde(transparent)]
pub struct DamageTypes {
  names: Vec<String>,
}

impl DamageTypes {
  /// Creates a table of the types `names`, in their order. A type past the 65,535th is left out.
  pub fn new(names: impl IntoIterator<Item = String>) -> Self {
    Self {
      names: names.into_iter().take(usize::from(u16::MAX)).collect(),
    }
  }

  /// Returns the type `name`, or `None` for a name that no definition declares.
  pub fn find(&self, name: &str) -> Option<DamageTypeId> {
    self.iter().find_map(|(id, other)| (other == name).then_some(id))
  }

  /// Returns the name of `id`, or `None` for the id of another game.
  pub fn get_name(&self, id: DamageTypeId) -> Option<&str> {
    self.names.get(id.get_index()).map(String::as_str)
  }

  /// Returns every type with its name, in their order.
  pub fn iter(&self) -> impl Iterator<Item = (DamageTypeId, &str)> {
    (0..).map(DamageTypeId::new).zip(self.names.iter().map(String::as_str))
  }

  pub fn len(&self) -> usize {
    self.names.len()
  }

  pub fn is_empty(&self) -> bool {
    self.names.is_empty()
  }
}

use std::any::TypeId;
use std::fmt;
use std::hash::{Hash, Hasher};

use crate::session_part::SessionPart;

/// Part type as a value, for lists such as [`SessionPart::DEPENDENCIES`]. Ids are equal when they name the same type.
#[derive(Clone, Copy)]
pub struct SessionPartId {
  type_id: TypeId,
  name: &'static str,
  is_pooled: bool,
  is_transient: bool,
  dependencies: &'static [Self],
}

impl SessionPartId {
  /// Returns the id of part `K`. A dependency cycle fails to compile here, as each id holds its dependencies.
  pub const fn of<K: SessionPart>() -> Self {
    Self {
      type_id: TypeId::of::<K>(),
      name: K::NAME,
      is_pooled: K::IS_POOLED,
      is_transient: K::IS_TRANSIENT,
      dependencies: K::DEPENDENCIES,
    }
  }

  /// Returns the part's [`SessionPart::NAME`].
  pub fn get_name(self) -> &'static str {
    self.name
  }

  /// Returns the part's [`SessionPart::IS_POOLED`].
  pub fn is_pooled(self) -> bool {
    self.is_pooled
  }

  /// Returns the part's [`SessionPart::IS_TRANSIENT`].
  pub fn is_transient(self) -> bool {
    self.is_transient
  }

  /// Returns the part's [`SessionPart::DEPENDENCIES`].
  pub fn get_dependencies(self) -> &'static [Self] {
    self.dependencies
  }

  /// Returns the part's type, used as its key.
  pub fn get_type_id(self) -> TypeId {
    self.type_id
  }

  /// Lists `parts` and all their direct and indirect dependencies, each once, in the order first reached.
  pub fn list_transitive(parts: &[Self]) -> Vec<Self> {
    let mut listed: Vec<Self> = Vec::new();
    let mut pending: Vec<Self> = parts.iter().rev().copied().collect();

    while let Some(part) = pending.pop() {
      if !listed.contains(&part) {
        listed.push(part);
        pending.extend(part.dependencies.iter().rev());
      }
    }

    listed
  }
}

impl PartialEq for SessionPartId {
  fn eq(&self, other: &Self) -> bool {
    self.type_id == other.type_id
  }
}

impl Eq for SessionPartId {}

impl Hash for SessionPartId {
  fn hash<H: Hasher>(&self, state: &mut H) {
    self.type_id.hash(state);
  }
}

impl fmt::Debug for SessionPartId {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter.write_str(self.name)
  }
}

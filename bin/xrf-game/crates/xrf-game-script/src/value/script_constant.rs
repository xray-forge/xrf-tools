use crate::value::script_object_type::ScriptObjectType;

/// Object that scripts reach by a name of its own, and that is always there.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ScriptConstant {
  Actor,
}

impl ScriptConstant {
  pub const LIST: [Self; 1] = [Self::Actor];

  /// Returns the name that scripts write.
  pub fn get_name(self) -> &'static str {
    match self {
      Self::Actor => "ACTOR",
    }
  }

  /// Returns what it is, for a person.
  pub fn get_help(self) -> &'static str {
    match self {
      Self::Actor => "The actor of the game that is played, also after a load. Definitions write it as `actor`.",
    }
  }

  pub fn get_type(self) -> ScriptObjectType {
    match self {
      Self::Actor => ScriptObjectType::Actor,
    }
  }
}

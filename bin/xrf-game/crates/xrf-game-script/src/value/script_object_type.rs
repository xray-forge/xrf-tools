/// Type of a game object as scripts see it. A type with a parent has all that its parent has.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ScriptObjectType {
  GameObject,
  Creature,
  Actor,
  Item,
  Weapon,
  Volume,
}

impl ScriptObjectType {
  /// Every type, a parent before its own.
  pub const LIST: [Self; 6] = [
    Self::GameObject,
    Self::Creature,
    Self::Actor,
    Self::Item,
    Self::Weapon,
    Self::Volume,
  ];

  /// Returns the name that scripts write.
  pub fn get_name(self) -> &'static str {
    match self {
      Self::GameObject => "GameObject",
      Self::Creature => "Creature",
      Self::Actor => "Actor",
      Self::Item => "Item",
      Self::Weapon => "Weapon",
      Self::Volume => "Volume",
    }
  }

  /// Returns what it is, for a person.
  pub fn get_help(self) -> &'static str {
    match self {
      Self::GameObject => "Anything the game keeps an object of: a creature, a squad, an item, a box, a volume.",
      Self::Creature => "Stalker, monster or other creature, alive or dead, the actor included.",
      Self::Actor => "Creature that the player plays.",
      Self::Item => "Object that an inventory can hold.",
      Self::Weapon => "Weapon that a creature can hold and fire.",
      Self::Volume => "Space that tells who enters and exits it, such as a quest zone or a smart terrain.",
    }
  }

  /// Returns the type that it is a kind of, `None` for that of every object.
  pub fn get_parent(self) -> Option<Self> {
    match self {
      Self::GameObject => None,
      Self::Creature | Self::Item | Self::Volume => Some(Self::GameObject),
      Self::Actor => Some(Self::Creature),
      Self::Weapon => Some(Self::Item),
    }
  }
}

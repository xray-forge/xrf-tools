use xray_spawn::AlifeClass;

/// Kind of an inventory's owner, X-Ray's `CInventoryOwner`.
///
/// The actor has a belt and takes items at any weight. A stalker or trader has no outfit or PDA in its slots, and takes
/// only what its weight allows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InventoryOwner {
  Actor,
  Stalker,
}

impl InventoryOwner {
  /// Returns the owner kind of `class`, or `None` for a class without an inventory, such as a box or a monster.
  pub fn of_class(class: AlifeClass) -> Option<Self> {
    match class {
      AlifeClass::SeActor | AlifeClass::ClearSkySeActor => Some(Self::Actor),
      AlifeClass::SeStalker | AlifeClass::ClearSkySeStalker | AlifeClass::CseAlifeTrader => Some(Self::Stalker),
      _ => None,
    }
  }
}

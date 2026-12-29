use xrf_game_contract::CreatureType;

/// Kind of an inventory's owner, X-Ray's `CInventoryOwner`.
///
/// The actor has a belt and takes items at any weight. A stalker has no outfit or PDA in its slots, and takes only what
/// its weight allows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InventoryOwner {
  Actor,
  Stalker,
}

impl InventoryOwner {
  /// Returns the owner kind of a creature of `type`, or `None` for one that keeps no inventory, such as a monster.
  pub(crate) const fn of_type(r#type: CreatureType) -> Option<Self> {
    match r#type {
      CreatureType::Actor => Some(Self::Actor),
      CreatureType::Stalker => Some(Self::Stalker),
      CreatureType::Monster | CreatureType::Critter | CreatureType::Phantom => None,
    }
  }
}

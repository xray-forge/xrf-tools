use xrf_spawn::AlifeClass;

/// Who holds an inventory, `CInventoryOwner`: the actor, whose belt is used and who always takes, or a stalker or
/// trader, who refuses an outfit or PDA in its slots and takes only what its weight allows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InventoryOwner {
  Actor,
  Stalker,
}

impl InventoryOwner {
  /// The owner an object of `class` is; `None` for one that keeps no inventory, as a box or a monster.
  pub fn of_class(class: AlifeClass) -> Option<Self> {
    match class {
      AlifeClass::SeActor | AlifeClass::ClearSkySeActor => Some(Self::Actor),
      AlifeClass::SeStalker | AlifeClass::ClearSkySeStalker | AlifeClass::CseAlifeTrader => Some(Self::Stalker),
      _ => None,
    }
  }
}

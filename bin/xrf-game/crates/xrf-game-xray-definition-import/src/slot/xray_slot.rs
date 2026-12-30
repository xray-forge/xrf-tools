/// Slot that X-Ray's code gives a meaning (`inventory_space.h`), or the belt, with what it becomes.
#[derive(Clone, Copy, Debug)]
pub(crate) struct XraySlot {
  /// Number of the slot, from 1; `None` for the belt.
  pub(crate) number: Option<u8>,
  /// Name of the slot's definition.
  pub(crate) name: &'static str,
  pub(crate) order: u32,
  /// Equip type of the items that name the slot.
  pub(crate) equip_type: &'static str,
  /// Whether its item can be taken in hand where the config does not say (`defaultSlotActiveness`).
  pub(crate) is_drawn: bool,
  /// Part of its item's modifiers that counts, for gear that X-Ray's actor wears.
  pub(crate) worn_share: Option<&'static str>,
}

impl XraySlot {
  pub(crate) const PISTOL: u8 = 2;
  pub(crate) const RIFLE: u8 = 3;
  pub(crate) const GRENADE: u8 = 4;
  pub(crate) const BOLT: u8 = 6;
  pub(crate) const OUTFIT: u8 = 7;
  pub(crate) const HELMET: u8 = 12;
  pub(crate) const BACKPACK: u8 = 13;

  /// Last slot with a key of its own, `kWPN_1` to `kWPN_6` (`CInventory::Action`).
  const LAST_WITH_KEY: u8 = 6;

  /// Name of the belt's slot.
  pub(crate) const BELT: &'static str = "belt";

  /// Every slot that is imported, in the order they take items. X-Ray's others are not: the PDA's, where its notes and
  /// keys go too, the artefact's and that of scripted animations.
  pub(crate) const ALL: [Self; 12] = [
    Self::drawn(Self::PISTOL, "sidearm", 10, "pistol"),
    Self::drawn(Self::RIFLE, "primary", 20, "rifle"),
    Self::drawn(1, "knife", 30, "knife"),
    Self::drawn(Self::GRENADE, "grenade", 40, "grenade"),
    Self::drawn(5, "binoculars", 50, "binoculars"),
    Self::drawn(Self::BOLT, "bolt", 60, "bolt"),
    Self::carried(9, "detector", 70, "detector"),
    Self::worn(Self::OUTFIT, "outfit", 80),
    Self::worn(Self::HELMET, "helmet", 90),
    Self::worn(Self::BACKPACK, "backpack", 100),
    Self::carried(10, "torch", 110, "torch"),
    Self {
      number: None,
      name: Self::BELT,
      order: 120,
      equip_type: "artefact",
      is_drawn: false,
      worn_share: Some("condition"),
    },
  ];

  /// Returns whether the next item moves up as its item goes, which X-Ray does for a thrown grenade alone.
  pub(crate) fn is_refilled(self) -> bool {
    self.number == Some(Self::GRENADE)
  }

  /// Returns the action of the controls that draws the slot's item, or `None` for a slot without one.
  pub(crate) fn get_input_action(self) -> Option<String> {
    self
      .number
      .filter(|number| *number <= Self::LAST_WITH_KEY)
      .map(|number| format!("wpn_{number}"))
  }

  const fn carried(number: u8, name: &'static str, order: u32, equip_type: &'static str) -> Self {
    Self {
      number: Some(number),
      name,
      order,
      equip_type,
      is_drawn: false,
      worn_share: None,
    }
  }

  /// Creates a slot whose item can be taken in hand.
  const fn drawn(number: u8, name: &'static str, order: u32, equip_type: &'static str) -> Self {
    Self {
      is_drawn: true,
      ..Self::carried(number, name, order, equip_type)
    }
  }

  /// Creates a slot of worn gear, whose equip type has the slot's name.
  const fn worn(number: u8, name: &'static str, order: u32) -> Self {
    Self {
      worn_share: Some("full"),
      ..Self::carried(number, name, order, name)
    }
  }
}

# xrf-game-inventory

Inventories as monolith's `CInventory` keeps them, a library the systems call rather than a system: the game state owns
the `Inventory` and lends it where items change hands.

- **Who holds what** is the registry's parent relation; the inventory keeps only where each held item stands
  (`ItemPlace`: a slot, the belt or the ruck) and each owner's slot in hand. Places live while their item is online: an
  owner taken offline loses its items' places, as monolith clears their client data, and `place_online` places them
  again when it comes back; an item `give` makes for an offline owner stands nowhere until then.
- **Owners** are the actor and stalkers or traders (`InventoryOwner`, by server class). The actor always takes and uses
  its belt; a stalker carries only its section's `inv_max_weight` (else `[inventory]`'s `max_weight`) and refuses an
  outfit or PDA in its slots.
- **Taking** (`take`, `CInventory::Take` with no place given): an item goes to its slot when free and allowed, unless it
  goes to the ruck first (`default_to_ruck`), else the belt, else the ruck. The actor takes a slotted item in hand when
  none is. `move_to`, `drop_item` and `activate` follow `Slot`, `Belt`, `Ruck`, `DropItem` and `ActiveWeapon`; an item
  moves only to its own slot. An outfit the actor puts on moves to the ruck the helmet and backpack it has no room for
  (`CCustomOutfit::OnMoveToSlot`).
- **Configs:** `InventoryConfig` reads `[inventory]` (slots while `slot_persistent_N` and `slot_active_N` exist, as
  Anomaly builds them, and `max_weight`); `ItemConfigs` reads every section whose `class` is an inventory item's, by
  `CInventoryItem::Load` and the outfit's, backpack's, artefact's and ammo box's own keys.
- **Weight:** an ammo box weighs by the rounds left; the actor's outfit and backpack add to what it may carry in full
  and its belt artefacts by their condition (the registry's items table), a stalker's outfit by its own key.
- **Ammo for firearms** stays ammo-box items in the ruck: `xrf-game-weapons` counts and draws rounds from the owner's
  boxes of a section, and a weapon's magazine is the registry's weapon row, never an item.
- **The hand** (`activate`, `get_active_item`) is the inventory's; `xrf-game-weapons` follows it, hiding the old
  firearm before the new one shows.
- **Supplies** (`SupplyList`, `Inventory::supply`): what `CSE_ALifeObject::spawn_supplies` gives an owner from LTX
  text, a character's `<supplies>` or custom data. One random line of each `[spawn_loadout]`, `[spawn_loadout2]` and on
  while they exist, among lines whose `level=` names the level, a weapon bringing `count` boxes of its
  `ammo_class[ammo_type]`; then each `[spawn]` line, its count the first comma item and each one kept by its `prob=`.
  `[dont_spawn_character_supplies]` skips the character's list. Draws come from the caller's `SupplyRoll`.
- **Not modelled:** a slot blocked by an animation, the hand's change waiting for the old item to hide, a grenade slotted
  from the ruck on an empty hand, and items' alternative slots.

## Checks

Run `cargo test --locked -p xrf-game-inventory` from the repository root.

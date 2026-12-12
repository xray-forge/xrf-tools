# xrf-game-inventory

Inventories as monolith's `CInventory` keeps them, as rules over rows the game's world keeps: `InventoryStores` holds
every owner's places and is saved and digested with the world, `InventoryConfig` and `ItemConfigs` are read once into
the game's static data, and the crate keeps no state of its own. `Inventory` reads the three; `InventoryMut` changes
the stores at a tick, as a phase or a command lends them.

- **Who holds what** is the registry's parent relation; the inventory keeps only where each held item stands
  (`ItemPlace`: a slot, the belt or the ruck) and each owner's slot in hand. Every move hands its item over with the
  registry's `transfer`, so it goes online or offline with its new holder. Places live while their item is online:
  an owner taken offline loses its items' places, as monolith clears their client data, and `place_online` places
  them again when it comes back; an item taken or given to an offline owner stands nowhere until then.
- **Owners** are the actor and stalkers or traders (`InventoryOwner`, by server class). The actor always takes and uses
  its belt; a stalker carries only its section's `inv_max_weight` (else `[inventory]`'s `max_weight`) and refuses an
  outfit or PDA in its slots.
- **Taking** (`take`, `CInventory::Take` with no place given): an item goes to its slot when free and allowed, unless it
  goes to the ruck first (`default_to_ruck`), else the belt, else the ruck. The actor takes a slotted item in hand when
  none is. `move_to`, `drop_item` and `activate` follow `Slot`, `Belt`, `Ruck`, `DropItem` and `ActiveWeapon`; an item
  moves only to its own slot. An outfit the actor puts on moves to the ruck the helmet and backpack it has no room for
  (`CCustomOutfit::OnMoveToSlot`).
- **Commands** (`InventoryMut::apply`): the game's take, take from, put into, move, drop, activate, give, use, quick
  slot set and quick use, by raw ids; a use is only checked there and answered as an `ItemUseAsk`, which the game
  makes at its next tick. What a command reads beyond the rows comes as an `InventorySceneMut`: the registry, the
  hooks, and the world through `InventoryWorld`: an owner with an eye takes only within `PICKUP_REACH` (2 m,
  monolith's pickup ray), and a drop lands on the ground `DROP_AHEAD` (0.5 m) ahead of the eye along the level's plane,
  or at the feet of an owner without one, keeping the owner's place off the ground's map.
- **Searching** (`check_search`, `check_search_move`, `take_from`, `put_into`; `ActorInput.cpp`'s use and
  `CUIActorMenu`): every object is a holder alike to the registry, so `Take` names no holder and takes from wherever the
  item stands, the ground or another holder; what an owner may reach into is this rule. A living owner searches an
  inventory box not closed (the registry's box row) or a dead stalker or trader (`SearchedHolder`); a monster keeps no
  inventory, so its body is never searched. An owner with an eye searches within `SEARCH_REACH` (3 m between the two
  objects, `CheckDistance`). A moved item leaves its old place and hand and follows its new holder online or offline, as
  A-Life switches children with their parent; online, one taken out is placed as a take and one put in stands in a
  body's ruck or in no place in a box. A quest item, or a box whose `can_take` is off, takes nothing in. `check_search`
  is that rule alone, for what a search may offer; `check_search_move` adds the `inventory.search` guard, asked before
  each move, where scripts close a body (`deadbody_closed`). X-Ray's 3 s wait after a death is not kept.
- **Configs:** `InventoryConfig` reads `[inventory]` (slots while `slot_persistent_N` and `slot_active_N` exist, as
  Anomaly builds them, and `max_weight`); `ItemConfigs` reads every section whose `class` is an inventory item's, by
  `CInventoryItem::Load` and the outfit's, backpack's, artefact's and ammo box's own keys, with worn gear's
  `power_loss` (outfit, helmet, backpack), which stamina reads, and the `visual`. `ItemConfigs::fill_made` gives every
  item made in play (a give, a script's `create`) the rows its class's constructor would: new, in that visual, an ammo
  box full, a weapon empty; so it is drawn and stands solid like a spawned one.
- **Use** (`check_use`, `use_item`, `CInventory::Eat`): a living owner uses an eatable item it holds (`ItemUsage`, read
  for the `S_FOOD` classes: `max_uses`, else `eat_portions_num`, else one, 255 unlimited; `remove_after_use`;
  `use_sound`). Uses left are the item's condition by its uses, a part counting whole; each use takes one, and a spent
  item is released where its section removes it, else kept at no condition. The `inventory.use` guard (`InventoryHooks`)
  may refuse one before it is made, where monolith's `_G.CInventory__eat` hears of it after. The effects are the game's.
- **Quick slots** (`QuickSlots`, `g_quick_use_slots`): four per owner, numbered from 1 as `quick_use_1` to `4`, each
  naming an eatable section, not an item (`CUIActorMenu::ToQuickSlot`), so a slot outlives what it uses. A quick use
  takes the first item of the section with a use left on the belt, then in the ruck, never in a slot
  (`CInventory::GetAny`); `count_section` counts it over all the owner holds (`dwfGetSameItemCount`). Owner data, kept
  offline and forgotten when the owner is released.
- **Weight:** an ammo box weighs by the rounds left; the actor's outfit and backpack add to what it may carry in full
  and its belt artefacts by their condition (the registry's items table), a stalker's outfit by its own key.
- **Ammo for firearms** stays ammo-box items in the ruck: `xrf-game-weapons` counts and draws rounds from the owner's
  boxes of a section, and a weapon's magazine is the registry's weapon row, never an item.
- **The hand** (`activate`, `get_active_item`) is the inventory's; `xrf-game-weapons` follows it, hiding the old
  firearm before the new one shows.
- **Supplies** (`SupplyList`, `InventoryMut::supply`): what `CSE_ALifeObject::spawn_supplies` gives an owner from LTX
  text, a character's `<supplies>` or custom data. One random line of each `[spawn_loadout]`, `[spawn_loadout2]` and on
  while they exist, among lines whose `level=` names the level, a weapon bringing `count` boxes of its
  `ammo_class[ammo_type]`; then each `[spawn]` line, its count the first comma item and each one kept by its `prob=`.
  `[dont_spawn_character_supplies]` skips the character's list. Draws come from the caller's `SupplyRoll`.
- **Rounds** (`InventoryMut::give_rounds`): rounds of an ammo section given as xrf-engine's `spawnAmmoForObject` boxes
  them, full boxes of its `box_size` then one holding the rest.
- **Not modelled:** weight by uses left (`use_condition`, `empty_weight`), a slot blocked by an animation, the hand's
  change waiting for the old item to hide, a grenade slotted from the ruck on an empty hand, and items' alternative
  slots.

## Checks

Run `cargo test --locked -p xrf-game-inventory` from the repository root.

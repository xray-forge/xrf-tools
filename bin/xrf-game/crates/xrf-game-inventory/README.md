# xrf-game-inventory

Inventories as X-Ray's `CInventory` keeps them. The crate keeps no state: `InventoryStores` holds every owner's item
places and is saved with the world, and `InventoryConfig` and `ItemConfigs` are read once into the game's static data.
`Inventory` reads them; `InventoryMut` changes the stores during a tick.

## Holding items

- **Who holds what** is the object registry's parent relation. The inventory only keeps where each held item sits
  (`ItemPlace`: a slot, the belt or the ruck) and which slot each owner has in hand.
- Every move hands the item over with the registry's `transfer`, so it goes online or offline with its new holder.
- Places exist while the item is online. An owner going offline loses its items' places, as the engine clears their
  client data; `place_online` restores them when it returns.
- **Owners** are the actor, stalkers and traders. The actor always uses its belt. A stalker carries up to its
  section's `inv_max_weight` (else `[inventory]` `max_weight`) and never puts an outfit or PDA in its slots.

## Moving items

- **Taking** (`take`): an item goes to its slot when free and allowed, unless it prefers the ruck
  (`default_to_ruck`); else to the belt; else to the ruck. The actor takes a slotted item in hand if its hand is empty.
- `move_to`, `drop_item` and `activate` follow X-Ray's slot, belt, ruck, drop and active-weapon rules. An item moves
  only to its own slot.
- An outfit the actor puts on moves the helmet and backpack it has no room for into the ruck.

## Commands

`InventoryMut::apply` handles an `InventoryCommand` for a given owner. The command names the objects it moves by raw
id. Commands are take, take from, take all from, put into, move, drop, drop what is in hand, activate, use, set a quick
slot, and quick use. A give is a world command and goes through `InventoryMut::give`.

- A use is only checked here and answered as an `ItemUseAsk`; the game carries it out on its next tick.
- An owner with eyes takes only within `PICKUP_REACH` (2 m).
- A drop lands on the first solid face of the level under a point `DROP_AHEAD` (0.5 m) in front of the eye, or at the
  feet of an owner without eyes or against a nearer wall. Objects are not ground, so an item dropped over a crate lies
  inside it.
- The game rule refuses to drop a quest item (`Inventory::is_kept`), and refuses to drop the item in hand when it
  belongs to a persistent slot, as the X-Ray drop key does.
- The `inventory.drop` guard hook runs once per drop command and receives the rule's answer. The guard's answer wins,
  so a script may release a quest item or keep an ordinary one.
- `drop_item` handles a drop that is not an owner's command. It applies no rule and runs no guard.
- **Known limit:** an inventory window offers Drop by the game rule alone, because a guard runs only before its action.
  An item that only a script allows to drop can be dropped with the key or the command.

## Searching

Any object can hold items, so taking needs no named holder; the search rule decides what an owner may reach into.

- A living owner may search an inventory box that is not closed, or a dead stalker or trader. Monsters keep no
  inventory, so their bodies are never searched.
- An owner with eyes searches within `SEARCH_REACH` (3 m between the two objects).
- A moved item leaves its old place and follows its new holder online or offline. An item taken out is placed as a
  take; an item put in goes to a body's ruck, or to no place in a box.
- Quest items cannot be put in, and a box with `can_take` off accepts nothing.
- `check_search` applies the rule alone and decides what a search window may offer. `check_search_move` also runs the
  `inventory.search` guard hook once before a command moves anything, so scripts can close a body.
- Take all (`take_all_from`) takes what the holder holds at that tick, in registry order. This is the search window's
  list (`get_held_items`). An item the owner may not take stays, and the next one is tried. The command fails only when
  every item is refused, and reports the first refusal.

X-Ray's 3 s wait after a death is not kept.

## Using items

`check_use` and `use_item` let a living owner use an item it holds whose definition says how, `[item.<section>.usage]`:

- `uses` is how many a new item holds, one unless given, or `unlimited`. Uses left are the item's condition times its
  uses, a partial use counting as whole.
- Each use takes one, save where they are unlimited. A spent item is released, or kept at zero condition where
  `is_removed_when_spent` is false.
- The `inventory.use` guard hook can refuse a use before it happens. The game puts on the `effects` it names, in order,
  and plays its `sound`.

## Quick slots

Each owner has four quick slots, numbered 1 to 4 (`quick_use_1` to `quick_use_4`). A slot names an eatable section, not
an item, so it outlives the item it uses. A quick use takes the first item of that section with uses left from the
belt, then the ruck, never from a slot. `count_section` counts the section over everything the owner holds. Quick slots
are kept offline and forgotten when the owner is released.

## Weight

An ammo box weighs by the rounds left. The actor's outfit and backpack add to its carry limit in full, and its belt
artefacts by their condition. A stalker's outfit adds by its own key.

## Ammo and weapons

Ammo stays as ammo-box items in the ruck. A weapon's magazine lives in the registry's weapon row, never as an item.

[xrf-game-weapons](../xrf-game-weapons/README.md) does not depend on this crate. It reads and changes an inventory
through its `HolderInventory` trait, which the game implements with this crate's active item, `list` order, ammo
`box_size` and `give`. The weapons system counts and draws rounds from the listed boxes. It follows the hand and hides
the old firearm before showing the new one.

## Supplies

`InventoryMut::supply` gives an owner its supplies from LTX text (a character's `<supplies>` or custom data), as X-Ray's
`spawn_supplies` does:

- one random line from each of `[spawn_loadout]`, `[spawn_loadout2]` and so on, among lines whose `level=` matches the
  level. A weapon brings `count` boxes of its ammo type;
- then each `[spawn]` line: the first comma item is the count, and each item is kept by its `prob=` chance;
- `[dont_spawn_character_supplies]` skips the character's list.

`InventoryMut::give_rounds` gives rounds of an ammo section as full boxes of its `box_size`, plus one box with the rest.
Random draws come from the caller's `SupplyRoll`.

## Configs

- `InventoryConfig` reads `[inventory]`: the slots (while `slot_persistent_N` and `slot_active_N` exist) and
  `max_weight`.
- `ItemConfigs` reads every section whose class is an inventory item, including worn gear's `power_loss` (read by
  stamina) and the `visual`.
- `ItemConfigs::fill_made` gives an item made during play the rows its class would start with: new condition, its
  visual, a full ammo box or an empty weapon. It is then drawn and solid like a spawned item.

## Not modelled

Weight by uses left (`use_condition`, `empty_weight`), slots blocked by an animation, waiting for the old item to hide
before the hand changes, grenades slotted from the ruck on an empty hand, and alternative item slots.

## Checks

Run `cargo test --locked -p xrf-game-inventory` from the repository root.

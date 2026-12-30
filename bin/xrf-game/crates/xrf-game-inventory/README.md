# xrf-game-inventory

Inventories as X-Ray's `CInventory` keeps them. The crate keeps no state: `InventoryStores` holds every owner's item
places and is saved with the world, and `InventoryConfig` and `ItemDefinitions` are read once into the game's static
data. `Inventory` reads them; `InventoryMut` changes the stores during a tick.

## Holding items

- The object registry's parent relation says who holds an item. The inventory only keeps the place of each held item
  (`ItemPlace`: a slot, the belt or the ruck) and the slot each owner has in hand.
- A new holder gets the item through the registry's `transfer`, so it goes online or offline with its holder.
- Places exist while the item is online. An owner going offline loses its items' places, as the engine clears their
  client data; `place_online` restores them when it returns.
- **Owners** are the objects whose entity names an inventory (below). Nothing else holds items, but for inventory boxes.

## Creature inventories

A `[creature_inventory.<name>]` says how the objects of the entities naming it carry items, whatever they are:

```ini
[creature_inventory.stalker]
max_weight = 50
refused_slots = 7, 8

[entity.stalker]
creature = stalker
inventory = stalker
loadout = novice
```

- `is_weight_limited` refuses an item over the weight; without it the item is taken, and the load tires its owner.
- `has_belt` lets it use a belt, as X-Ray's actor does.
- `refused_slots` lists the slots it puts nothing in.
- `is_auto_wield` takes an item that goes to a slot in hand when the hand is empty.
- `slots` gives the places it has in each declared slot (below).

## Slots

A game declares its slots, so none is named in the code. A mod adds a place for a second knife or a wrist PDA with
definitions alone:

```ini
[equip_type.pistol]
[equip_type.rifle]
[equip_type.outfit]
[equip_type.helmet]
[equip_type.artefact]

[slot.sidearm]
order = 10
takes = pistol, rifle
fills_from = pistol
is_drawn = true

[slot.outfit]
order = 80
takes = outfit
fills_from = outfit
worn_share = full

[slot.helmet]
order = 90
takes = helmet
fills_from = helmet
worn_share = full

[slot.belt]
order = 120
takes = artefact
worn_share = condition

[creature_inventory.actor]
max_weight = 50
slots.sidearm = 1
slots.outfit = 1
slots.helmet = 1
slots.belt = 0

[item.wpn_pm]
equip_types = pistol

[item.stalker_outfit]
equip_types = outfit
grants.belt = 2
closes = helmet
```

- An **equip type** is a name. An item has some, and fits every slot that `takes` one of them. An item without any is
  kept in the pack.
- A taken item goes to the first slot by `order` that has room and `fills_from` one of its types, else to the pack.
- `slots.<slot>` says how many places a creature has. With 0 it has places only while a worn item `grants` some, and
  without the key it has no such slot, whatever it wears.
- `closes` lists the slots that take nothing while the item is worn.
- `worn_share` makes the slot's items worn: their modifiers count in full, or by the item's condition.
- A slot that takes nothing, or fills from a type it does not take, stops the start, as does any name that nothing
  declares. An item with a type that no slot takes gives a warning.

The console's `inventory slots` lists the slots of an owner.

**Known limit:** the rules below still go by numbered slots, from an item's `slot`, `is_belt`, `is_ruck_default` and
`gear`, a creature's `has_belt` and `refused_slots`, and the config's `[inventory]`. The game reads and checks the
declared slots, and nothing in play goes by them yet.

## Loadouts

A `[loadout.<name>]` is a set of items given together:

```ini
[loadout.novice]
items.pistol.item = wpn_pm
items.ammo = { item = ammo_9x18_fmj, count = 2 }
items.bread = { item = bread, chance = 0.5 }
```

- **From the definitions:** an object starts with the `loadout` its entity names, the player as any other.
- **As a game starts:** a new game may choose the player's (`LoadoutChoice`): a defined one by its name, or, from code,
  a list of items, as a character creation screen puts together. A recording keeps the choice. A loadout that cannot be
  given stops the start.
- **In play:** the action `give_loadout`, the console's `inventory loadout` and `GameWorldCommand::GiveLoadout` give one
  to any owner, beside what it holds or in place of it (`give_loadout`). Quest items stay.

## Moving items

- **Taking** (`take`): an item goes to its slot when free and allowed, unless it prefers the ruck (`is_ruck_default`);
  else to the belt; else to the ruck.
- `move_to`, `drop_item` and `activate` follow X-Ray's slot, belt, ruck, drop and active-weapon rules. An item moves
  only to its own slot.
- An outfit put on moves the helmet and backpack it has no room for into the ruck.

## Commands

`InventoryMut::apply` handles an `InventoryCommand` for a given owner. The command names the objects it moves by raw id.
It can take, take all, put, move, drop, drop the item in hand, activate a slot, use, set a quick slot and use a quick
slot. Giving an item is no inventory command and goes through `InventoryMut::give`.

- `Take` picks an item up from the ground, or takes it out of the box or body that holds it.
- A use is only checked here and returned as an `ItemUseAsk`. The game makes it at its next tick.
- An owner with eyes takes only within `PICKUP_REACH` (2 m).
- A drop lands on the first solid face of the level under a point `DROP_AHEAD` (0.5 m) in front of the eye, or at the
  feet of an owner without eyes or against a nearer wall. Objects are not ground, so an item dropped over a crate lies
  inside it.
- The game rule refuses to drop a quest item (`Inventory::is_kept`), and refuses to drop the item in hand when it
  belongs to a persistent slot, as the X-Ray drop key does.
- The `inventory.drop` guard hook runs once per drop command and receives the rule's answer. The guard's answer wins, so
  a script may release a quest item or keep an ordinary one.
- `drop_item` handles a drop that is not an owner's command. It applies no rule and runs no guard.
- **Known limit:** an inventory window offers Drop by the game rule alone, because a guard runs only before its action.
  An item that only a script allows to drop can be dropped with the key or the command.

## Searching

- A living owner may search an inventory box that is not closed, or a dead creature with an inventory.
- An owner with eyes searches within `SEARCH_REACH` (3 m between the two objects).
- A moved item leaves its old place and follows its new holder online or offline. An item taken out is placed as a take;
  an item put in goes to a body's ruck, or to no place in a box.
- Quest items cannot be put in, and a box with `can_take` off accepts nothing.
- `check_search` applies the rule alone and decides what a search window may offer. `check_search_move` also runs the
  `inventory.search` guard hook once before a command moves anything, so scripts can close a body.
- Take all (`take_all_from`) takes what the holder holds at that tick, in registry order. This is the search window's
  list (`get_held_items`). An item the owner may not take stays, and the next one is tried. The command fails only when
  every item is refused, and reports the first refusal.

X-Ray's 3 s wait after a death is not kept.

## Using items

`check_use` and `use_item` let a living owner use an item it holds. The item needs an `[item.<name>.usage]` definition:

- `uses` is how many a new item holds, one unless given, or `unlimited`. Uses left are the item's condition times its
  uses, a partial use counting as whole.
- Each use takes one, save where they are unlimited. A spent item is released, or kept at zero condition where
  `is_removed_when_spent` is false.
- The `inventory.use` guard hook can refuse a use before it happens. The game puts on the `effects` it names, in order,
  and plays its `sound`.

## Quick slots

Each owner has four quick slots, numbered 1 to 4 (`quick_use_1` to `quick_use_4`). A slot names the entity of an eatable
item, not one item, so it outlives the item it uses. A quick use takes the first item of that entity with uses left from
the belt, then the ruck, never from a slot. `count_items` counts the items of an entity over everything the owner holds.
Quick slots are kept offline and forgotten when the owner is released.

## Worn items

An item in the outfit, helmet or backpack slot, or on the belt, changes the attributes of whoever wears it:

```ini
[item.stalker_outfit]
type = outfit
slot = 7
gear.modifiers.1 = { attribute = carry_weight, magnitude = 10 }
```

- `list_worn` returns the worn items, each with the share of its modifiers that counts: all in a slot, and the item's
  condition on the belt.
- `Inventory` is an `AttributeSource`, so every system that reads an attribute through the game's sources counts them.
  Nothing is stored: an item taken off stops counting at the next read.
- Any creature with an inventory may wear items. An offline one wears nothing, as places are kept only online.

## Weight

An ammo box weighs by the rounds left. The limit is the `carry_weight` attribute: the inventory's `max_weight` is its
base, and worn items and effects add to it. `get_max_weight` leaves the effects out, which are not the inventory's.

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

`InventoryMut::give_rounds` gives rounds of an ammo's entity as full boxes of its `box_size`, plus one box with the
rest. Random draws come from the caller's `SupplyRoll`.

## Item definitions

`ItemDefinitions` reads every `[item.<name>]` of the definition files:

```ini
[item.stalker_outfit]
type = outfit
category = outfits_medium
name = stalker_outfit_name
visual = dynamics\outfit\stalker_outfit
weight = 5
cost = 5000
slot = 7
gear.belt_width = 2
picture.columns = 2
picture.rows = 3
picture.sheet.column = 33
picture.sheet.row = 0
```

- `type`, `weight` and `cost` are required, and `box_size` for ammo, which alone takes it. Systems choose their rules
  for an item by its `type`, one of the game's own, and an item that none of them treats in its own way is
  `miscellaneous`. A `firearm` needs a `[weapon.<name>]`.
- Slots count from 1. An item with no `slot` and no `is_belt` is kept in the ruck.
- `gear` is what worn gear and belt artefacts give, `picture` how screens draw it, an artefact in the light of its
  `light_color`. An item with no picture, or with `is_listed` off, is on no list of items.
- An object is an item when its entity names one, and several entities may name the same. The table is keyed by entity,
  as are loadouts, supplies and quick slots.
- The protection of an outfit or helmet is in its `[armor.<name>]` ([xrf-game-health](../xrf-game-health/README.md)).
- The ammo of a weapon is in its `[weapon.<name>]`. The game adds it by entity, for supplies.
- An item that no entity names gives a warning, as nothing in the game is made with it.
- `ItemDefinitions::fill_made` gives an item made during play the rows its type starts with: new condition, its visual,
  a full ammo box or an empty weapon. It is then drawn and solid like a spawned item.
- `ItemDefinitions::fill_placed` gives an item of a new game the same rows, with the values its `ItemPart` tells: its
  wear, the rounds left in an ammo box, or the magazine and addons of a weapon.

## Configs

`InventoryConfig` reads `[inventory]`: the slots (while `slot_persistent_N` and `slot_active_N` exist).

## Not modelled

Weight by uses left (`use_condition`, `empty_weight`), slots blocked by an animation, waiting for the old item to hide
before the hand changes, grenades slotted from the ruck on an empty hand, and alternative item slots.

## Checks

Run `cargo test --locked -p xrf-game-inventory` from the repository root.

# xrf-game-inventory

Inventories as X-Ray's `CInventory` keeps them. The crate keeps no state: `InventoryStores` holds every owner's item
places and is saved with the world, and `InventoryConfig` and `ItemDefinitions` are read once into the game's static
data. `Inventory` reads them; `InventoryMut` changes the stores during a tick.

## Holding items

- The object registry's parent relation says who holds an item. The inventory only keeps the place of each held item
  (`ItemPlace`: a slot or the pack) and the slot each owner has in hand.
- A new holder gets the item through the registry's `transfer`, so it goes online or offline with its holder.
- Places and the slot in hand are kept offline: an owner comes back with everything where it was, unlike in X-Ray,
  which places its items again. An item given to an offline owner has no place until `place_online` gives it one.
- **Owners** are the objects whose entity names an inventory (below). Inventory boxes hold items too, and so do items
  with room for others, as a bag.

## Reading contents

An item may hold items itself, as a bag does. The registry's relation nests, and creatures and items count the places in
their slots by one function (`count_places`). A reader names what it means by "has":

| Read                           | Returns                                                                         | Used for                                              |
| ------------------------------ | ------------------------------------------------------------------------------- | ----------------------------------------------------- |
| `iter_held`                    | what it holds itself: a bag, not what is in it                                  | placing items, a search, "take all"                   |
| `list_ready`                   | what it holds in a slot or the pack, and what is in their `is_quick_access` slots | ammunition, quick slots, the inventory window       |
| `list_worn`                    | what is in slots with a `worn_share`, its own and those of what it wears        | attributes, armor                                     |
| `ObjectRegistry::iter_carried` | everything, at any depth                                                        | weight, quest items, `item_count`, loot, body release |

- An owner may use, move, take or drop whatever it carries (`is_carrying`), in a bag or not.
- What carries a quest item is kept like one (`is_kept`).
- **`release_item`** releases an item alone: what it held goes to its holder's pack, into the box or bag that held it,
  or to the ground where it lay. A use, a replaced loadout and a death's loot release items this way.
  `ObjectRegistry::release` takes everything along, as for a body.

## Creature inventories

A `[creature_inventory.<name>]` says how the objects of the entities naming it carry items, whatever they are:

```ini
[creature_inventory.stalker]
max_weight = 50
slots.sidearm = 1

[entity.stalker]
creature = stalker
inventory = stalker
loadout = novice
```

- `is_weight_limited` refuses an item over the weight; without it the item is taken, and the load tires its owner.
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
- What a slot has no place for goes to the pack, the newest items first. It happens as soon as something worn is put on,
  taken off, dropped or gone. After a load by definitions with fewer places it happens at once, and to an offline
  creature as it comes online.
- `is_drawn` lets the hands take the slot's item. A slot knows no key: an
  [`input_action`](../xrf-game-state/README.md#input-actions) names the slots it draws. `is_kept_on_drop` keeps the item
  in hand when its owner drops it.
- `is_refilled` moves the next item up from the pack when its owner lets go of one in the slot: another of the same
  entity, else the first that fills the slot. It stays in hand if the one before was. An item moved to the pack by its
  owner is not replaced.
- `worn_share` makes the slot's items worn: their modifiers count in full, or by the item's condition. They count for
  what has the slot, a creature or an item.
- A slot that takes nothing, fills from a type it does not take, or is refilled from none stops the start, as does any
  name that nothing declares, a slot named `pack` or `none`, and an item that closes a slot it is worn in or grants
  places there. An item with a type that no slot takes gives a warning, and so does one with `gear`, `grants` or
  `closes` that no slot wears.

The console's `inventory slots` lists the slots of an owner or an item with the places it has now, and `inventory` with
the id of a bag lists what is in it.

## Items that hold items

An item has room for others by its definition alone, in slots of its own, in a container, or both:

```ini
[equip_type.medical]
[equip_type.armor_plate]

[slot.pouch]
order = 300
takes = medical
is_quick_access = true

[slot.plate_front]
order = 310
takes = armor_plate
worn_share = full

[item.field_bag]
equip_types = field_bag
slots.pouch = 4
container.max_weight = 15

[item.plate_carrier]
equip_types = outfit
slots.plate_front = 1
```

- **`slots`** gives the item places in declared slots, as a creature inventory does. Nothing adds to them, closes them
  or refills them.
- **`container`** lets anything lie loose in the item, up to `max_weight` with what that carries itself. What is in the
  item's slots does not count. An item without one takes only what its slots take.
- **`is_quick_access`** makes what is in such a slot as ready as in the pack: a weapon loads from a pouch. What is loose
  in a bag must be taken out first, but its owner may use it there.
- **Worn in a worn item:** a plate counts while its carrier is worn, with its armor, modifiers, `grants` and `closes`.
- **Putting an item in** (`put_into`) fills the first of the item's slots that `takes` it and has a place left, else it
  lies loose. It is refused when it is too heavy for the container, or for one that the container lies in.
- What carries an item that nobody may take (`can_take` off) is not taken either.
- Everything in the item stays where it is when the item is moved, dropped, taken or put away.
- A load by definitions that take a slot, a place or all room from an item leaves what was there in the item, until it
  is taken out.
- An item without a container puts what lies in none of its slots into one that takes it, as it comes online and after
  a load.

## Attachments

A scope, a silencer or a launcher is an item in a slot of a gun, as a plate is in a carrier. The gun has a place for a
sort of attachment, and never lists the items, so a mod's new scope fits every gun with that place by its equip type:

```ini
[equip_type.scope]

[slot.scope_mount]
order = 200
takes = scope
worn_share = full

[item.wpn_addon_scope]
type = attachment
visual = weapons\scope
equip_types = scope

[item.wpn_ak74]
type = firearm
hidden_nodes = wpn_launcher
slots.scope_mount = 1
mounts.1 = { slot = scope_mount, shown_nodes = [wpn_scope], hidden_nodes = [iron_sights] }
```

- **`mounts`** say how the model shows what is in a slot, for any item that holds others. Either the model has the part
  already, in `shown_nodes`, or the attachment's own model hangs at a `socket`, a named node. `hidden_nodes` go while
  the slot is filled. The world model and the first-person one use the same names, and a name that a model lacks does
  nothing.
- A `socket` that the model lacks leaves the attachment's model undrawn, with a warning in the log.
- **`hidden_nodes`** of the item itself are never shown. An attachment may have mounts of its own.
- **`loaded_nodes`** of a weapon are shown only with a round loaded, as the rocket in a launcher's tube is, and in the
  hands of who is loading it. `secondary_loaded_nodes` are the same of the second attack built into a weapon, and
  `loaded_nodes` of a mount of the launcher fitted there.
- **`Inventory::find_appearance`** makes the look of what is in the slots and loaded, whenever it is read:
  `ItemAppearance` is the hidden nodes and the attached models. Nothing of it is kept.
- **`picture_x`** and `picture_y` place the attachment's picture on the item's, in inventory cells.
- With a `worn_share` on its slot, an attachment's `gear.modifiers` change the gun, which wears it. What else it does is
  the [firearms'](../xrf-game-weapons/README.md#attachments) to say, for all of `list_fitted`: what is in the gun's
  slots and in theirs.
- An attachment is put on and taken off as any item is put in and taken out, and weighs where it is.

## Loadouts

A `[loadout.<name>]` is a set of items given together, and the `money` that comes with them:

```ini
[loadout.novice]
money = 2500
items.pistol.item = wpn_pm
items.ammo = { item = ammo_9x18_fmj, count = 2 }
items.bread = { item = bread, chance = 0.5 }
```

- **From the definitions:** an object starts with the `loadout` its entity names, the player as any other.
- **As a game starts:** a new game may choose the player's (`LoadoutChoice`): a defined one by its name, or, from code,
  a list of items, as a character creation screen puts together. A recording keeps the choice. A loadout that cannot be
  given stops the start.
- **In play:** the action `give_loadout` gives a defined one to any owner, beside what it holds or in place of it. A
  rule or the console's `action give_loadout` runs it. Quest items stay, one in a bag without the bag, and the
  money adds to what there is. A quest may name one in its `rewards`.

## Money

Whoever has an inventory can have money, a whole number kept beside it (`MoneyStore`). `give_money` adds to it, and
`take_money` takes the whole amount or refuses. Scripts have both as actions and read it as `money(actor)`. Nobody starts
with any but by a loadout, a box too, and nobody has more than 2147483647.

## Moving items

- **Taking** (`take`): an item goes to the first slot that fills from it and has room, else to the pack.
- **Moving** (`move_to`): to the pack, or to any slot that takes the item and has a place left. In a full slot of one
  place it swaps with the item there, which goes to the pack, so an outfit put on over another leaves on the belt what
  it has room for. A full slot of several places refuses. Taking an item never swaps.
- **The hand** (`activate`) holds a slot, and the item placed there first. It empties once the slot does. When the last
  item of the slot is used up (`use_up`), as a grenade is, the slot put away last comes back.
- **Equipping** (`equip`) takes an item in hand from wherever its owner has it. One in the pack goes to a slot first, a
  full one of one place by a swap. Creatures equip through their `CreatureRequests`; `is_auto_wield` is not needed.
- The rest of dropping and drawing follows X-Ray's rules.

## Commands

`InventoryMut::apply` handles an `InventoryCommand` for a given owner. The command names the objects it moves by raw id.
It can take, take all, put, move, drop, drop the item in hand, activate a slot, use, set a quick slot and use a quick
slot. Giving an item is no inventory command and goes through `InventoryMut::give`.

- `Take` picks an item up from the ground, or takes it out of the box, body or bag that holds it.
- A use is only checked here and returned as an `ItemUseRequest`. The game makes it at its next tick.
- An owner with eyes takes only within `PICKUP_REACH` (2 m).
- A drop leaves the item at the height of the hand, `DROP_AHEAD` (0.5 m) in front of the eye, or over the feet of an
  owner without eyes or against a nearer wall. The game then lets it
  [fall](../xrf-game-collision/README.md#falling-items).
- The game rule refuses to drop a quest item (`Inventory::is_kept`), and refuses to drop the item in hand when it
  belongs to a slot that `is_kept_on_drop`, as the X-Ray drop key does.
- The `inventory.drop` guard hook runs once per drop command and receives the rule's answer. The guard's answer wins, so
  a script may release a quest item or keep an ordinary one.
- `drop_item` handles a drop that is not an owner's command. It applies no rule and runs no guard.
- **Known limit:** an inventory window offers Drop by the game rule alone, because a guard runs only before its action.
  An item that only a script allows to drop can be dropped with the key or the command.

## Searching

- A living owner may search an inventory box that is not closed, or a dead creature with an inventory.
- It may also search an item that holds others (`SearchedHolder::Item`): one that it carries, that lies free, or that is
  in such a box or body. The box's rules hold for its bags: a closed one opens none, and one that accepts nothing
  accepts nothing in them.
- An owner with eyes searches within `SEARCH_REACH` (3 m between the owner and whatever carries the holder). What it
  carries itself is always within reach.
- A moved item leaves its old place and follows its new holder online or offline. An item taken out is placed as a take;
  an item put in goes to a body's pack, or to no place in a box.
- Quest items go only into what their owner carries, and a box with `can_take` off accepts nothing.
- `check_search` applies the rule alone and decides what a search window may offer. `check_search_move` also runs the
  `inventory.search` guard hook once before a command moves anything, so scripts can close a body. It is asked of the
  box or body that a bag is in, and not of what the owner carries itself.
- Take all (`take_all_from`) takes what the holder holds at that tick, in registry order. This is the search window's
  list (`iter_held`). An item the owner may not take stays, and the next one is tried. The command fails only when
  every item is refused, and reports the first refusal.

X-Ray's 3 s wait after a death is not kept.

## Using items

`check_use` and `use_item` let a living owner use an item it carries. The item needs an `[item.<name>.usage]`
definition:

- `uses` is how many a new item holds, one unless given, or `unlimited`. Uses left are the item's condition times its
  uses, a partial use counting as whole.
- Each use takes one, save where they are unlimited. A spent item is released, or kept at zero condition where
  `is_removed_when_spent` is false.
- The `inventory.use` guard hook can refuse a use before it happens. The game puts on the `effects` it names, in order,
  and plays its `sound`, a `sound` definition.

## Quick slots

Each owner has four quick slots, numbered 1 to 4 (`quick_use_1` to `quick_use_4`). A slot names the entity of an eatable
item, not one item, so it outlives the item it uses. A quick use takes the first item of that entity with uses left from
the slots whose items are not drawn, then the pack. `count_items` counts the items of an entity that the owner has
ready. Quick slots are forgotten when the owner is released.

## Worn items

An item in a slot with a `worn_share` changes the attributes of whoever wears it:

```ini
[item.stalker_outfit]
type = outfit
equip_types = outfit
gear.modifiers.1 = { attribute = carry_weight, magnitude = 10 }
```

- `list_worn` returns the worn items, each with the share of its modifiers that counts: all with `full`, and the
  item's condition with `condition`.
- `Inventory` is an `AttributeSource`, so every system that reads an attribute through the game's sources counts them.
  Nothing is stored: an item taken off stops counting at the next read.
- Any creature with an inventory may wear items, and an offline one keeps them on.

## Weight

An owner carries the weight of its items and of all that is in them. An ammo box weighs by the rounds left. The limit is
the `carry_weight` attribute: the inventory's `max_weight` is its base, and worn items and effects add to it.
`get_max_weight` leaves the effects out, which are not the inventory's.

## Ammo and weapons

Ammo stays as ammo-box items in the pack. A weapon's magazine lives in the registry's weapon row, never as an item.

[xrf-game-weapons](../xrf-game-weapons/README.md) does not depend on this crate. It reads and changes an inventory
through its `HolderInventory` trait, which the game implements with this crate's active item, `list_ready` order, ammo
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
equip_types = outfit
grants.belt = 2
picture.columns = 2
picture.rows = 3
picture.sheet.column = 33
picture.sheet.row = 0
```

- `type`, `weight` and `cost` are required, and `box_size` for ammo, which alone takes it. Systems choose their rules
  for an item by its `type`, one of the game's own, and an item that none of them treats in its own way is
  `miscellaneous`. A `firearm` needs a `[weapon.<name>]`.
- `gear` is what the item gives while worn, `picture` how screens draw it, an artefact in the light of its
  `light_color`. An item with no picture, or with `is_listed` off, is on no list of items.
- An object is an item when its entity names one, and several entities may name the same. The table is keyed by entity,
  as are loadouts, supplies and quick slots.
- The protection of an outfit or helmet is in its `[armor.<name>]` ([xrf-game-health](../xrf-game-health/README.md)).
- The ammo of a weapon is in its `[weapon.<name>]`. The game adds it by entity, for supplies.
- An item that no entity names gives a warning, as nothing in the game is made with it.
- `ItemDefinitions::fill_made` gives an item made during play the rows its type starts with: new condition, its visual,
  a full ammo box or an empty weapon. It is then drawn and solid like a spawned item.
- `ItemDefinitions::fill_placed` gives an item of a new game the same rows, with the values its `ItemPart` tells: its
  wear, the rounds left in an ammo box or a weapon's magazine, and what is `fitted` to it, created as items inside.

## Not modelled

Weight by uses left (`use_condition`, `empty_weight`), slots blocked by an animation, and waiting for the old item to
hide before the hand changes.

## Checks

Run `cargo test --locked -p xrf-game-inventory` from the repository root.

# xrf-game-objects

Game objects as X-Ray's object registry, kept in tables keyed by id and shared by all game systems. It is data, not a
system: the game state owns it and passes each system what it needs through the system's context, never through lookups.

## Ids and tables

- **`ObjectId`** is the key of every table: a 32-bit slot index and a 21-bit generation in 53 bits, so its raw number
  (`get_raw`, `of_raw`) fits a Lua number and JSON exactly. Ids sort by slot. The generation lets a freed slot be reused
  without old ids naming the new object.
- **`IdMap`** is a dense table by id. Lookups index directly and iteration runs in id order, the same every run, which
  deterministic steps need: no step iterates a hash map. Old ids find nothing.
- **`ObjectTable`** is a sparse table by id, public so system crates can own per-object state. Rows are kept in id
  order, so a walk costs the number of rows, not the registry's size. Lookups binary-search; inserts and removals shift
  later rows.
- **Stamps.** Each table keeps a `u64` stamp (`get_stamp`). Only its mutating methods advance it: every change, and
  every `&mut` returned by `get_mut` or `iter_mut`, whether or not it is written. A call that changes nothing leaves the
  stamp, such as a missed id, a walk that drops no row, or a move or teleport to the bit-identical position. An equal
  stamp means an unchanged table, so a subscribed model keys on it instead of comparing rows. Equality, saves and the
  digest ignore the stamp, and a table read from a save starts a new count.

## Records

- **`ObjectRecord`** is what every object has: entity, position and direction, game vertex, placement key, story id, and
  whether it may switch online or offline (as X-Ray's `can_switch_online` and `can_switch_offline` decide).
  `ObjectRecord::of_placement` copies it from the placement.
- **Concern tables** hold data only some objects have, beside the records rather than as record fields. `of_placements`
  makes records alone, and the caller sets the rows:

  | Table            | Holds                                                                                                    |
  | ---------------- | -------------------------------------------------------------------------------------------------------- |
  | `ObjectCreature` | Health.                                                                                                  |
  | `ObjectAmmo`     | Rounds left in an ammo box.                                                                              |
  | `ObjectItem`     | An inventory item's condition.                                                                           |
  | `ObjectWeapon`   | Rounds in the magazine, the loaded ammo type and the addon flags, kept offline. `create` makes it empty. |
  | `ObjectBox`      | Whether an inventory box is closed and whether it accepts items. Its contents are its children.          |
  | `ObjectTrader`   | Profile, specific character, rank, reputation and the infinite-ammo flag.                                |
  | `ObjectSchedule` | Whether A-Life may update the object offline, whether it controls it, and the last update tick.          |
  | `ObjectGroup`    | A squad's members (commander first) and its assigned smart terrain.                                      |
  | `ObjectMember`   | Each squad member's squad.                                                                               |
  | `ObjectOnline`   | Who is online, and since which tick.                                                                     |

- **`get_used_characters`** lists the specific characters handed out so far, in id order. A character stays used after
  its trader is released, as in X-Ray, and is freed only when the trader gets another.
- **`may_go_offline`** keeps dead creatures and empty boxes online. **`needs_update`** decides which offline objects
  A-Life updates; squad members never need it, since their squad is updated instead.
- **Relations** are indexed tables, not record fields: each object's level and each level's objects in id order
  (`get_level_objects`, `count_on_level`), and each object's holder and each holder's objects in insertion order
  (`get_parent`, `get_children`). Insertion order is saved, since id order would lose it. A held object may hold others:
  `iter_carried` lists them at any depth, and a transfer tells of each.

## Placements and names

An `ObjectId` names an object within one game. Two other names hold in every game of one world:

- **`PlacementKey`** is the key of a `Placement`, an object that a new game or the entry of its level places:
  `<level>.<name>`. It is spelled in lowercase with `_` for any character a definition's name may not hold. An object
  created during play has none.
- **`StoryId`** is the name that scripts and quests know one object by. It is no placement key: one text may be the key
  of one object and the story id of another.

`find_by_placement` and `find_by_story_id` look an object up. The registry keeps the index beside the records, drops an
object's names when it is released, and builds the index again from the records after a load, so a save holds each name
once. `Placements` refuses a second placement under a key or story id, and `create` an object whose names are taken.
`set_story_id` names an object that was made without a story id.

## Writing

Rows and relations change only through registry methods, which keep tables, indexes and counts consistent.

| Method                                    | Effect                                                                                        |
| ----------------------------------------- | --------------------------------------------------------------------------------------------- |
| `create`                                  | Adds an object during play: offline, unheld, no teleports.                                    |
| `create_level_object`                     | Adds an object placed for as long as its level is played.                                     |
| `release_level_objects`                   | Releases those objects, as their level is left.                                               |
| `insert`                                  | Puts an object at its own id, as spawns and saves do.                                         |
| `release`                                 | Removes an object and everything it holds, and returns an `ObjectRelease`.                    |
| `transfer`                                | Changes an object's holder. It switches online or offline with the new holder. Refuses loops. |
| `bring_online`, `take_offline`            | Switches an object with everything it holds, and a squad with its members.                    |
| `move_to`                                 | Moves an object along a path, so presentation may interpolate.                                |
| `teleport_to`                             | Places an object without a path for a `TeleportCause` and counts it as a snap or a cut.       |
| `set_name`, `set_creature`, `set_ammo`, … | Write the other tables.                                                                       |
| `form_group`, `join_group`                | Build squads. Joining leaves any previous squad.                                              |
| `assign_character`                        | Marks the picked character used and frees the old one.                                        |

- Records are read-only (`get_records`). Schedule rows can change in place (`get_schedules_mut`), since nothing indexes
  them.
- Each teleport has a cause, and the cause decides its kind (`TeleportCause::get_kind`): a pose or a recovery is a
  `Snap` under 10 m and a `Cut` from there on, a spawn and a level start are cuts, a drop is a snap. A snap stops
  smoothing; a cut also resets every cache. `get_teleports` returns the count and how many were cuts
  (`ObjectTeleports`), so any two readings show the strongest teleport between them. Both tables have rows only for
  teleported objects, and a save without the cuts reads as none.
- A squad stands where its first member does: writing the first member's place also writes the squad's position, facing
  and vertices, keeping the squad's own level. Joining, leaving and releasing write no place.

## Lifecycle

`release` names every registry table, so adding a table does not compile until its release is handled.

`create`, `release`, `bring_online` and `take_offline` record what they did in an `ObjectLifecycle`. The game state
takes it after each command and system step and passes it to the systems' stores (`Store::forget` in `xrf-game-world`).
They drop the rows of released objects and, where the store's policy says so, of objects taken offline. The lifecycle is
not saved.

`ObjectIds` reuses freed slots before new ones, lowest first, at the next generation, and retires exhausted slots. X-Ray
avoids reusing ids because its 16-bit ids have no generation, and still runs out. Created objects are named as X-Ray
names them: the entity and the slot, padded to four digits.

## Saves and digest

Records, tables and the registry are `StateSerialize` ([xrf-game-serialization](../xrf-game-serialization/README.md)),
derived or by hand. `IdMap` and `ObjectTable` write rows in id order, never their stamps, and refuse a save out of
order, so the same rows always digest the same. After reading, the registry rebuilds its indexes and reserves every
record's slot, so a save without an allocator never hands out a slot already in use.

A level is saved by its name. When the world graph changed since the save, `reconcile` gives each object on a changed
level the vertex nearest to it there, and none to an object whose level is gone.

## New game

`ObjectRegistry::of_placements` builds a new game's registry from the `Placements` of its world.

- Objects take slots from 0 in the order of their placements' keys, whatever order those were read in.
- The registry holds their records alone, and every object starts offline and held by nothing. `xrf-game-state`'s
  `GamePlacements` adds the rows of the concern tables.

## Checks

Run `cargo test --locked -p xrf-game-objects` from the repository root.

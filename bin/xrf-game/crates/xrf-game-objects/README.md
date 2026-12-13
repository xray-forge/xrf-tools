# xrf-game-objects

Game objects as X-Ray's object registry, kept in tables keyed by id. It is the one store all game systems share. It is
data, not a system: the game state owns it and lends each system what it needs through the system's context, never
through lookups.

The crate also holds the encoding every saved part of the state uses, for both saves and the replay digest.

## Ids and tables

- **`ObjectId`** is the key of every table: a 32-bit slot index and a 21-bit generation in 53 bits, so its raw number
  (`get_raw`, `of_raw`) fits a Lua number and JSON exactly. Ids sort by slot. The generation lets a freed slot be reused
  without old ids naming the new object.
- **`IdMap`** is a dense table by id. Lookups index directly and iteration runs in id order, the same every run, which
  deterministic steps need: no step iterates a hash map. Old ids find nothing.
- **`ObjectTable`** is a sparse table by id, public so system crates can own per-object state. Rows are kept in id
  order, so a walk costs the number of rows, not the registry's size. Lookups binary-search; inserts and removals shift
  later rows.

## Records

- **`ObjectRecord`** is what every object has: section, class, position and direction, game and level vertices, story
  and spawn ids, and whether it may switch online or offline (as X-Ray's `can_switch_online` and `can_switch_offline`
  decide). `ObjectRecord::of_spawn` reads it once from the spawn, so `xrf-spawn`'s packet types stay at that edge.
- **Concern tables** hold data only some objects have, beside the records rather than as record fields:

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
  (`get_parent`, `get_children`). Insertion order is saved, since id order would lose it.

## Writing

Rows and relations change only through registry methods, which keep tables, indexes and counts consistent.

| Method                                    | Effect                                                                                        |
| ----------------------------------------- | --------------------------------------------------------------------------------------------- |
| `create`                                  | Adds an object during play: offline, unheld, no teleports.                                    |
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
  `Snap` within 10 m and a `Cut` past it, a spawn and a level start are cuts, a drop is a snap. `get_teleports` answers
  the count and the cuts among it (`ObjectTeleports`), so two readings however far apart tell the strongest teleport
  between them. A snap stops smoothing; a cut also starts every cache over. Both tables have rows only for objects
  teleported, and a save without the cuts reads as none.
- A squad stands where its first member does: writing the first member's place also writes the squad's position,
  facing and vertices, keeping the squad's own level. Joining, leaving and releasing write no place.

## Lifecycle

`release` names every registry table, so adding a table does not compile until its release is handled.

`create`, `release`, `bring_online` and `take_offline` record what they did in an `ObjectLifecycle`. The game state
takes it after each command and system step and passes it on: tables kept outside the registry drop released rows with
`ObjectTable::forget`, and tables of online objects drop rows taken offline with `forget_offline`. The lifecycle is not
saved.

`ObjectIds` reuses freed slots before new ones, lowest first, at the next generation, and retires exhausted slots. X-Ray
avoids reusing ids because its 16-bit ids have no generation, and still runs out. Created objects are named as X-Ray
names them: the section and the slot, padded to four digits.

## Archive and digest

`Archived` writes a part of the state once for both its digest and its save, and reads a save back by name.
`#[derive(Archived)]` ([xrf-game-archive-derive](../xrf-game-archive-derive/README.md)) generates it from the type's
declaration, so a new field is saved and digested unless marked otherwise, and no digest is written by hand.

- **`DigestWriter`** feeds a 64-bit `StateHasher`, leaving out names and shape. Integers are little-endian, lengths are
  `u64`, floats are hashed by their bits (so `-0.0` and `0.0` differ and every NaN is one value), and enum variants use
  explicit numbers, never declaration order. Only ordered collections can be hashed. Any change to the encoding breaks
  kept recordings.
- **`FieldDigests`** keeps a digest per field path (`world.stores.movers.value.camera.position`), list items folded
  into their field's, so two states that digest apart tell which fields differ. It is slower than the digest and used
  only once a check has failed.
- **`StateEncoder`** writes a save: a name table, then each field under its name's index, framed by length, so a reader
  can skip what it does not know.
- **`StateReader`** reads a save strictly, refusing any difference (as tests do), or tolerantly, defaulting missing
  fields and skipping unknown ones with a `StateReadNote` each.
- References into game data are written by key through a `StateKeySpace`, never by index. Shared resources read from
  files, such as a body's hit boxes, are found again through `StateResources`.

`IdMap` and `ObjectTable` write rows in id order and refuse a save out of order, so the same rows always digest the
same. Classes are written by config name. After reading, the registry rebuilds its level index and reserves every
record's slot, so a save without an allocator never hands out a slot already in use.

## New game

`ObjectRegistry::of_spawn` builds a new game's registry from every readable object in `all.spawn`.

- Spawn packet ids are not object ids: X-Ray assigns ids while creating objects, and nearly every packet in
  `all.spawn` has the same placeholder. Objects therefore take slots from 0 in spawn order, each record keeps its
  `spawn_id`, and holders are resolved by spawn id afterwards. Whether X-Ray also uses spawn order is unverified;
  nothing saved depends on it yet.
- Concern tables are filled from the same packets, and every object starts offline.

## Checks

Run `cargo test --locked -p xrf-game-objects` from the repository root.

# xrf-game-objects

Game objects as X-Ray's object registry in id-keyed tables, the one store all game systems share. It is data, not a
system: the game state owns it and lends each system what it needs as context (`xrf-game-loop`'s
`LoopSystem::Context`), never through lookups.

## Ids and tables

- `ObjectId` is every table's opaque key: a 32-bit slot index and a 21-bit generation in 53 bits, so its raw number
  (`get_raw`, `of_raw`) fits a Lua number and JSON exactly. Ids order by slot. The generation lets freed slots be
  reused without stale ids naming the new object.
- `IdMap` is a dense table by id: lookups index directly and iteration runs in id order, the same every run, which
  deterministic steps need (no hash map is iterated in a step). Rows keep their ids, so stale ids find nothing.
- `ObjectTable` is a sparse table by id, public so system crates can own per-object state. Rows are kept in id order,
  so walks cost the row count regardless of registry size; lookups binary-search and inserts or removals shift later
  rows. The registry uses it for its sparse tables (online, teleports) and `IdMap` for dense ones.

## Records and tables

- `ObjectRecord` is what every object is: section, class, engine-space position and direction, game and level
  vertices, story and spawn ids, and `ObjectSwitching` (from class and flags, as X-Ray's `can_switch_online` and
  `can_switch_offline` decide). It is read once from the spawn (`ObjectRecord::of_spawn`), keeping `xrf-spawn`'s packet
  types at that edge.
- Data only some objects have lives in concern tables beside the records, never as record fields: creatures
  (`ObjectCreature`, health), ammo (`ObjectAmmo`, rounds), inventory items (`ObjectItem`, condition, a weapon's from
  its update packet over its spawn packet's), weapons (`ObjectWeapon`: rounds in the magazine, its one ammo type and
  the addon flags, kept offline as `CSE_ALifeItemWeapon` keeps them; `create` makes an empty one), inventory boxes
  (`ObjectBox`: whether it is closed and whether it takes items in, from `CSE_ALifeInventoryBox`; what it holds is
  its children), traders (`ObjectTrader`: profile, specific character, rank, reputation and the infinite-ammo flag of
  stalkers, traders and the actor, a packet's `trader_flags` bit or set for every new stalker), and the schedule
  (`ObjectSchedule`: what A-Life may update offline, whether it steers it, and the last update tick).
- `get_used_characters` lists the specific characters picks have handed out (A-Life's `CSpecificCharacterRegistry`) in
  id order. A character stays used when its trader is released, as in X-Ray, and is freed only when the trader gets
  another.
- `may_go_offline` reads these tables (dead creatures and empty boxes stay online), and so does `needs_update`, X-Ray's
  `need_update` for offline A-Life updates; squad members never need it, since their squad is updated instead.
- Relations are tables with indexes, never record fields: each object's level with each level's objects in id order
  (`get_level_objects`, `count_on_level`), and each object's holder with each holder's objects in insertion order
  (`get_parent`, `get_children`), an order kept whole as state, since id order would lose it. Squads use the groups table (`ObjectGroup`: members, commander first, and assigned smart terrain) and
  the members table (`ObjectMember`: each member's squad).
- The online table (`ObjectOnline`) records who is online since which tick. `bring_online` and `take_offline` switch
  an object with everything it holds and a squad with its members, as X-Ray's `add_online` and the group's
  `switch_online` do, and return the switched objects.

## Writing

Rows and relations change only through registry methods, which keep tables, indexes and counts consistent:

- `create` adds an object during play, offline, unheld and with zero teleports; `insert` puts one at its own id, as
  spawns and saves do.
- `release` removes an object and everything it holds: each leaves its holder and squad, a released squad's members
  leave it, and all their rows go. It returns an `ObjectRelease`.
- A holder changes only through `transfer`, as A-Life's ownership events: the object switches online or offline with
  its new holder, with what it holds, and one let go stays as it was; it refuses a loop. The raw link that leaves who
  is online alone, as a spawn's parents are read, is the registry's own, so no caller can skip the switch.
- `move_to` and `teleport_to` write an `ObjectPlace` (position, facing, level, vertices); `get_place` reads one for
  partial changes.
- `set_name`, `form_group`, `join_group` (leaving any previous squad), `set_schedule`, `set_creature`, `set_ammo`,
  `set_trader` (marking nothing used) and `assign_character` (marking the picked character used and freeing the old
  one) write the rest.
- Records are read-only (`get_records`); schedule row values may change in place (`get_schedules_mut`), since nothing
  indexes them.

`move_to` continues from the previous position, so presentation may interpolate, and counts nothing. `teleport_to`
places an object without a path, such as on spawn, pose or level start, and counts it (`get_teleports`); frames with
different counts tell presentation to snap. The count is sparse, with rows only for teleported objects, and created
objects start at zero. Both writes reindex the level only when it changes.

A squad stands where its first member does (X-Ray's `register_member`): a write of the first member's place writes the
squad's position, facing and vertices too, keeping the squad's own level, as a move or as a counted teleport like the
member's. Joining, leaving or a release writes no place; the squad follows its new first member at that member's next
write.

`release` names every registry table, so a new table does not build until its release is handled. `create`,
`release`, `bring_online` and `take_offline` log what they did in an `ObjectLifecycle`; the composing game state takes
it (`take_lifecycle`) after each command and system step and hands it on, and tables kept by id outside the registry
drop released rows with `ObjectTable::forget`, and tables of online objects alone those taken offline with
`forget_offline`. The lifecycle is left out of the digest, as it is taken where written.

`ObjectIds` reuses freed slots before new ones, lowest first, at the next generation, and retires exhausted slots.
X-Ray's `CID_Generator` prefers unused ids because its 16-bit ids have no generation, and still runs out.
`ObjectRecord::name_created` names created objects as X-Ray does: section and slot, padded to four digits.

## State digest

`StateDigest` feeds a `StateHasher` (64-bit, eight little-endian bytes a multiply) for the game's state digest; it lives here because every state
crate depends on this one. Encoding is fixed: little-endian integers and `u64` lengths, floats by bits (so `-0.0` and
`0.0` differ and every NaN is one value), length-prefixed text and sequences, tagged `Option`s and enums with explicit
tags, and only ordered collections. Every registry table and record destructures itself with each field named, so new
fields do not build until digested or excluded with a reason. `IdMap` and `ObjectTable` digest rows in id order, so
the same rows digest the same regardless of insertion order or empty slots. Classes are digested by config name
(`ClsId::get_class_name`).

## Archive

`Archived` writes a part of the state once for both its digest and its save, and reads a save back by name;
`#[derive(Archived)]` (`xrf-game-archive-derive`) generates it, and `StateDigest` too for a type without generics, from
the declaration. A `StateWriter` takes the writing: `DigestWriter` feeds the `StateHasher` bytes above, unchanged, and
`StateEncoder` writes a save, a name table and then each field under its name's index with its value framed by length,
so a reader skips what it does not know. `StateReader` reads one back strictly, refusing any difference, as tests do,
or tolerantly, defaulting a missing field and skipping an unknown one with a `StateReadNote` each. References into game
data are written by key through a `StateKeySpace` (`StateKeys`), never by index; shared resources read from files, as
a body's hitbox set, are found again through `StateResources`. The registry saves its tables, refuses a save without
records, and after a read rebuilds `on_level` from `levels` and reserves every record's slot in `ObjectIds`, so an
allocator a save lacks never hands out a standing object's slot. `IdMap` compares rows as its digest does, so empty slots a release leaves never make two
equal tables unequal.

## New game

`ObjectRegistry::of_spawn` builds a new game's registry from `xrf-spawn`'s `SpawnPlacedObjects`, every readable
object of `all.spawn`; level ids belong to the game graph (`xrf-game-graph`).

- Packet ids are not object ids: X-Ray assigns ids while creating objects (`xrServer::PerformIDgen`), and nearly every
  `all.spawn` packet carries the same placeholder. Objects therefore take slots from 0 in spawn order at generation 0,
  each record keeps its `spawn_id`, and holders are resolved by spawn id afterwards. Whether X-Ray uses spawn order is
  unverified; nothing saved depends on it yet.
- Concern tables are filled from the same packets (`NO_RANK` reads as none), and every object starts offline.

## Checks

Run `cargo test --locked -p xrf-game-objects` from the repository root.

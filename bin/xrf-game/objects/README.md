# xrf-game-objects

The game's objects: X-Ray's object registry as id-keyed tables, the one store the game's systems share. It is data,
not a system. The game's state owns it and hands each system what it reads or writes as that system's context
(`xrf-game-loop`'s `LoopSystem::Context`), never through a lookup.

- `ObjectId` is every table's key, opaque: a 32-bit slot index and a 21-bit generation, 53 bits of a `u64`, so its
  plain number (`get_raw`, read back by `of_raw`) crosses exactly into a Lua number and JSON. Ids order by slot. The
  generation lets a freed slot take another object without an id someone kept naming the newcomer.
- `IdMap` is a table by id: a dense vector over the slots, a lookup an index and iteration in id order, the same every
  run, as a step that must repeat needs (no hash map is iterated in a step). Each row keeps its id, so an id of a
  slot's earlier object finds nothing.
- `ObjectTable` is a sparse table by id, public so a system crate can own its per-object state: its rows alone, a
  vector kept in id order, so a walk visits as many rows as it holds whatever the registry's size, a lookup a binary
  search, an insert or a remove moving the rows after it. Each row keeps the whole id, so a stale id misses the slot's
  newcomer. The registry keeps its sparse tables in it (the online table, the teleports); its dense ones stay `IdMap`s.
- `ObjectRecord` is what every object is, whatever system moves it: section, class, position and direction in the
  engine's space, its game and level vertices, story and spawn ids, and how it switches (`ObjectSwitching`, from its
  class and flags as X-Ray's `can_switch_online` and `can_switch_offline` decide). The game's own type, read once from
  the spawn (`ObjectRecord::of_spawn`); `xrf-spawn`'s packet types stay at that edge.
- What only some objects have is a concern table beside the records, a row for each object it concerns, never a field
  on every record: the creatures (`ObjectCreature`, health), the ammo (`ObjectAmmo`, rounds), the traders
  (`ObjectTrader`, a stalker's, a trader's or the actor's profile, specific character, rank and reputation) and the
  schedule (`ObjectSchedule`, what A-Life may update offline: its kind, whether A-Life steers it, its last update's
  tick). Beside them, the specific characters picks have given out (`get_used_characters`, A-Life's
  `CSpecificCharacterRegistry`), ordered by id: a character stays given out when its trader is released, as X-Ray's
  does, and is freed only when its trader is given another.
  `may_go_offline` reads them (a dead creature or an empty box stays online), and so does `needs_update` (whether A-Life
  updates an object offline now, X-Ray's `need_update`; never a squad's member, which its squad is updated for).
- Relations are tables with their indexes, never record fields: the level each object stands on, with each level's
  objects in id order (`get_level_objects`, `count_on_level`), and what holds each object, with what each holds
  (`get_parent`, `get_children`). Squads: the groups table (`ObjectGroup`, a squad's members, the commander first, and
  its assigned smart terrain) and the members table (`ObjectMember`, the squad each member belongs to).
- The online table (`ObjectOnline`, who is online since which tick). `bring_online` and `take_offline` move an object
  with everything it holds and a squad with its members, as X-Ray's `add_online` moves children and a squad's
  `switch_online` its members, and answer the objects that switched.

## Writing it

Rows are added and taken, and relations changed, only through the registry's methods, which keep every table to the
objects that exist and every index and count in step: `create` (an object during a game, offline, held by nothing,
teleported no times), `insert` (an object at the id it holds, as the spawn's and a save's are), `release` (an object
with everything it holds: each leaves its holder and squad, a released squad's members leave it, every row goes; it
answers an `ObjectRelease`, what it let go), `set_parent` (refusing a loop), `move_to` and `teleport_to` (an
`ObjectPlace`: position, level, vertices; `get_place` reads one to change a part of), `set_name`, `form_group`,
`join_group` (out of the squad a member was in), `set_schedule`, `set_creature`, `set_ammo`, `set_trader` (a row as
the spawn or a section states it, counting nothing used) and `assign_character` (a picked character with its rank and
reputation, counted used, the one before freed). Records are read only (`get_records`); a value already in a row of
the schedule may be changed in place (`get_schedules_mut`), as nothing indexes or counts it.

A place is written as what it means. `move_to` moves an object on from where it stood, so presentation may draw it
anywhere on the way, and counts nothing. `teleport_to` puts it somewhere with no way between (a spawn, a pose, a
level's start) and counts it (`get_teleports`): two frames whose counts of an object differ say it was teleported
between them, to be drawn there at once. The count is a sparse table, a row only for an object teleported at least
once, so a move never touches it and the objects never teleported carry nothing; a created object starts at none,
since no earlier frame held it, and its first teleport counts one. Either write re-indexes the level only where it
changed.

`release` names every table of the registry, so one added does not build until its release is decided. A table kept
by id outside the registry is handed the `ObjectRelease` (`ObjectTable::forget`) by the state composing the game,
which names each of its own fields in turn; the answer is `#[must_use]`.

Ids go out as `ObjectIds` hands them: a freed slot before a new one, the lowest first, a generation on; a slot freed at
its last generation is retired. X-Ray's generator (`CID_Generator`) hands out never-used ids first because its
sixteen-bit ids carry no generation, and still runs out (`Not enough IDs`). `ObjectRecord::name_created` names a
created object as X-Ray does, its section and its slot padded to four digits.

## Digesting the state

`StateDigest` is how a part of the game's state feeds a `StateHasher` (64-bit FNV-1a over bytes) for the game's state
digest; it lives here as the lowest crate every state crate already depends on. Each kind of value is written one fixed
way: integers as little-endian bytes and lengths as a `u64`'s; floats by their bits, so `-0.0` and `0.0` digest apart
and every NaN as one; text and sequences as their length, then their bytes or items; an `Option` as a tag, then its
value; an enum as a tag its implementation writes out for each variant, never its declaration order. Only ordered
sets and maps are digested. Every table and record of the registry implements it by destructuring itself with each
field named, so a field added does not build until it is digested or left out with why; `IdMap` and `ObjectTable`
digest their rows in id order, so the same rows digest the same whatever order they came in or slots were left empty.
A record's class is digested by its configs name (`ClsId::get_class_name`).

## A new game

`ObjectRegistry::of_spawn` builds a new game's registry from `xrf-spawn`'s `SpawnPlacedObjects`: every readable object
of `all.spawn`; the levels a level id names are the game graph's (`xrf-game-graph`), which owns them. A spawn packet's
own id is not the object's: X-Ray hands ids out as a new game creates each object (`xrServer::PerformIDgen`), and
nearly every packet of `all.spawn` carries the same placeholder (Anomaly's 18,652 collapsed to 2 when keyed by it). So
objects take slots 0 on in the spawn's order, generation 0, each record keeps its `spawn_id`, and a holder is found by
spawn id once all are put. Whether X-Ray's order is the spawn's is not verified; nothing saved depends on it yet. A new
game fills the concern tables from the same packets (a trader's rank or reputation of `NO_RANK` reads as none); every
object starts offline.

## Checks

Run `cargo test --locked -p xrf-game-objects` from the repository root.

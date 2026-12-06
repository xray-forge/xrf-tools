# xrf-game-world

The game world: the state the game's steps read and write, reachable by one borrow, with typed per-object stores,
keyed random streams and one walk naming what saves and digests cover. Game crates under `bin/xrf-game` may depend on
it beside `xrf-game-loop` and `xrf-game-objects`.

## The world

`GameWorld` is a plain struct of public parts, as Bevy's `World` holds a game's state: the object registry
(`xrf-game-objects`), the player's id and the game's random streams. Per-object data joins it as stores grouped by
domain, each group a struct of `Store`s. The composing game state lends each system the parts its context names; no
part is looked up by type.

## Stores

`Store<T>` is one kind of per-object data, a component store as EnTT and Bevy keep one. Rows are dense by object slot,
so a lookup indexes directly and a walk runs in id order, the same every run. Each row keeps its object's full id, so a
stale id finds nothing, and the tick it last changed on:

- `insert` stamps the row at the tick it is given; `get_mut` and `iter_mut` lend rows as `RowMut`, which, like Bevy's
  `Mut`, stamps a row only when its value is borrowed mutably.
- `get_changed_tick` and `iter_changed_since` read the stamps.
- `forget` drops released objects' rows by the registry's `ObjectLifecycle`, `forget_offline` those taken offline for
  stores of online objects alone.

A store digests its row count, then each row with its id and change tick in id order, so stores with the same rows
digest alike whatever their empty slots.

## Random streams

Every draw of the game is keyed by `RandomKey`: its domain (a `RandomAddress::domain` hash naming the decision), the
object deciding, the tick and an ordinal, the object's stream number for that decision at that tick. The ordinal keys
Philox's second key word (`xrf-random`), so ordinal 0 is the stream a key without one had. `RandomStreams::get`
creates the stream at a whole key; `RandomStreams::next` numbers an object's streams within a tick from 0 in the order
that object asks, starting over at each tick. One object's draws therefore never shift another's, whatever order
systems, objects or later threads run in. The digest covers the seed; the ordinals count within one tick only.

## The state archive

`StateArchive` walks the game's state naming each part, as Unreal's `FArchive` serializes, checksums or counts through
one `Serialize`: `save` for a part saves and digests cover, `skip` with a `TransientKind` for one they leave out (static
data read from the tree or the level's files, the physics world, hook functions). Each walk destructures its struct
with every field named, so a new part does not build until listed one way or the other. `DigestArchive` digests the
saved parts in the walk's order, which is the state's digest; `FieldListArchive` lists every part, which tests compare
against the expected coverage. `GameWorld::archive` walks the world; the composing game state walks the world and
everything beside it.

## Checks

Run `cargo test --locked -p xrf-game-world` from the repository root.

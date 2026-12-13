# xrf-game-world

The game world: the state the game's steps read and write, reachable by one borrow, with typed per-object stores,
keyed random streams, archived whole for saves and the digest. Game crates under `bin/xrf-game` may depend on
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

## The archive

`GameWorld` derives `Archived` (`xrf-game-objects`), so its declaration is what a save keeps and the digest covers, in
its order: the registry, the player, the seed, then the stores. A store a save lacks reads as its default, empty, as one
a later build adds does; the registry, the player and the seed are required. The composing game state writes the world
beside the rest it saves, naming every part it leaves out.

## Checks

Run `cargo test --locked -p xrf-game-world` from the repository root.

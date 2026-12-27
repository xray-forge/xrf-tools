# xrf-game-world

The game world: all the state that the game's steps read and write, reachable through one borrow. It has typed
per-object stores and keyed random streams, and is serialized whole for saves and the replay digest. Game crates may
depend on it, as on `xrf-game-loop` and `xrf-game-objects`.

## The world

`GameWorld` is a plain struct of public parts: the object registry
([xrf-game-objects](../xrf-game-objects/README.md)), the player's id and the game's random streams. Per-object data
is in stores grouped by domain, each group a struct of `Store`s. The game state passes each system the parts it needs in
its context; nothing is looked up by type.

## Stores

`Store<T, L>` holds one kind of per-object data. Rows are indexed by object slot, so a lookup is direct and a walk runs
in id order, the same every run. A walk skips blocks of 64 slots without a row, so a store with few rows stays cheap on
a map with many objects. Each row has its object's full id, so a stale id finds nothing, and the tick of its last
change.

`L` is the store's `OfflinePolicy`: `Online` for state that only an online object has, and `Persistent` for state that
an object keeps offline. The policy belongs to the store, not the row type, so one row type can be in stores of both.

- `insert` stamps the row with the given tick. `get_mut` and `iter_mut` return rows as `RowMut`, which stamps a row
  only when its value is borrowed mutably. `get_mut_or_default` first inserts a default row for an object without one.
- `update_if_changed`, on the store or a row, runs a change on the value and stamps the row only when the value then
  differs from a copy taken before. Use it for a writer that runs every
  tick and usually leaves its row unchanged, such as a creature at full stamina, a mover standing still or an idle
  holder. Every other writer borrows the value mutably.
- `get_changed_tick` and `iter_changed_since` read the stamps.
- `forget` drops the rows of released objects and, in an `Online` store, those of objects taken offline.
  `extract_forgotten` removes the same rows and yields them as it is walked. Use it when an owner must undo what a row
  holds elsewhere, such as a mover's actor in the physics world. Like `extract_if`, a walk stopped early leaves the
  remaining rows in place.

A store digests its row count, then each row with its id and change tick in id order, so stores with the same rows
digest the same regardless of empty slots.

## Random streams

Every random draw in the game is keyed by a `RandomKey`:

- a domain, the hash of a name for the decision (`RandomAddress::domain`);
- the object deciding;
- the tick;
- an ordinal: the object's stream number for that decision in that tick.

`RandomStreams::get` creates the stream for a full key. `RandomStreams::next` numbers an object's streams within a tick
from 0, in the order that object asks, starting over each tick. One object's draws therefore never shift another's,
whatever order systems or objects run in. The ordinal is Philox's second key word (`xrf-random`), so ordinal 0 matches
a key without one. The digest covers only the seed, since ordinals count within one tick.

## Serialization

`GameWorld` derives `StateSerialize`, so a save and the digest hold its fields in declaration order: the registry, the
player, the seed, then the stores. A store missing from a save reads as empty, which also covers stores a later build
adds; the registry, player and seed are required. The game state writes the world beside the rest it saves.

## Checks

Run `cargo test --locked -p xrf-game-world` from the repository root.

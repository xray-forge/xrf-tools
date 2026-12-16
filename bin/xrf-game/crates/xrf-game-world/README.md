# xrf-game-world

The game world: all the state the game's steps read and write, reachable through one borrow. It holds typed per-object
stores and keyed random streams, and is archived whole for saves and the replay digest. Game crates may depend on it
alongside `xrf-game-loop` and `xrf-game-objects`.

## The world

`GameWorld` is a plain struct of public parts, like Bevy's `World`: the object registry
([xrf-game-objects](../xrf-game-objects/README.md)), the player's id and the game's random streams. Per-object data
joins it as stores grouped by domain, each group a struct of `Store`s. The game state lends each system the parts its
context names; nothing is looked up by type.

## Stores

`Store<T, L>` holds one kind of per-object data, like a component store in EnTT or Bevy. Rows are dense by object slot,
so a lookup indexes directly and a walk runs in id order, the same every run. Each row keeps its object's full id, so an
old id finds nothing, and the tick it last changed on. `L` is its `OfflinePolicy`, named in every declaration: `Online`
for state only an online object has, `Persistent` for state an object keeps offline. The policy belongs to the store,
not the row type, so one row type can serve a store of each.

- `insert` stamps the row with the given tick. `get_mut` and `iter_mut` lend rows as `RowMut`, which, like Bevy's
  `Mut`, stamps a row only when it is actually written. `get_mut_or_default` first inserts a default row where the
  object has none.
- `update_if_changed`, on the store or a lent row, is the opt-in compare-first write, as Bevy's `set_if_neq`: it runs a
  change on the value in place and stamps the row only when the value then differs from a copy taken before. It is for
  a writer that runs every tick and mostly leaves its row as it was (a creature standing at full stamina, a mover
  standing still, a holder idling); every other writer borrows the value mutably.
- `get_changed_tick` and `iter_changed_since` read the stamps.
- `forget` drops the rows of released objects and, in an `Online` store, those of objects taken offline.
  `extract_forgotten` removes the same rows and yields them as it is walked, for an owner that must undo what a row
  holds elsewhere, such as a mover's actor in the physics world. Like `extract_if`, a walk stopped early leaves the
  rest.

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

## The archive

`GameWorld` derives `Archived`, so its declaration defines what a save keeps and the digest covers, in order: the
registry, the player, the seed, then the stores. A store missing from a save reads as empty, which also covers stores a
later build adds; the registry, player and seed are required. The game state writes the world beside the rest it saves.

## Checks

Run `cargo test --locked -p xrf-game-world` from the repository root.

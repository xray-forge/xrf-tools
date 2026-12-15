# xrf-game-archive

The game state's archive, not X-Ray's `.db` archives that `xrf-archive` reads: one writing of each saved part of the
state serves both the replay digest and the save, and a save reads back by name. It names no game crate but its
derive, so any crate can archive its state through it alone.

## Archived

`Archived` writes a value once for both its digest and its save, and reads a save back by name. `#[derive(Archived)]`
([xrf-game-archive-derive](../xrf-game-archive-derive/README.md)), exported here beside the trait, generates it from
the type's declaration, so a new field is saved and digested unless marked otherwise, and no digest is written by hand.
A value writes into a `StateWriter`, once for each writing.

```rust,ignore
use xrf_game_archive::{Archived, StateHasher};

#[derive(Archived)]
struct Lamp {
  brightness: f32,
  is_on: bool,
}

let digest: u64 = StateHasher::hash_of(&Lamp { brightness: 0.5, is_on: true });
```

The crate archives these types it does not own, as the orphan rule requires:

| Types                                                         | Written as                                         |
| ------------------------------------------------------------- | -------------------------------------------------- |
| `u8` to `u64`, `i8` to `i64`, `usize`, `bool`, `f32`, `f64`   | The writer's number, length or flag                |
| `String`, `Arc<str>`                                          | Text                                               |
| `()`, `Duration`                                              | A struct: none, or `seconds` and `nanoseconds`     |
| `Option`, `Vec`, arrays, `BTreeSet`, `BTreeMap`               | A variant, or a sequence of items or entries       |
| `Vec3`, `Quat` (`xrf-math`'s glam)                            | Their components' array                            |
| `ClsId` (`xrf-spawn`)                                         | Its class name, as configs name it                 |

`StateHandle` is an engine object state holds by the engine's number: a save and the digest keep only whether one is
held, and a load reads a held one back unbound for the game to make again.

## Digest

- **`DigestWriter`** feeds a 64-bit `StateHasher`, leaving out names and shape. Integers are little-endian, lengths are
  `u64`, floats are hashed by their bits (so `-0.0` and `0.0` differ and every NaN is one value), and enum variants use
  explicit numbers, never declaration order. Only ordered collections can be hashed. Any change to the encoding breaks
  kept recordings.
- **`FieldDigests`** keeps a digest per field path (`world.stores.movers.value.camera.position`), list items folded
  into their field's, so two states that digest apart tell which fields differ, beside the whole digest of the same
  values. To the leaf it is slower than the digest and used only once a check has failed. `FieldDigests::at_depth`
  names paths of at most that many struct fields, a list's items and a variant's payload folded into the field holding
  them, so every state of a type names the same fields: what a recording keeps beside each digest.

## Saves

- **`StateEncoder`** writes a save: a name table, then each field under its name's index, framed by length, so a reader
  can skip what it does not know.
- **`StateReader`** reads a save strictly, refusing any difference (as tests do), or tolerantly, defaulting missing
  fields and skipping unknown ones with a `StateReadNote` each (`StateReadMode`).
- References into game data are written by key through a `StateKeySpace`, gathered in `StateKeys`, never by index.
  Shared resources read from files, such as a body's hit boxes, are found again through `StateResources`.

## Checks

Run `cargo test --locked -p xrf-game-archive` from the repository root.

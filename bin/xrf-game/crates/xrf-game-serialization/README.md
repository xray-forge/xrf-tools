# xrf-game-serialization

Writes game state through one implementation to two outputs: a replay digest and a save that reads back by field name.

It depends on no game crate other than its derive, so any crate can serialize its state through it alone. The trait is
not serde's `Serialize`: it also feeds the digest, which has no names, and reads a save made by an older build.

## Serialize a type

Implement `StateSerialize` with `#[derive(StateSerialize)]`, which this crate re-exports from
[xrf-game-serialization-derive](../xrf-game-serialization-derive/README.md). The derive generates the writing and the
reading from the declaration, so a new field is saved and digested unless an attribute marks it otherwise. A value
writes into a `StateWriter`, once for each output.

```rust
use xrf_game_serialization::{StateSerialize, StateHasher};

#[derive(StateSerialize)]
struct Lamp {
  brightness: f32,
  is_on: bool,
}

let digest: u64 = StateHasher::hash_of(&Lamp { brightness: 0.5, is_on: true });
assert_eq!(digest, StateHasher::hash_of(&Lamp { brightness: 0.5, is_on: true }));
```

The crate implements `StateSerialize` for these types it does not own:

| Types                                                       | Written as                                      |
| ----------------------------------------------------------- | ----------------------------------------------- |
| `u8` to `u64`, `i8` to `i64`, `usize`, `bool`, `f32`, `f64` | A number, a length or a flag                    |
| `String`, `Arc<str>`                                        | Text                                            |
| `()`, `Duration`                                            | A struct: empty, or `seconds` and `nanoseconds` |
| `Option`, `Vec`, arrays, `BTreeSet`, `BTreeMap`             | A variant, or a sequence of items or entries    |
| `Vec3`, `Quat` from `xrf-math`                              | Components in `x`, `y`, `z`, `w` order          |
| `ClsId` from `xrf-spawn`                                    | The class name as configs spell it              |
| `GameVertexId` from `xrf-spawn`                             | Its number                                      |
| `Uuid`                                                      | Hyphenated text                                 |

`StateHandle` holds an engine object by its engine number. The number has no meaning outside the running engine, so a
save and the digest keep only whether a handle is held. A load reads a held handle as `Unbound`, and the game must
create the object again.

## Digest

- `DigestWriter` feeds values in order into a 64-bit `StateHasher` and ignores names and shape. Integers are
  little-endian, lengths are `u64`, and floats hash by their bits, so `-0.0` and `0.0` differ and every NaN hashes as
  one value. Variants hash by their explicit `tag`, never their declaration order. Only ordered collections implement
  `StateSerialize`. Any change to this encoding invalidates recorded digests.
- `FieldDigests` keeps one digest per field path, such as `world.stores.movers`, beside the whole digest. When two
  states have different digests, it names the fields that differ. List, set and map items fold into their field. It is
  slower than the digest, so use it only after a digest check fails.
- `FieldDigests::at_depth` limits a path to that many struct field names and folds variant payloads into their field.
  Every state of a type then names the same fields in the same order, which is what a recording keeps beside each
  digest.

## Saves

- `StateEncoder` writes a name table, then each field after a header with its name index and framing, so a reader can
  skip an unknown one. Text, bytes, structs, sequences and variants also start with their byte length.
- `StateReader` reads a save in one of two `StateReadMode`s. `Strict` fails on any missing or unknown field, as tests
  read. `Tolerant` gives a missing field its default, skips an unknown one, and records a `StateReadNote` for each. It
  checks every length against the bytes left and refuses a damaged save.
- References into game data tables are saved by key through a `StateKeySpace`, collected in `StateKeys`, never by
  index. The digest takes a hash of the key's name, so adding entries to a table does not change existing digests. Each
  entry read from data has a fingerprint, so a load is told what changed since the save (`StateKeyChanges`).
- Shared resources loaded from files, such as a body model, are never saved. A load finds them again by key
  through `StateResources`.

## Checks

Run `cargo test --locked -p xrf-game-serialization` from the repository root.

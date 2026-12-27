# xrf-game-serialization-derive

Derives `xrf_game_serialization::StateSerialize` for a game state type. One declaration gives its digest, the writing of
its save and the reading back by name.

| Attribute                        | On      | Meaning                                                                      |
| -------------------------------- | ------- | ---------------------------------------------------------------------------- |
| none                             | field   | Saved by name and digested in declaration order                              |
| `#[state(transient = "why")]`    | field   | Neither saved nor digested; reads as its default                             |
| `#[state(derived = "why")]`      | field   | Digested but not saved; reads as its default, which the type's rebuild fills |
| `#[state(default = "path")]`     | field   | Function for the value of a field that a save lacks or that is never saved   |
| `#[state(required)]`             | field   | Refuses a save without the field, instead of using a default                 |
| `#[state(bytes)]`                | field   | A byte blob written whole; the digest takes its length, then its bytes       |
| `#[state(renamed_from = "old")]` | either  | Name in older saves, still read; repeatable                                  |
| `#[state(tag = N)]`              | variant | Required: the variant's number in the digest, independent of its order       |
| `#[state(rebuild = "method")]`   | struct  | Calls `Self::method(&mut value)` after reading, to rebuild derived fields    |

The generated code names every field, so a new one is saved unless an attribute says otherwise. A struct's fields must
be named; implement `StateSerialize` by hand for a tuple struct, such as an id over a number. A tuple variant saves its
fields in declaration order, without names, so changing them breaks older saves.

```rust,ignore
use xrf_game_serialization::StateSerialize;

#[derive(StateSerialize)]
#[state(rebuild = "rebuild_index")]
struct Holders {
  parents: Vec<u64>,
  #[state(derived = "made from `parents` after a load")]
  count: usize,
}

#[derive(StateSerialize)]
enum Stance {
  #[state(tag = 0)]
  Standing,
  #[state(tag = 1)]
  Crouching { is_low: bool },
}
```

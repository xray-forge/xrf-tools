# xrf-game-archive-derive

Derives `xrf_game_objects::Archived` for a game state type: one declaration gives its digest, its save writing and its
reading back by name, so the three never drift apart: `StateHasher::hash_of` digests any archived value through its
writing.

| Attribute                                     | On      | Meaning                                                                    |
| --------------------------------------------- | ------- | -------------------------------------------------------------------------- |
| none                                          | field   | Saved by name and digested in declaration order                            |
| `#[archived(transient = "why")]`              | field   | Neither saved nor digested; reads as its default                           |
| `#[archived(derived = "why")]`                | field   | Digested, never saved; reads as its default for the type's rebuild to fill |
| `#[archived(handle)]`                         | field   | An `Option` of an engine handle: digested as held or not, never saved      |
| `#[archived(default = "path")]`               | field   | What a field missing from a save, or never saved, reads as                 |
| `#[archived(required)]`                       | field   | A saved field a save must hold: no default stands for it                   |
| `#[archived(bytes)]`                          | field   | A byte blob written whole, its digest its length then its bytes            |
| `#[archived(renamed_from = "old")]`           | either  | A name older saves gave it, read as its own; repeatable                    |
| `#[archived(tag = N)]`                        | variant | Required: the variant's number in the digest, never its declaration order  |
| `#[archived(rebuild = "method")]`             | struct  | Calls `Self::method(&mut value)` after reading, to rebuild derived fields  |

A struct's fields are bound by name without `..` in the generated writing, so a new field is saved unless given another
kind. A struct's fields must be named; a tuple struct, such as an id over a number, writes itself by hand. A tuple
variant writes its fields in order inside the variant, so a save keeps them only as declared.

```rust,ignore
use xrf_game_objects::Archived;

#[derive(Archived)]
#[archived(rebuild = "rebuild_index")]
struct Holders {
  parents: Vec<u64>,
  #[archived(derived = "made from `parents` after a load")]
  count: usize,
}

#[derive(Archived)]
enum Stance {
  #[archived(tag = 0)]
  Standing,
  #[archived(tag = 1)]
  Crouching { is_low: bool },
}
```

# xrf-game-save

The game's save files: what a save says of itself, how its file is laid out, and the directory that keeps saves with a
backup of each. It holds the game's state as encoded bytes and knows nothing of what they mean;
[xrf-game-state](../xrf-game-state/README.md)'s save codec encodes the state with `GameState::write_saved` and reads
it back by name.

## The file

| Part      | Layout                                                                      |
| --------- | --------------------------------------------------------------------------- |
| Preamble  | 52 fixed bytes: the magic `XRFGS\r\n\x1a`, format, part lengths, two hashes |
| Header    | A [`SaveHeader`], archived by name                                          |
| Thumbnail | A PNG, uncompressed, or nothing                                             |
| Body      | The encoded state as one zstd frame carrying its size and checksum          |

- A list of saves reads the preamble, the header and the thumbnail ([`SaveSummary`]) and never decompresses a body.
- One hash covers the preamble, the header and the thumbnail, another the compressed body: damage is refused before
  anything is decoded. Declared lengths are bounded, the body's to 1 GiB once decompressed, and a body grows as it
  decompresses rather than being sized by its file, so neither a damaged nor a crafted file asks for a huge
  allocation.
- The preamble's format changes only when its own layout does. What the header and the body hold changes by name: a
  later build skips fields it no longer knows, gives missing ones their defaults and reads renamed ones by
  `#[archived(renamed_from = "old")]`. A part's version in the header ([`SavePart`]) is raised only where a field keeps
  its name and changes its meaning, which a migration converts once; the header lists the migrations applied.

## Origin and differences

[`SaveOrigin`] records the build, the spawn, the level with a fingerprint of its files, and every key of each key
space the body names game data by. [`SaveOrigin::compare`] lists what differs from the loading game's as
[`SaveDifference`]s, one warning line each; a save loads through them. The state digest at the snapshot is proven
again only when [`SaveOrigin::is_provable_by`] holds: the same clean build, spawn, level and keys.

## The directory

A save is named twice. Its [`SaveName`] is what the player typed: any line of text up to 64 characters, kept in the
header, and the same name whatever its case. Its [`SaveSlot`] names its file: lowercase ASCII letters, digits, `-` and
`_`, so every host keeps it as written and no two differ by case alone. [`SaveStore::find`] finds a save by its name,
else by its slot. [`SaveStore::find_slot`] gives a save the slot of the save it replaces under the same name, else a
slot made from the name (`Before the Bridge` is kept as `before_the_bridge`), numbered apart from those taken
(`before_the_bridge_2`). A save whose header names none is listed by its slot.

[`SaveStore`] keeps `<slot>.xrfgs` and, beside it, `<slot>.xrfgs.bak`, the save it replaced:

1. The new save is written and synced under a hidden sibling name.
2. The old backup is removed and the current save hard-linked as the new backup, or copied where links are refused.
3. One rename puts the new save in place, and the directory entry is synced.

At every instant the slot holds the old save or the new one. A save that does not read falls back to its backup, with
the reason in [`SaveRead::backup_reason`]; a deleted save does not come back from its backup.

[`QuickSaves`] rotates quick-saves over the slots `quicksave_1` to `quicksave_3`, named `Quick save 1` and on: a quick-save takes a missing one, else one that
does not read, else the oldest; a quick-load takes the newest by the header's wall-clock time. Both read only the
quick-saves' fronts, through [`SaveStore::read_listings`], however many other saves the directory holds.

```rust,no_run
use std::path::PathBuf;

use xrf_game_save::{QuickSaves, SaveCompression, SaveFile, SaveName, SaveSlot, SaveStore};

fn quick_save(store: &SaveStore, file: &mut SaveFile) -> xrf_error::XrfResult<PathBuf> {
  let quick: QuickSaves = QuickSaves::DEFAULT;
  let number: usize = quick.find_next(&store.read_listings(&quick.get_slots())?);

  file.header.name = SaveName::quick(number).to_string();
  store.write(&SaveSlot::quick(number), &file.encode(SaveCompression::DEFAULT)?)
}
```

## Compression

[`SaveCompression`] is a zstd level, 3 by default. A higher level makes a smaller file and takes longer to write, off the
loop's thread; reading takes about as long at any level.

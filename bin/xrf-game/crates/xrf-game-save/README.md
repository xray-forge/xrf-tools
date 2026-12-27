# xrf-game-save

The game's save files: their header and layout, and the directory that keeps saves with a backup of each. The state is
encoded bytes that this crate does not interpret. The save codec of [xrf-game-state](../xrf-game-state/README.md) encodes
it with `GameState::write_saved` and reads it back by name.

## The file

| Part      | Layout                                                                      |
| --------- | --------------------------------------------------------------------------- |
| Preamble  | 52 fixed bytes: the magic `XRFGS\r\n\x1a`, format, part lengths, two hashes |
| Header    | A [`SaveHeader`], archived by name                                          |
| Thumbnail | A PNG, uncompressed, or nothing                                             |
| Body      | The encoded state as one zstd frame with its size and checksum              |

- A list of saves reads the preamble, the header and the thumbnail ([`SaveSummary`]) and never decompresses a body.
- One hash covers the preamble, the header and the thumbnail, and another the compressed body, so damage is refused
  before anything is decoded. Declared lengths are limited: 16 MiB each for the header and the thumbnail, and 1 GiB for
  the decompressed body. The body's buffer grows while it decompresses, so a false length causes no huge allocation.
- The preamble's format number changes only with its own layout. The header and the body are read by name: a later build
  skips unknown fields, gives missing ones their defaults and reads renamed ones by
  `#[archived(renamed_from = "old")]`. Raise a part's version in the header ([`SavePart`]) only when a field keeps its
  name but changes its meaning. A migration then converts it once, and the header lists the migrations applied.

## Origin and differences

[`SaveOrigin`] records the build, the spawn with its GUID, the level with a fingerprint of its files, and every entry of
each table of game data the body refers to: its key and a fingerprint of what it said. [`SaveOrigin::compare`] lists the
differences from the loading game as [`SaveDifference`]s: keys that are gone, changed or added. Each becomes one warning
line, and the save still loads. [`SaveOrigin::list_changes`] gives the changed keys, which the game reconciles the state
with. The state digest of the snapshot is checked only when [`SaveOrigin::is_provable_by`] returns true: the same clean
build, spawn, level and entries.

## The directory

A save has two names:

- [`SaveName`] is the text the player typed: one line of up to 64 characters, kept in the header and compared without
  case.
- [`SaveSlot`] is the file name: lowercase ASCII letters, digits, `-` and `_`, so every file system accepts it and no two
  differ by case alone.

[`SaveStore::find`] finds a save by its name, or else by its slot. [`SaveStore::find_slot`] returns the slot of the save
with the same name, which is replaced. Otherwise it makes a slot from the name (`Before the Bridge` gives
`before_the_bridge`), with a number when it is taken (`before_the_bridge_2`). A save without a name is listed by its slot.

[`SaveStore`] keeps `<slot>.xrfgs` and, beside it, `<slot>.xrfgs.bak`, the save it replaced:

1. The new save is written and synced under a hidden sibling name.
2. The old backup is removed, and the current save is hard-linked as the new one, or copied on a file system without
   links.
3. One rename puts the new save in place, and the directory entry is synced.

The slot always holds the old save or the new one. A save that does not read falls back to its backup, with
the reason in [`SaveRead::backup_reason`]. Deleting a save deletes its backup too.

[`QuickSaves`] rotates quick-saves over the slots `quicksave_1` to `quicksave_3`, named `Quick save 1` and on. A
quick-save takes a missing slot, or else one that does not read, or else the oldest. It reads only the fronts of the
quick-saves, through [`SaveStore::read_listings`]. A quick-load reads the last save of any kind, through
[`SaveStore::find_last`].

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

[`SaveCompression`] is a zstd level, 3 by default. A higher level makes a smaller file and takes longer to write.
Reading takes about as long at any level.

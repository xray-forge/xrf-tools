# xray-archive

Reads, unpacks and writes the engine's archive volumes, `.db*` and `.xdb*`, one file at a time.
[xrf-archive](../xrf-archive/README.md) merges them into a set, beside our own `.xrfdb` volumes.

| Type                | Does                                                                   |
| ------------------- | ---------------------------------------------------------------------- |
| `DbVolume`          | Reads a volume's entry point and name table                            |
| `DbVolumeEntry`     | One row of the table; reads and unpacks its payload                    |
| `ArchiveMetadata`   | Reads the `[header]` text, and where its entry point mounts the volume |
| `DbVolumeWriter`    | Writes a volume                                                        |
| `ArchiveCompressor` | Compresses payloads for it with LZO1X                                  |

## Read a volume

```rust,no_run
use xray_archive::DbVolume;
use xrf_fs::File;

fn main() -> xrf_error::XrfResult {
  let volume = DbVolume::read_from_path("game/db/configs.db0")?;
  let file = File::open("game/db/configs.db0")?;

  for entry in &volume.entries {
    println!("{}: {} unpacked bytes", entry.name, entry.read_bytes(&file)?.len());
  }

  Ok(())
}
```

- Names are decoded from Windows-1251 and relative to the volume's entry point. One that ends in a separator is a
  directory. A table may repeat a name; the engine keeps the later row.
- A volume stores no coding: equal stored and unpacked sizes mean raw, otherwise LZO.
- A compressed name table without metadata is taken as enciphered, as in Shadow of Chornobyl. The worldwide and Russian
  keys are tried in the engine's order. An `.xdb` table is never enciphered.
- Opening checks chunk bounds, row sizes, and that each name fits the engine's 520-byte buffer with its terminator.
  `read_bytes` checks the unpacked size and CRC32.

## Metadata

`ArchiveMetadata::read_header` reads the metadata as the engine's INI loader does: it drops `;` and `//` comments and
all whitespace outside quotes, and ignores the case of section names. A metadata chunk without an `entry_point` fails
the read.

`resolve_mount_prefix` returns what the engine puts before every entry name under `$fs_root$`: the entry point without
its alias, or `gamedata\` for the `gamedata` literal and for a volume without metadata. The engine joins prefix and name
as they are, so an entry point of `$fs_root$\gamedata` registers `configs\system.ltx` at `gamedataconfigs\system.ltx`.

## Write a volume

`DbVolumeWriter` writes the optional `[header]` text as chunk 666, then the payloads, then the descriptor table. The
table is LZHUF-compressed when that is smaller, but only in a volume with a header, because `CLocatorAPI::LoadArchive`
treats a compressed table without one as enciphered.

```rust,no_run
use xray_archive::{ArchiveCompressor, DbPayload, DbPayloadLocation, DbVolumeWriter};
use xrf_hash::Crc32;

fn main() -> xrf_error::XrfResult {
  let contents: &[u8] = b"[section]\r\nvalue = 1\r\n";
  let stored: Vec<u8> = ArchiveCompressor::new().compress(contents);
  let mut writer: DbVolumeWriter =
    DbVolumeWriter::create("game/db/configs.db0", Some("[header]\r\nentry_point = gamedata\r\n"))?;

  writer.write_directory(r"configs\")?;

  let location: DbPayloadLocation = writer.write_entry(
    r"configs\system.ltx",
    &DbPayload {
      stored: &stored,
      size_real: contents.len() as u32,
      crc: Crc32::of(contents),
    },
  )?;

  writer.write_alias(r"configs\copy.ltx", &location)?;

  println!("{} bytes", writer.finish()?);

  Ok(())
}
```

- The caller decides which entries to compress. A reader tells LZO from raw by the sizes alone, so a compressed payload
  must be smaller than its contents.
- Offsets and sizes are 32-bit, so a payload that would end past 4 GiB of volume is refused.
- The engine does not mount a volume dropped before `finish`.
- The writer does not track names. The caller detects repeated names and shares equal contents through `write_alias`.
- To split a set by size, call `get_closed_size_with(name, payload)` before each write: it returns an upper bound on the
  volume size if finished right after that entry. `measure_rows` returns the bound for rows every volume repeats.
- `ArchiveCompressor` keeps its working tables between entries, so create one per worker.

## Checks

Run `cargo test --locked -p xray-archive` from the repository root.

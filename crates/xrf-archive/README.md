# xrf-archive

Opens X-Ray archive volumes, lists their entries, reads or copies their unpacked contents, and writes single volumes.
A **volume** is one file, such as `configs.db0` or `patch.xdb`. A **volume set** is a group of volumes merged into one
name table through `ArchiveProject`.

Volumes come in two formats, both read through the same calls:

| Format  | Extensions      | Read by                              | Payloads                                 |
| ------- | --------------- | ------------------------------------ | ---------------------------------------- |
| `Db`    | `.db*`, `.xdb*` | X-Ray engines and these tools        | LZO1X, each entry compressed whole       |
| `Xrfdb` | `.xrfdb*`       | These tools and the native game only | LZ4 blocks, each decompressed on its own |

Use [xrf-vfs](../xrf-vfs/README.md) to resolve assets across loose files and archives with installation-level
precedence. Use [xrf-archive-pack](../xrf-archive-pack/README.md) to pack a tree into a volume set or extract files and
directories to disk.

## Open a volume set and read a file

```rust,no_run
use xrf_archive::ArchiveProject;

fn main() -> xrf_error::XrfResult {
  let project = ArchiveProject::new("game/db")?;
  let bytes = project.read_file_bytes(r"configs\system.ltx")?;

  println!("{} volumes, {} entries", project.list_archives().len(), project.count_names());
  println!("Read {} unpacked bytes", bytes.len());

  Ok(())
}
```

Opening reads the volume headers and name tables. Payloads are read on demand, so a successful open does not prove that
every file can be decompressed.

| Method                                   | Input and discovery                                              |
| ---------------------------------------- | ---------------------------------------------------------------- |
| `ArchiveProject::new(path)`              | One file, or archive volumes recursively beneath a directory     |
| `ArchiveProject::new_shallow(path)`      | One file, or archive volumes directly inside a directory         |
| `ArchiveProject::discover_volumes(path)` | The paths `new` would open, in merge order, without reading them |

- Discovery finds extensions beginning with `db`, `xdb` or `xrfdb`, ignoring case, such as `.db0` and `.xrfdb0`. A file
  named directly is opened whatever its extension.
- The extension decides the format, and any other extension is read as `.db`. A file whose contents start as the other
  format is refused.
- Opening fails when no volume is found, a volume cannot be parsed, the set mixes both formats, or anything below the
  directory cannot be walked. `discover_volumes` may return an empty list.

### Names and precedence

Volumes merge in path order. When two volumes register the same entry, the later volume wins. A directory named
`patches` has no priority here; to apply the archive order of `fsgame.ltx`, open the installation through `xrf-vfs`.

An entry's `name` is where the engine registers it: its volume's entry point joined with its authored name. A name
depends only on its own volume, so it is the same in any set. `authored_name` keeps the name as the volume records it.

| Volume's `entry_point`         | Authored name                 | `name`                              |
| ------------------------------ | ----------------------------- | ----------------------------------- |
| `$fs_root$\gamedata\configs\`  | `common.ltx`                  | `configs\common.ltx`                |
| `$fs_root$\`                   | `gamedata\configs\system.ltx` | `configs\system.ltx`                |
| `$fs_root$\`                   | `bin\xrcore.dll`              | `$fs_root$\bin\xrcore.dll`          |
| `$fs_root$\levels\l01_escape\` | `level`                       | `$fs_root$\levels\l01_escape\level` |

Reads by name are exact: they do not fold case, replace separators, or add a volume's unpack root. Use a name from
`list_files()` when its spelling is unknown, and `xrf-vfs` for an engine path that needs normalization. Names of a `.db`
volume are decoded from Windows-1251; those of an `.xrfdb` volume are UTF-8.

## Inspect entries and volumes

| Method                   | Contents                                                                                |
| ------------------------ | --------------------------------------------------------------------------------------- |
| `list_files()`           | The merged name table in merge order, directories included                              |
| `find_file(name)`        | The winning row of a name                                                               |
| `list_shadowed()`        | File entries displaced by later rows, without directories                               |
| `list_entries()`         | Every row in merge order, displaced copies included; an index here is a row's position  |
| `get_entry(position)`    | The row at a position of `list_entries()`                                               |
| `list_archives()`        | Volume descriptors in merge order, with paths, timestamps, unpack roots and size totals |
| `list_shared_payloads()` | Groups of merged files that share one stored payload                                    |

- A position never changes for the life of the project, so an index over the set can keep positions instead of copies.
  Keep descriptors with their project: their volume index is a position in its `list_archives()`.
- `is_directory` tells directory rows from files. A directory name ends in a separator, and a zero-byte entry without
  one is an empty file. `count_names()` counts directories too.
- `coding` is `Raw`, `Lzo`, `Lz4`, or `Unknown`, which is listed but cannot be read. A `.db` volume stores no coding:
  equal stored and unpacked sizes mean raw, otherwise LZO.
- Size totals are sums per entry. They leave out headers and tables, and may count a shared payload several times, so
  they are not the size of the archive files.

An `ArchiveDescriptor` has two paths for its volume:

- `output_root_path` is the directory the volume unpacks under. It is the `[header] entry_point`, where a value starting
  with `$` loses everything up to its first `\`: `$fs_root$\gamedata\` becomes `gamedata\`. It is empty without a
  metadata chunk, and the mount prefix for an `.xrfdb` volume.
- `mount_prefix` is what the engine puts before every entry name under `$fs_root$`. It is `gamedata\` for the `gamedata`
  literal and for a volume without metadata. The engine joins prefix and name as they are, so an entry point of
  `$fs_root$\gamedata` registers `configs\system.ltx` at `gamedataconfigs\system.ltx`.

`ArchiveMetadata::read_header` reads the metadata as the engine's INI loader does: it drops `;` and `//` comments and
all whitespace outside quotes, and ignores the case of section names. A metadata chunk without an `entry_point` fails
the open.

## Read bytes or text

`read_file_bytes(name)` returns the whole unpacked payload without a size limit, so the caller decides what is safe to
hold in memory. `read_file_as_string(name, policy)` returns text decoded from Windows-1251, after checking the policy's
extensions and size limit. It does not detect UTF-8.

```rust,no_run
use xrf_archive::{ARCHIVE_READ_POLICY, ArchiveProject, ArchiveReadPolicy};

fn main() -> xrf_error::XrfResult {
  let project = ArchiveProject::new("game/db")?;
  let policy = ArchiveReadPolicy {
    maximum_text_size: 2 * 1024 * 1024,
    ..ARCHIVE_READ_POLICY
  };

  let text = project.read_file_as_string(r"configs\system.ltx", &policy)?;
  println!("{} ({} bytes)\n{}", text.name, text.size, text.content);

  Ok(())
}
```

`ARCHIVE_READ_POLICY` is the archive viewers' policy, with a text limit of 10 MiB, inclusive. Its texture, image, audio,
format-description and chunk-tree limits do not constrain byte reads; the caller must apply them.

## Reuse open volumes for multiple reads

For a batch, call `project.open_volumes()` once. It holds one file handle per volume until it is dropped. For a single
read, `read_file_bytes` and `project.open_volume_of(entry)` open only the entry's volume.

```rust,no_run
use xrf_archive::ArchiveProject;

fn main() -> xrf_error::XrfResult {
  let project = ArchiveProject::new("game/db")?;
  let volumes = project.open_volumes()?;

  for entry in project.list_files() {
    if entry.is_directory || entry.size_real > 1024 {
      continue;
    }

    let bytes = volumes.read_bytes(entry)?;
    println!("{}: {} unpacked bytes", entry.name, bytes.len());
  }

  Ok(())
}
```

| Method                             | Result                                                                    |
| ---------------------------------- | ------------------------------------------------------------------------- |
| `read_bytes(entry)`                | The unpacked contents; only LZO entries are checked against their CRC32   |
| `read_bytes_parallel(entry)`       | The same, decompressing a large LZ4 entry on the current Rayon pool       |
| `read_range(entry, start, target)` | `target` filled with the unpacked bytes from `start` on, without a CRC32  |
| `read_verified(entry)`             | The unpacked contents, checked against their CRC32 in every coding        |
| `write_verified(target, entry)`    | The unpacked contents copied into an open file, checked against the CRC32 |

- All of them also read an entry from `list_shadowed()`, when an older copy is needed.
- Do not call `read_bytes_parallel` while holding a lock that another job of the pool may wait for, or it can deadlock.
  The other methods run on the calling thread only.
- `write_verified` writes at the file's current position, which must be zero, and a failed copy can leave a partly
  written target.

## Write a `.db` volume

`DbVolumeWriter` writes the optional `[header]` text as chunk 666, then the payloads, then the descriptor table. The
table is LZHUF-compressed when that is smaller, but only in a volume with a header, because `CLocatorAPI::LoadArchive`
treats a compressed table without one as enciphered.

```rust,no_run
use xrf_archive::{ArchiveCompressor, ArchiveFileDescriptor, DbPayload, DbPayloadLocation, DbVolumeWriter};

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
      crc: ArchiveFileDescriptor::crc_of(contents),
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

## Write an `.xrfdb` volume

Encoding is separate from writing, so several threads can encode entries while one writes them, in any order.

```rust,no_run
use xrf_archive::{XrfdbEncoder, XrfdbPayload, XrfdbPayloadLocation, XrfdbVolumeWriter};

fn main() -> xrf_error::XrfResult {
  let mut encoder = XrfdbEncoder::new();
  let mut writer = XrfdbVolumeWriter::create("game/db/configs.xrfdb0", r"gamedata\")?;

  let payload: XrfdbPayload = encoder.encode(b"[header]".to_vec());
  let location: XrfdbPayloadLocation = writer.write_entry(r"configs\system.ltx", &payload)?;

  writer.write_alias(r"configs\copy.ltx", &location)?;
  writer.write_directory(r"configs\")?;

  println!("{} bytes", writer.finish()?);

  Ok(())
}
```

- `encode` stores LZ4 blocks when they take at most 0.875 of the contents' size, and raw bytes otherwise.
  `XrfdbPayload::new_raw` stores raw without trying, and `XrfdbEncoder::encode_parallel` compresses blocks on the Rayon
  pool, with the same lock rule as `read_bytes_parallel`.
- Get the mount prefix from an entry point with `ArchiveMetadata::resolve_mount_prefix`.
- A volume dropped before `finish` is refused when read.

For both formats:

- The writers do not track names. The caller detects repeated names and shares equal contents through `write_alias`.
- To split a set by size, call `get_closed_size_with(name, payload)` before each write: it returns an upper bound on the
  volume size if finished right after that entry. `measure_rows` returns the bound for rows every volume repeats.
- `ArchiveCompressor` and `XrfdbEncoder` keep their working tables between entries, so create one per worker.
- Other crates compress payloads and compute their CRC32 (`ArchiveFileDescriptor::crc_of`) through this crate, not
  through [xrf-lzo](../xrf-lzo/README.md) or [xrf-lz4](../xrf-lz4/README.md) directly.

## The `.xrfdb` layout

Numbers are little-endian. The file is a header, the mount prefix, the payloads back to back, and the file list, which
ends the file.

| Offset | Size | Header field                                                          |
| ------ | ---- | --------------------------------------------------------------------- |
| 0      | 8    | Magic, `XRFDB` and three zero bytes                                   |
| 8      | 4    | Version, 1; any other is refused                                      |
| 12     | 4    | Unpacked bytes a block holds, 1 to 16 MiB; written as 256 KiB         |
| 16     | 8    | Offset of the file list, 0 until the volume is finished               |
| 24     | 8    | Bytes the file list takes in the file                                 |
| 32     | 8    | Bytes the file list unpacks to; the same number when it is stored raw |
| 40     | 4    | CRC32 of the unpacked file list                                       |
| 44     | 4    | Bytes of the mount prefix                                             |
| 48     |      | Mount prefix, UTF-8: empty, or directories each closed by `\`         |

The file list is one LZ4 block, or raw where that does not shrink it. Unpacked it is a block table and the entries'
rows, which run to its end:

| Size        | Field                                                    |
| ----------- | -------------------------------------------------------- |
| 4           | Number of blocks in the volume                           |
| 4 per block | Bytes the block takes in the file                        |
| 1           | Row: coding, 0 raw or 1 LZ4                              |
| 4           | Row: CRC32 of the unpacked contents                      |
| 8           | Row: offset of the payload in the file                   |
| 8           | Row: bytes the payload takes in the file                 |
| 8           | Row: bytes it unpacks to                                 |
| 4           | Row: index of the entry's first block, 0 for a raw entry |
| 2           | Row: bytes of the name                                   |
|             | Row: name, UTF-8, separated by `\`                       |

- An LZ4 entry is cut into blocks of the volume's block size, the last one shorter. They lie back to back from its
  offset and follow each other in the block table. A block that takes as many bytes as it unpacks to is raw.
- Equal contents are stored once: several rows name one payload.
- A directory is a row whose name ends in a separator, with sizes of 0. A file with a size of 0 is empty.
- The sizes of all entries of a volume add up to at most 2^53 bytes, stored and unpacked alike.

## Validation and errors

- Opening a `.db` volume checks chunk bounds, descriptor row sizes, and that each entry name fits the engine's 520-byte
  buffer with its terminator.
- Opening an `.xrfdb` volume checks its file list's CRC32, and every offset, size and block against the file's length
  and each other.
- Reads and copies check that the stored bytes lie inside the volume, and that a payload decompresses to its recorded
  size.
- The crate checks archive structure only; the unpacked asset's own format crate interprets it.

## Checks

From the repository root:

```sh
cargo test --locked -p xrf-archive
cargo doc --locked -p xrf-archive --no-deps
```

# xrf-archive

Opens X-Ray archive volumes, lists their entries, reads or copies their unpacked contents, and writes single volumes.
A **volume** is one file,
such as `configs.db0` or `patch.xdb`. A **volume set** is a group of volumes merged into one name table through
`ArchiveProject`.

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

Opening reads the volume headers and name tables. File payloads are read on demand, so a successful open does not prove
that every file can be decompressed.

| Method                                   | Input and discovery                                              |
| ---------------------------------------- | ---------------------------------------------------------------- |
| `ArchiveProject::new(path)`              | One file, or archive volumes recursively beneath a directory     |
| `ArchiveProject::new_shallow(path)`      | One file, or archive volumes directly inside a directory         |
| `ArchiveProject::discover_volumes(path)` | The paths `new` would open, in merge order, without reading them |

Directory discovery recognizes extensions beginning with `db`, `xdb` or `xrfdb`, ignoring case, such as `.db0`, `.xdb1`
and `.xrfdb0`. A file named directly is opened as a volume whatever its extension. Opening fails when:

- no volume is found;
- a volume cannot be parsed or holds no file list;
- any entry below the directory cannot be walked, so an unreadable subdirectory is an error, not a silently smaller set.

Discovery alone may return an empty list.

The extension decides the format, which `ArchiveDescriptor::format` reports. Any other extension is read as `.db`.
Opening refuses a file whose contents start as the other format, and a set that mixes both formats; the error names one
volume of each. `ArchiveVolumeFormat::ensure_single` runs the mixed-set check for callers that open volumes one at a
time.

`project.get_root()` is the tightest path holding exactly these volumes: the volume itself when one file was named,
otherwise the volumes' common parent directory.

### Names and precedence

Volumes merge in path order. When two volumes mount the same entry at the same place, the later volume wins. A
directory named `patches` has no special priority here. To apply the archive-directory declaration order from
`fsgame.ltx`, open the installation through `xrf-vfs`.

An entry's `name` is where the engine registers it: its volume's entry point joined with its authored name. Below
gamedata, where nearly every entry registers, the name is the path from there, so `common.ltx` in a volume mounted at
`$fs_root$\gamedata\configs\` is `configs\common.ltx`. Elsewhere the name is the registered path behind `$fs_root$\`,
such as `$fs_root$\levels\l01_escape\level`. A name depends only on its own volume, so it is the same in any set.
`entry.authored_name` keeps the name as the volume records it.

A `.db` volume's names are decoded from Windows-1251, an `.xrfdb` one's are UTF-8. Reads by name use an exact lookup:
they do not fold case, replace separators, or add a volume's unpack root. Use a name from `project.list_files()` when
its spelling is unknown; use `xrf-vfs` when the input is an engine logical path that needs normalization and resolution.

## Inspect entries and volumes

The project holds every row of every volume once, in merge order (by volume, then by row), and answers for it through
these views:

| Method                | Contents                                                                                      |
| --------------------- | --------------------------------------------------------------------------------------------- |
| `list_files()`        | The merged name table, including file and directory entries, in merge order                   |
| `find_file(name)`     | The row the merged name table answers a name with                                             |
| `list_shadowed()`     | File entries displaced by later rows, in displacement order; directory entries are excluded   |
| `list_entries()`      | Every row in merge order, displaced copies included; an index here is the row's position      |
| `get_entry(position)` | The row at a position of `list_entries()`                                                     |
| `list_archives()`     | Volume descriptors in merge order, including paths, timestamps, unpack roots, and size totals |

A position never changes for the life of the project, so a consumer indexing the set another way (as `xrf-vfs` does by
engine path) keeps positions rather than copies of the descriptors. `ArchiveProject::from_volumes` merges volumes
already in memory exactly as opening them would, for tests and fixtures.

Each `ArchiveFileDescriptor` carries its name, stored and unpacked sizes, coding, CRC32, payload offset, and volume
index. `coding` is `Raw`, `Lzo`, `Lz4`, or `Unknown` for an unrecognized value. An `Unknown` entry is listed, and
reading it fails. A `.db` volume stores no coding: equal stored and unpacked sizes mean raw, otherwise LZO.
`project.get_volume_of(entry)` returns the corresponding `ArchiveDescriptor`. Keep descriptors with the project that
owns them: a volume index refers to a position in that project's `list_archives()`.

Use `entry.is_directory` to distinguish directory rows from files. Directory names end in a separator; a zero-byte entry
without one is an empty file. Thus `project.count_names()` counts entries, including directories.

Each volume records where it unpacks to:

- `ArchiveDescriptor::output_root_path` is the metadata's `[header] entry_point` without its leading alias: everything
  up to the first `\` is removed, whatever it spells, so `$fs_root$\gamedata\` becomes `gamedata\`. It is empty for a
  volume with no metadata chunk. For an `.xrfdb` volume it is the mount prefix. It is an unpack root, not a prefix to
  pass to `read_file_bytes`.
- `ArchiveDescriptor::mount_prefix` is the prefix the engine puts before every entry name under `$fs_root$`: the entry
  point as written, or `gamedata\` for the `gamedata` literal and volumes without metadata, which `output_root_path`
  cannot tell apart from `$fs_root$\`. An `.xrfdb` volume records the prefix itself. The engine concatenates prefix and
  name, so `$fs_root$\gamedata` without a trailing `\` registers `configs\system.ltx` at `gamedataconfigs\system.ltx`;
  the packer refuses such headers. `join_registered_path` returns an entry's registered path and `join_entry_name` its
  project name. For example, a volume mounted at `$fs_root$\` lists `gamedata\configs\system.ltx` as
  `configs\system.ltx` and `bin\xrcore.dll` as `$fs_root$\bin\xrcore.dll`.
- `ArchiveMetadata::read_header` reads the metadata as the engine's INI loader does: `;` and `//` comments outside
  quotes are dropped, a section name ends at its first `]` and ignores case, and a value loses all whitespace outside
  quotes. A metadata chunk without an `entry_point` fails the open.

### Understand size totals

`project.get_real_size()` sums unpacked sizes in the merged table, and `sum_compressed_size()` sums their stored sizes.
`get_real_size()` and `get_compressed_size()` on an `ArchiveDescriptor` report that volume's totals before merging
across volumes.

These are sums per entry. They exclude archive headers and tables, and shared payloads can be counted more than once.
They therefore do not report the physical size of the archive files or the number of distinct stored bytes.

`project.list_shared_payloads()` finds groups of two or more file entries with the same volume, offset, stored size,
unpacked size, and CRC. It excludes directories and shadowed entries. Groups are ordered by volume and offset, with
names sorted within each group. This identifies shared storage; it does not reveal which entry a packer wrote first.

## Read bytes or text

`read_file_bytes(name)` returns the complete unpacked payload as a `Vec<u8>`. It applies no preview size limit or
extension filter. A caller choosing this method must decide how large a file it is willing to hold in memory.

For display text, use `read_file_as_string(name, policy)`. It checks the policy before reading the payload and
returns `ArchiveReadResult` with the name, Windows-1251-decoded content, and unpacked byte size. It does not detect
UTF-8 or parse formats such as LTX or XML.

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

`ARCHIVE_READ_POLICY` is the archive viewers' policy; the frontend's generated bindings carry it as their preview rules.
Its text limit is 10 MiB, inclusive. Allowed extensions include LTX, XML, INI, JSON, scripts, and shader sources,
compared without case. `ArchiveReadPolicy::is_text_file` checks only the extension; `ensure_can_read_as_text` also
checks the unpacked size.

The policy also carries texture, image, audio, format-description, and chunk-tree preview limits for consumers. Those
fields do not automatically constrain byte reads or copies; consumers must apply the relevant limits themselves. See the
[policy and its limits and extensions](src/archive_read_policy.rs).

## Reuse open volumes for multiple reads

For a batch, call `project.open_volumes()` once. The returned `ArchiveOpenVolumes` borrows the project and holds one
file handle per volume until it is dropped. It fails before any read when a volume does not open. For a single read,
`read_file_bytes` and `project.open_volume_of(entry)` open only the entry's volume and keep nothing open between
calls.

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
| `read_bytes(entry)`                | The unpacked contents                                                     |
| `read_range(entry, start, target)` | `target` filled with the unpacked bytes from `start` on, without a CRC32  |
| `read_verified(entry)`             | The unpacked contents, checked against their CRC32 in every coding        |
| `write_verified(target, entry)`    | The unpacked contents copied into an open file, checked against the CRC32 |

A range of a raw entry reads only those bytes, and a range of an LZ4 entry reads only the blocks it covers. An LZO entry
is decompressed whole for any range.

These methods run on the calling thread only, so they are safe under a lock. `read_bytes_parallel(entry)` returns what
`read_bytes` does, but decompresses an LZ4 entry of 1 MiB or more on every worker of the Rayon pool it runs on. Called
outside a pool, it reads on the calling thread. While it waits, the calling thread runs other jobs from that pool. Do
not hold a lock that another job of the pool may wait for, including a `OnceLock` being initialized, or the call
deadlocks.

`volumes.read_bytes(entry)` can also read a descriptor from `project.list_shadowed()` when an older copy is needed.
`volumes.get_unpack_root_of(entry)` returns its volume's unpack root.

To copy one entry into an already opened file, use `volumes.write_verified(&mut target, entry)`. Position the target at
offset zero before calling: the method writes at its current cursor and sets its final length to the unpacked size.
Raw and LZ4 entries are copied through a bounded buffer; LZO entries are decompressed in memory before writing. This
method copies a payload out of an archive. Archive creation and extraction-path handling belong to `xrf-archive-pack`. A
failed copy can leave a partially written target.

This crate owns archive compression in both directions. Other crates use it instead of depending on
[xrf-lzo](../xrf-lzo/README.md) or [xrf-lz4](../xrf-lz4/README.md), or computing the checksum themselves.

- `ArchiveCompressor` compresses a payload for a `.db` volume.
- `XrfdbEncoder` encodes a payload for an `.xrfdb` volume.
- Both keep their working tables between entries: create one per packing worker.
- `ArchiveFileDescriptor::crc_of` returns the CRC32 a descriptor records.

## Write a `.db` volume

`DbVolumeWriter` writes a volume the engine reads, in this order:

1. Chunk 666 with the `[header]` text, when one is given.
2. The payloads.
3. The descriptor table. A volume with a header gets an LZHUF-compressed table when that is smaller. A volume without
   one keeps the table plain, because `CLocatorAPI::LoadArchive` treats a compressed table there as enciphered.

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
- Offsets and sizes are 32-bit: `write_entry` refuses a payload that would end past 4 GiB of volume.
- `get_closed_size_with`, `measure_rows` and `ROW_SIZE_MIN` bound the volume size, as described for `.xrfdb` below.
- A volume dropped before `finish` keeps a data chunk of size zero, which the engine does not mount.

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

- `encode` stores LZ4 blocks when they take at most 0.875 of the contents' size, and raw bytes otherwise. Each block
  that does not shrink is stored raw. `XrfdbPayload::new_raw` stores raw without trying.
- `XrfdbEncoder::encode_parallel` gives the same payload, compressing blocks on every worker of the Rayon pool. The
  lock rule of `read_bytes_parallel` applies.
- Get the mount prefix from an entry point with `ArchiveMetadata::resolve_mount_prefix`.
- The writer does not track names. The caller detects repeated names and shares equal contents through `write_alias`.
- To split a set by size, call `get_closed_size_with(name, payload)` before each write. It returns an upper bound on
  the volume size if the volume is finished right after that entry. `XrfdbVolumeWriter::measure_rows` returns the same
  bound for rows that every volume repeats, before any volume exists.
- A volume dropped before `finish` is refused when read.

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

- Header reads check chunk bounds, descriptor row sizes, and that each entry name fits the engine's 520-byte buffer
  with its terminator.
- Opening an `.xrfdb` volume checks its file list's CRC32, and every offset, size and block against the file's length
  and each other, before any of them is used.
- Payload reads and copies check that the stored byte range fits its volume, and that a payload decompresses to the
  size its volume records.
- `read_verified` and `write_verified` check the contents against the recorded CRC32, whatever the format and coding.
  `read_bytes` checks it for LZO entries alone.

Missing entry names, invalid volume indexes, out-of-bounds payloads, decompression failures, failed size or CRC checks,
and I/O failures return `XrfError`. The crate checks archive structure and payload decoding only; the unpacked asset's
own format crate interprets it.

## Checks

From the repository root:

```sh
cargo test --locked -p xrf-archive
cargo doc --locked -p xrf-archive --no-deps
```

Sources: the [project operations](src/archive_project.rs),
[payload reads and copies](src/payload/archive_open_volumes.rs), the
[`.db` writer](src/volume/writer/db_volume_writer.rs), the [`.xrfdb` reader](src/xrfdb/xrfdb_volume_reader.rs) and
[writer](src/xrfdb/xrfdb_volume_writer.rs), and
[public exports](src/lib.rs).

# xrf-archive

Opens X-Ray archive volumes, lists their entries, and reads or copies their unpacked contents. A **volume** is one file,
such as `configs.db0` or `patch.xdb`. A **volume set** is a group of volumes merged into one name table through
`ArchiveProject`.

Use [xrf-vfs](../xrf-vfs/README.md) to resolve assets across loose files and archives with installation-level
precedence. Use [xrf-archive-pack](../xrf-archive-pack/README.md) to create archives or extract files and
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

Directory discovery recognizes extensions beginning with `db` or `xdb`, ignoring case, including `.db0` and `.xdb1`. A
directly named file is opened as a volume regardless of its extension. Opening fails when no volume is found, a volume
cannot be parsed or holds no file-descriptor chunk, or any entry below the directory cannot be walked; an unreadable
subdirectory is an error rather than a set quietly missing its volumes. Discovery alone may return an empty list.

`project.get_root()` is the tightest path holding exactly these volumes: the volume itself when one file was named, otherwise
the volumes' common parent directory.

### Names and precedence

Volumes merge in path order. When two volumes mount the same entry at the same place, the later volume wins. A
directory named `patches` has no special priority here. To apply the archive-directory declaration order from
`fsgame.ltx`, open the installation through `xrf-vfs`.

An entry's `name` is where the engine registers it: its volume's entry point joined with its authored name. Below
gamedata, where nearly every entry registers, the name is the path from there, so `common.ltx` in a volume mounted at
`$fs_root$\gamedata\configs\` is `configs\common.ltx`. Elsewhere the name is the registered path behind `$fs_root$\`,
such as `$fs_root$\levels\l01_escape\level`. A name depends only on its own volume, so it is the same in any set.
`entry.authored_name` keeps the name as the volume records it.

Entry names are decoded from Windows-1251. Reads by name use an exact lookup: they do not fold case, replace
separators, or add a volume's unpack root. Use a name from `project.list_files()` when its spelling is unknown; use `xrf-vfs`
when the input is an engine logical path that needs normalization and resolution.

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

Each `ArchiveFileDescriptor` carries its name, stored and unpacked sizes, CRC32, payload offset, and volume index.
`project.get_volume_of(entry)` returns the corresponding `ArchiveDescriptor`. Keep descriptors with the project that
owns them: a volume index refers to a position in that project's `list_archives()`.

Use `entry.is_directory` to distinguish directory rows from files. Directory names end in a separator; a zero-byte entry
without one is an empty file. Thus `project.count_names()` counts entries, including directories.

Each volume records where it unpacks to:

- `ArchiveDescriptor::output_root_path` is the metadata's `[header] entry_point` without its leading alias: everything
  up to the first `\` is removed, whatever it spells, so `$fs_root$\gamedata\` becomes `gamedata\`. It is empty for a
  volume with no metadata chunk. It is an unpack root, not a prefix to pass to `read_file_bytes`.
- `ArchiveDescriptor::mount_prefix` is the prefix the engine puts before every entry name under `$fs_root$`: the entry
  point as written, or `gamedata\` for the `gamedata` literal and volumes without metadata, which `output_root_path`
  cannot tell apart from `$fs_root$\`. The engine concatenates prefix and name, so `$fs_root$\gamedata` without a
  trailing `\` registers `configs\system.ltx` at `gamedataconfigs\system.ltx`; the packer refuses such headers.
  `join_registered_path` returns an entry's registered path and `join_entry_name` its project name. For example, a
  volume mounted at `$fs_root$\` lists `gamedata\configs\system.ltx` as `configs\system.ltx` and `bin\xrcore.dll` as
  `$fs_root$\bin\xrcore.dll`.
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
file handle per volume until it is dropped, and fails before any read when a volume will not open. A single read needs
only the volume its entry sits in: `read_file_bytes` opens that one for each call, as `project.open_volume_of(entry)`
does for a descriptor in hand, and holds nothing open between calls.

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

`volumes.read_bytes(entry)` can also read a descriptor from `project.list_shadowed()` when an older copy is needed.
`volumes.get_unpack_root_of(entry)` returns its volume's unpack root.

To copy one entry into an already opened file, use `volumes.write_contents(&mut target, entry)`. Position the target at
offset zero before calling: the method writes at its current cursor and sets its final length to the unpacked size.
Stored entries are copied through a bounded buffer; compressed entries are decompressed in memory before writing. This
method copies a payload out of an archive. Archive creation and extraction-path handling belong to `xrf-archive-pack`. A
failed copy can leave a partially written target.

The volume format's codec lives here for both directions, so no other crate depends on [xrf-lzo](../xrf-lzo/README.md)
or computes the checksum itself: `ArchiveCompressor` compresses a payload as a volume stores it, keeping its working
tables between entries (one per packing worker), and `ArchiveFileDescriptor::crc_of` gives the CRC32 a descriptor
records.

## Validation and errors

- Header reads check chunk bounds, descriptor row sizes, and that each entry name fits the engine's 520-byte buffer
  with its terminator.
- Payload reads and copies check that the stored byte range fits its volume.
- When stored and unpacked sizes differ, the payload is LZO-decompressed and both the resulting size and CRC32 are
  checked. When they are equal, the payload is stored uncompressed and its CRC is not checked.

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
[payload reads and copies](src/payload/archive_open_volumes.rs), and [public exports](src/lib.rs).

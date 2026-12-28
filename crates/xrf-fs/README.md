# xrf-fs

Host filesystem access for XRF crates: opening files, safe paths for names taken from data, staged writes, and the files
a run writes and replaces.

Among XRF crates it depends only on `xrf-error` and `xrf-collections`, so any crate can use it. Engine logical paths and
mounted lookup are in [xrf-vfs](../xrf-vfs/README.md), and file extensions in
[xrf-extension](../xrf-extension/README.md). Everything is exported flat from the crate root, as `xrf_fs::StagedFile`.

## The standard library's calls

Crates import `std::fs` items from here, tests included: `xrf_fs::read_dir`, `xrf_fs::create_dir_all`, `xrf_fs::File`.
Most are plain re-exports from [lib.rs](src/lib.rs). An item that needs extra behaviour is replaced there, and callers
keep the same import.

- Prefer the crate's own calls. `read_file` and `open_file` name the file in their error, and `StagedFile` never leaves
  a half-written file. `read`, `File::open` and `write` do neither.
- Build scripts, `xrf-error` and `xrf-collections` use `std::fs` directly; this crate depends on the last two.

## Opening a file

`open_file(path, failure)` opens a file for reading, and `read_file(path, failure)` reads it whole. `failure` names the
kind of file and starts the error message:

> IO error: OGF file was not read: meshes/actor.ogf, error: No such file or directory (os error 2)

The error is `XrfError::Io` and keeps the `ErrorKind`, so a caller can tell `NotFound` from a permission failure.

`read_exact_at` reads at an offset whatever the file's cursor says, so one handle can serve several threads. Windows
moves the cursor and Unix does not, so never mix these reads with cursor reads on one handle.

## Host paths for names taken from data

A name read from file content (an archive entry, an XML sprite id, an LTX section) reaches the host filesystem only
through these types:

- `HostFileName::new(name, what)` is one path component.
- `HostRelativePath::new(name, what)` splits on either separator and drops empty components.
- `HostDestination::new(root, policy)` writes below a root. `create_directory` and `prepare_file` create directories;
  `resolve_file` only checks what exists, for a dry run or a writer that reads its target first.

Names keep the authored spelling, and the same ones are refused on every host, because a name harmless on Linux may not
be on Windows. `what` names the value in the error. Refused are:

- `.`, `..` and any colon: Linux reads `..\x` and `C:\x` as one ordinary name, which would escape on Windows;
- a name Windows reserves for a device, in any case and with any extension (`NUL`, `con.ltx`, `COM1` to `COM9`): a write
  goes to the device and is lost, or blocks;
- a name ending in a dot or a space: Windows drops it, so the file takes another name.

`HostLinkPolicy::Follow` (the default) writes through links, junctions and mod-manager overlays. `Refuse` is for an
untrusted destination: it refuses any link below the root, and on Windows any reparse point. The root itself is never
inspected.

```rust
use std::path::Path;

use xrf_fs::{HostFileName, HostRelativePath};

fn main() -> xrf_error::XrfResult {
  let sheet: HostRelativePath = HostRelativePath::new("ui\\ui_icons", "Sprite sheet")?;
  let sprite: HostFileName = HostFileName::new("ui_icon_PDA", "Sprite")?;

  assert_eq!(
    sheet.join(&sprite.with_extension("dds")).as_path(),
    Path::new("ui").join("ui_icons").join("ui_icon_PDA.dds")
  );
  assert!(HostRelativePath::new("..\\outside", "Entry").is_err());
  assert!(HostFileName::new("C:outside", "Sprite").is_err());
  assert!(HostFileName::new("nul.dds", "Sprite").is_err());

  Ok(())
}
```

Helpers for paths that already exist as host paths:

- `format_path`, `format_path_or` and `format_portable_path` render a path for people or for a `/`-separated report key.
  They are lossy, so never use the text as an address.
- `HostFileIdentity::is_same_file(left, right)` tells whether two paths reach one file. Use it, not a path comparison,
  to keep a write off its own input.
- `resolve_file_link` returns the file a write to a path reaches through links. A staged write replaces a link at its
  target, so stage for this path to write through the link.
- `resolve_absolute_path` resolves against the current directory lexically, without touching the filesystem.

## Files read by their path

A reader that looks files up by name, such as a level compile looking for each texture's `.thm`, takes a `FileSource`.
`DirectorySource` searches directories in order. Implement the trait over another tree to record every file read.

## Publish a file

```rust,no_run
use std::path::Path;

use xrf_fs::StagedFile;

fn main() -> std::io::Result<()> {
  StagedFile::write_creating_directories(Path::new("output/report.txt"), b"Verification completed\n")
}
```

A staged write leaves the destination holding either the previous file or the new one:

1. It creates a hidden sibling (`.<name>.xrf-tmp-<pid>-<n>`), writes it, and calls `sync_all`.
2. It renames the sibling over the destination.
3. It syncs the parent directory, best effort.

A replacement keeps the old file's permissions, and a failed write removes the sibling. An existing file is always
replaced, so the caller enforces any overwrite policy. A walk can skip leftovers of killed runs with
`StagedFile::is_sibling`.

### Many files in one run

A `StagedBatch` stages files from any number of workers and publishes them together:

```rust,no_run
use std::path::Path;

use xrf_fs::StagedBatch;

fn main() -> std::io::Result<()> {
  let batch: StagedBatch = StagedBatch::default();

  batch.stage(Path::new("output/first.txt"), b"1\n")?;
  batch.stage(Path::new("output/second.txt"), b"2\n")?;

  batch.publish()
}
```

- No target changes before `publish`; a batch dropped before it removes what it staged.
- Replaced files are durable before the first one is renamed. On macOS the drive is flushed once for all of them, where
  a sync apiece takes about 3 to 5 ms; other platforms still sync each.
- A new file is not synced, so a power loss soon after can leave it incomplete.
- A refused rename leaves the files before it replaced and the rest as they were. To put all back, commit through
  [xrf-vfs](../xrf-vfs/README.md).

A command that fills a directory opens a `StagedTree` on its `HostDestination`, writes each file with `write_file`, and
publishes once. An empty destination is staged as one hidden directory, and publishing refuses to replace a file that
appeared there since. Any other destination goes through a `StagedBatch`, which takes about 3 times as long over many
small files.

To publish several files yourself, stage each with `StagedFile::stage`, naming its sibling with
`StagedFile::name_sibling`, then call `publish` on each.

### Testing failures

The `staging-faults` feature, for a dependent crate's tests only, exposes `StagingFaults`. It makes the next staged
write, or a publish after `n` successes, fail on the current thread.

## The directory a packed file unpacks into

`UnpackedDirectory` holds such a directory's files in memory, by lowercase name, so a format's crate converts without
touching the disk. `read_from_path` and `write_to_path` move it from and to disk; two files whose names differ only in
case are refused.

## The files a run writes

`WrittenFiles::new(directory)` lists what a run writes there: files by name (`with_file`, `with_files`) and families by
name prefix (`with_family`, as a compile owns every `lmap#` page). Names compare without case.

- `ensure_free(is_forced)` refuses before any work, unless forced, when one of them is already there.
- `remove_stale` removes, after a forced run, the files of an earlier larger output that this run no longer wrote.
- `new_replace_refusal` gives the same refusal for outputs that span several directories.

### Generated pages

`GeneratedFiles::new(header, files)` is an output generated as a whole, such as a command reference. Its pages start
with `header`, by which a later run knows its own.

- `write` replaces the files and removes the pages the command no longer generates, with a directory that leaves empty.
  Unless forced, it refuses a directory with pages the command did not generate, before changing anything.
- A directory inside the output that has directories of its own is another output, and is left alone.
- `list_drift` names the missing, outdated and unexpected pages, for a check that a committed output is current.
- A file without the header, such as a template people copy, is always replaced and never removed.

## Checks

Run `cargo test --locked -p xrf-fs` from the repository root.

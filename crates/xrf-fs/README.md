# xrf-fs

The host filesystem as XRF crates touch it:

- files opened, or read whole, by a path;
- reads at an offset;
- safe host paths for names taken from data;
- files read by their path below a root;
- staged file publication;
- the directory a packed file unpacks into;
- the files a run writes, and the rule for replacing them.

It depends only on `xrf-error` and `xrf-collections` among XRF crates, so any crate can use it. Engine logical paths
and mounted lookup are [xrf-vfs](../xrf-vfs/README.md)'s; file extensions are
[xrf-extension](../xrf-extension/README.md)'s.

Everything is exported flat from the crate root (`xrf_fs::StagedFile`, `xrf_fs::HostDestination`). The sources are
grouped like the sections below: `access/`, `binary/`, `host_path/`, `source/`, `staging/`, `unpacked/` and `written/`.

## The standard library's calls

Crates import `std::fs` items from here, tests included: `xrf_fs::read_dir`, `xrf_fs::create_dir_all`, `xrf_fs::File`.
Most are plain re-exports from [lib.rs](src/lib.rs). An item that needs extra behaviour is replaced there, and callers
keep the same import.

- Prefer the crate's own calls. `read_file` and `open_file` name the file in their error, and `StagedFile` never leaves
  a half-written file. `read`, `File::open` and `write` do neither.
- Build scripts, `xrf-error` and `xrf-collections` use `std::fs` directly; this crate depends on the last two.

## Opening a file

`open_file(path, failure)` opens a file for reading, and `read_file(path, failure)` reads it whole. `failure` names the
kind of file and starts the error message, followed by the path and the system's reason:

> IO error: OGF file was not read: meshes/actor.ogf, error: No such file or directory (os error 2)

The error is `XrfError::Io` and keeps the `ErrorKind`, so a caller can tell `NotFound` from a permission failure. Every
format crate's `read_from_path` opens files through these functions.

## Reading at an offset

`read_exact_at` reads at an offset whatever the file's cursor says, so one handle can serve several threads. Unix
leaves the cursor alone and Windows moves it, so never mix these reads with cursor reads on one handle.

## Host paths for names taken from data

A name read from file content (an archive entry, an XML sprite id, an LTX section) reaches the host filesystem only
through these types:

- `HostFileName::new(name, what)` is one path component.
- `HostRelativePath::new(name, what)` splits on either separator and drops empty components.
- Both keep the authored spelling and refuse the same names on every host, since a name harmless on Linux may not be on
  Windows. `what` names the value in the error, which says why it was refused:
  - `.`, `..` and any colon: Linux reads `..\x` and `C:\x` as one ordinary name, which would escape on Windows;
  - a name Windows reserves for a device, in any case and with any extension (`NUL`, `con.ltx`, `COM1` to `COM9`): a
    write goes to the device and is lost, or blocks;
  - a name ending in a dot or a space: Windows drops it, so the file takes another name.
- `HostDestination::new(root, policy)` writes below a root, one component at a time:
  - `create_directory`;
  - `prepare_file`, which creates the parents and returns the path;
  - `resolve_file`, which checks what exists and creates nothing, for a writer that reads its target first or has a dry
    run;
  - `StagedTree::open(&destination)`, for a run that writes many files below it.
- `HostLinkPolicy::Follow` (the default) writes through links, junctions and mod-manager overlays. `Refuse` refuses any
  link below the root, and on Windows any reparse point, for an untrusted destination. The root itself is never
  inspected.
- `HostFileIdentity::is_same_file(left, right)` tells whether two host paths reach the same file. When both exist it
  compares device and inode (on Windows, the resolved final path). Otherwise it compares path components without case,
  because the disks the game reads ignore case. Use it, not a path comparison, to keep a write off its own input.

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

Display helpers are lossy and must never be used as addresses:

- `format_path` renders a host path for people; `format_path_or` names an absent one with the caller's word.
- `format_portable_path` gives a `/`-separated report key.
- `resolve_file_link` answers the file a write to a path lands in, following links there. A staged write replaces what
  is at its target, a link included, so a writer that promises to write through links stages for this path.
- `resolve_absolute_path` resolves against the current directory lexically, without touching the filesystem or following
  links.

## Files read by their path

A reader that looks files up by name, such as a level compile looking for each texture's `.thm`, takes a
`FileSource`, whose `read(&HostRelativePath)` answers a file's bytes or `None` where it holds none.

- `DirectorySource::new(roots)` searches directories in order and reads each file from the first holding it, as the
  SDK resolves a path alias over several roots.
- A caller keeping account of what a result was made from implements it over its own tree and records every read, so
  the list of inputs needs no second guess.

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

- A replacement keeps the old file's permissions; a failed write removes the sibling.
- `StagedFile::write` requires the parent directory; `write_creating_directories` creates it.
- Neither is create-only: both replace an existing file, so the caller enforces any overwrite policy.
- Both return `std::io::Result`, so the caller can name the artifact and keep the `ErrorKind`.

### Many files in one run

A command that unpacks thousands of files stages them all in one `StagedBatch`, from as many workers as it likes, and
publishes it at the end:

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

- `stage_with` streams a file through a writer, for content too large to hold in memory.
- No target changes before `publish`; a batch dropped before it removes what it staged.
- Replaced files are durable before the first one is renamed, as with `StagedFile`. On macOS the drive is flushed once
  for all of them, where a sync apiece takes about 3 to 5 ms; other platforms still sync each.
- A file that was not there is not synced, so a power loss soon after can leave it incomplete.
- Errors name the file. A refused rename leaves those before it replaced and the rest as they were; to put all back,
  commit through [xrf-vfs](../xrf-vfs/README.md).

### A tree of files below one destination

A command that fills a directory (an unpack, a build) opens a `StagedTree` on its `HostDestination`, writes each file
with `write_file`, and publishes once. The tree chooses how to stage, so the command does not:

- **The destination is new or empty.** There is nothing to protect, so files are written once, under their own names, in
  one hidden directory inside the destination. Publishing renames its top-level entries out.
- **The destination holds anything.** Every file goes through a `StagedBatch`, a rename each, which takes about 3 times
  as long over many small files.

Nothing shows before `publish` either way, and a tree dropped before it leaves nothing. A destination holding only what
killed runs left counts as empty. Publishing into an empty destination refuses to replace a file that appeared there
since.

### Several files, each published by the caller

- Stage each with `StagedFile::stage(target, sibling, contents)`, naming the sibling with
  `StagedFile::name_sibling(target, purpose)`.
- Once all are staged, call `publish` on each.
- A `StagedFile` dropped unpublished removes its sibling.
- `StagedFile::is_sibling` recognizes any `.<name>.xrf-…` name, a staged directory's included, so a directory walk can skip leftovers.

### Testing failures

The `staging-faults` feature exposes, for a dependent crate's tests only:

- `StagingFaults::fail_next_write()`: the next staged write on the current thread fails with `StorageFull`;
- `StagingFaults::fail_publish_after(n)`: a publish fails once `n` more have succeeded.

## The directory a packed file unpacks into

`UnpackedDirectory` holds such a directory's files in memory, by name. A format's crate exports into one and imports
from one, and never touches the disk for it:

- `read_from_path` reads the files the caller wants of those standing directly in a directory; `write_to_path` writes
  them back, each staged.
- `read(name)` answers one file's bytes, or an IO error naming the file. `new(path)` sets the path errors name files by,
  which need not exist.
- Names are kept in lower case, so a directory reads the same on every host. Two files whose names differ only in case
  are refused.

## The files a run writes

`WrittenFiles::new(directory)` holds what a run writes there: files by name (`with_file`, `with_files`) and families it
owns by name prefix (`with_family`, as a compile owns every `lmap#` page). Names compare without case, as the game and
Windows read them.

- `ensure_free(is_forced)` refuses before any work, unless forced, when one of them is already there.
- `remove_stale` removes, after a forced run, the files of an earlier larger output that this run no longer wrote.
- `new_replace_refusal` gives the same refusal for a run whose outputs span several directories; the editor detects its
  wording to ask before replacing.

## Checks

Run `cargo test --locked -p xrf-fs` from the repository root. Functions return `std::io::Result` or `XrfResult` as
their signatures say; callers add domain context.

Sources: [opening a file](src/access/file_access.rs), [host paths](src/host_path/mod.rs),
[positional reads](src/binary/positional_read.rs), [file sources](src/source/mod.rs),
[staged writes](src/staging/staged_file.rs), [unpacked directories](src/unpacked/unpacked_directory.rs) and
[written files](src/written/written_files.rs).

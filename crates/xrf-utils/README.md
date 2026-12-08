# xrf-utils

Small primitives every XRF crate shares:

- bounds for counts read from files;
- safe host paths for names taken from data;
- staged file publication.

Durations and sizes are [xrf-units](../xrf-units/README.md)'; encodings, line endings and natural order are
[xrf-text](../xrf-text/README.md)'.

It depends only on `xrf-error` among XRF crates, so any crate can use it. Domain rules live in the domain crates.

Everything is exported flat from the crate root (`xrf_utils::StagedFile`, `xrf_utils::HostDestination`). The sources
are grouped like the sections below: `binary/`, `host_path/`, `staging/` and `written/`.

## Counts and sizes in binary formats

A count read from a file is untrusted: reserving memory for a hostile one aborts the process instead of failing the
parse.

- `assert_count_fits(count, budget, min_record_size, what)` refuses a count that cannot fit the remaining budget;
  `new_bounded_vec` also reserves it, fallibly. `budget` and `min_record_size` share a unit (bytes, for a binary
  reader). Understate the minimum: overstating it rejects valid input.
- `new_declared_vec` is for a length nothing bounds, such as a decompressed size.
- `narrow_format_size::<u8 | u16 | u32>(value, what)` narrows a length into its format field on write, where a bare `as`
  would silently truncate.
- `assert`, `assert_equal`, `assert_not_equal` and `assert_length` return `XrfError::Invalid` for format checks.
- `read_exact_at` reads at an offset without moving the file's cursor, so one handle can serve several threads.

```rust
use xrf_utils::{new_bounded_vec, narrow_format_size};

fn main() -> xrf_error::XrfResult {
  // Four records of at least 8 bytes fit in 32 remaining bytes; five do not.
  let records: Vec<u64> = new_bounded_vec(4, 32, 8, "test records")?;

  assert!(records.is_empty());
  assert!(new_bounded_vec::<u64>(5, 32, 8, "test records").is_err());

  let count: u16 = narrow_format_size(300, "test records")?;

  assert_eq!(count, 300);
  assert!(narrow_format_size::<u8>(300, "test records").is_err());

  Ok(())
}
```

## Host paths for names taken from data

A name read from file content (an archive entry, an XML sprite id, an LTX section) reaches the host filesystem only
through these types:

- `HostFileName::new(name, what)` is one path component.
- `HostRelativePath::new(name, what)` splits on either separator and drops empty components.
- Both keep the authored spelling and refuse `.`, `..` and any colon on every host: Linux reads `..\x` and `C:\x` as one
  ordinary name, which would escape on Windows. `what` names the value in the error.
- `HostDestination::new(root, policy)` writes below a root, one component at a time:
  - `create_directory`, `create_file`;
  - `prepare_file`, which creates the parents and returns the path;
  - `resolve_file`, which checks what exists and creates nothing, for a writer that reads its target first or has a dry
    run.
- `HostLinkPolicy::Follow` (the default) writes through links, junctions and mod-manager overlays. `Refuse` refuses any
  link below the root, and on Windows any reparse point, for an untrusted destination. The root itself is never
  inspected.

```rust
use std::path::Path;

use xrf_utils::{HostFileName, HostRelativePath};

fn main() -> xrf_error::XrfResult {
  let sheet: HostRelativePath = HostRelativePath::new("ui\\ui_icons", "Sprite sheet")?;
  let sprite: HostFileName = HostFileName::new("ui_icon_PDA", "Sprite")?;

  assert_eq!(
    sheet.join(&sprite.with_extension("dds")).as_path(),
    Path::new("ui").join("ui_icons").join("ui_icon_PDA.dds")
  );
  assert!(HostRelativePath::new("..\\outside", "Entry").is_err());
  assert!(HostFileName::new("C:outside", "Sprite").is_err());

  Ok(())
}
```

Display helpers are lossy and must never be used as addresses:

- `format_path` renders a host path for people; `format_path_or` names an absent one with the caller's word.
- `format_portable_path` gives a `/`-separated report key.
- `resolve_absolute_path` resolves against the current directory lexically, without touching the filesystem or following
  links.

Engine logical paths and mounted lookup belong to [xrf-vfs](../xrf-vfs/README.md); file extensions to
[xrf-extension](../xrf-extension/README.md).

## Publish a file

```rust,no_run
use std::path::Path;

use xrf_utils::StagedFile;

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

### Several files together

- Stage each with `StagedFile::stage(target, sibling, contents)`, naming the sibling with
  `StagedFile::name_sibling(target, purpose)`.
- Once all are staged, call `publish` on each.
- A `StagedFile` dropped unpublished removes its sibling.
- `StagedFile::is_sibling` recognizes any `.<name>.xrf-…` name, so a directory walk can skip leftovers.

### Testing failures

The `staging-faults` feature exposes, for a dependent crate's tests only:

- `StagingFaults::fail_next_write()`: the next staged write on the current thread fails with `StorageFull`;
- `StagingFaults::fail_publish_after(n)`: a publish fails once `n` more have succeeded.

## Checks

Run `cargo test --locked -p xrf-utils` from the repository root. Functions return `std::io::Result` or `XrfResult` as
their signatures say; callers add domain context.

Sources: [host paths](src/host_path/mod.rs), [capacity bounds](src/binary/capacity.rs),
[staged writes](src/staging/staged_file.rs) and [written files](src/written/written_files.rs).

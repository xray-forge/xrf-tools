# xrf-testing

Shared support for XRF Rust tests. Add it as a dev-dependency.

- Where generated test files live, and writing and reading them.
- A generated tree of files, and noise that repeats on every run, for tests and benches.
- Checking what a refused publication left behind.
- Holding what a test produced to a committed snapshot or generated file.
- Filesystem links and non-UTF-8 names, for path tests.
- Skipping a test the host cannot run, such as a GPU test on a host without a device.

## Write a generated fixture

```rust
use std::path::PathBuf;

use xrf_testing::GeneratedResources;

fn main() -> std::io::Result<()> {
  let path: PathBuf = GeneratedResources::write("readme/example.ltx", "[actor]\nhealth = 100\n")?;

  assert_eq!(path, GeneratedResources::path("readme/example.ltx"));
  assert_eq!(std::fs::read_to_string(path)?, "[actor]\nhealth = 100\n");

  Ok(())
}
```

`GeneratedResources::write` takes text or bytes, creates the parent directories, truncates any earlier file, closes it,
and returns its path. Every test in one process shares one root, so give each test its own relative name.

A test of a whole tree names its files in one call, which clears the directory first:

```rust
use std::path::PathBuf;

use xrf_testing::GeneratedTree;

fn main() -> std::io::Result<()> {
  let root: PathBuf = GeneratedTree::fill(
    "readme/installation",
    &[("fsgame.ltx", "$game_data$ = true"), ("gamedata/configs/system.ltx", "")],
  )?;

  assert!(root.join("gamedata").join("configs").join("system.ltx").is_file());

  Ok(())
}
```

## Location and lifetime

Generated files live under the workspace's `target/test-resources/<target>-<pid>-<nanos>/`, chosen once per test
process. `<target>` is the test binary's name without Cargo's hash; `<nanos>` is the start time.

- The first call in a process deletes run directories of that shape started more than an hour earlier. Nothing else
  under `target/test-resources` is touched.
- Cleanup is best effort and never immediate, so keep nothing there a later run needs.
- Never use `std::env::temp_dir()` for test output: nothing collects it, and process ids are recycled.
- Committed fixtures stay in their crates; this storage is for output a test generates.
- A fixture that describes a whole tree should clear its root first, so a rerun does not see the last run's files.
- The root is derived from this crate's manifest location, so it assumes the XRF workspace layout.

## Types

Every type is exported at the crate root, and all but `GeneratedTree`, which holds its directory, and `SnapshotFile`,
which holds its path and contents, are unit structs. A `GeneratedResources` resource is a name relative to the run's
directory; operations ending in `path` or `root` answer absolute paths.

| Operation                                       | Use                                                              |
| ----------------------------------------------- | ---------------------------------------------------------------- |
| `GeneratedResources::path`                      | A path in this run's directory; creates nothing                  |
| `GeneratedResources::write`                     | Write one file and get its path                                  |
| `GeneratedResources::create_dir`                | An empty directory, cleared of an earlier run's files            |
| `GeneratedResources::overwrite`                 | Create or truncate a generated file, with its parents            |
| `GeneratedResources::overwrite_path`            | The same for an already resolved path                            |
| `GeneratedResources::open`                      | Open a generated file                                            |
| `GeneratedResources::open_slice`                | Open a generated file as a `FileSlice`                           |
| `GeneratedResources::sample_name`               | A resource name grouped under the test source's file stem        |
| `GeneratedResources::sample_path`               | That grouped name made absolute                                  |
| `GeneratedResources::sample_root`               | The absolute directory a test source's names are grouped in      |
| `GeneratedTree::create`, `write`, `get_root`    | An empty generated directory, and files written below it         |
| `GeneratedTree::fill`                           | A cleared directory of files with their contents, as its path    |
| `GeneratedTree::fill_with`                      | The same for files that all hold one content                     |
| `SyntheticNoise::hash`                          | 32 bits of noise from two numbers, the same on every host         |
| `HostFilesystem::host_path`                     | A Windows path literal written as the host writes paths          |
| `HostFilesystem::link_directory`, `link_file`   | Create a link for a containment test                             |
| `HostFilesystem::non_unicode_file_name`         | A file name the host accepts and `Path::to_str` refuses          |
| `HostFilesystem::deny_listing`, `allow_listing` | Make a directory unlistable, so a walk fails, and undo it        |
| `RefusedPublication::assert_left_previous`      | Assert a refused staged write left the previous file and no more |
| `SnapshotFile::new`, `keep`, `keep_all`         | Hold produced text to committed files, refusing a stale one      |
| `GpuRequirement::skip_without_device`           | Skip a GPU test that found no device                             |
| `TestSkip::report`                              | Say why a test skips before it returns                           |

### Files

- `FileSlice` from the `fileslice` crate is re-exported for binary-format tests.
- The operations write the bytes they are given and validate no format.
- `GeneratedTree` takes relative paths separated by `\` or `/`, so an X-Ray logical path serves as it is.
- File operations return `std::io::Result`, keeping the error kind and naming the path. Read an open file to the end
  with `std::io::read_to_string`.
- `sample_name(file!(), "x.chunk")` gives `<stem>/x.chunk` (with the host's separator), so one source file's tests share
  a directory.

### Snapshot files

A snapshot file is committed output a test holds what it produced to. It is one of two kinds, kept the same way:

- a snapshot beside its test, under the crate's `src/tests/snapshots/`, such as a printed help text;
- a generated file at its own path, such as the repository's `ENVIRONMENT.md` or a generated shader.

`SnapshotFile::new(path, contents).keep()` compares `contents` with the committed file, its line endings read as `\n`.
`SnapshotFile::keep_all(files)` does the same for many and fails once, naming every stale file.

- A missing or differing file fails the test and is left as it is; the failure shows the first differing lines and
  says how to update.
- Updating is opt-in: with `SnapshotFile::VARIABLE` (`XRF_TEST_UPDATE_SNAPSHOTS`) set to anything but `0`, a stale file
  is written, with its directories, and the test passes, saying so on stderr. Review the diff before committing it, so
  no rerun accepts a changed output unasked.
- The caller names the whole path, such as
  `concat!(env!("CARGO_MANIFEST_DIR"), "/src/tests/snapshots/game_help.txt")`; the file is committed, unlike generated
  resources.
- A generator that also runs outside tests, as a command writing the files, keeps its own writer; its test holds the
  files with `SnapshotFile`.

### Paths and links

- `HostFilesystem::host_path("C:\\rawdata\\levels")` is that literal on Windows and `/rawdata/levels` elsewhere, for a
  test of code that splits the host's paths with `Path`. X-Ray logical paths stay `\`-separated and never go through it.
- `HostFilesystem::non_unicode_file_name` is invalid UTF-8 on Unix and an unpaired surrogate on Windows. NTFS refuses to
  create the Windows form, so a test that writes the file gates itself on `cfg(unix)`; a test about paths alone runs
  everywhere.
- `link_directory` and `link_file` return `false`, after reporting the skip, when the host cannot create the link; the
  test then skips. On Windows, `link_directory` falls back to a junction when symlinks need a privilege the account
  lacks; `link_file` has no fallback.
- `deny_listing` likewise returns `false` and skips where the account still lists the directory, as `root` does.
  Call `allow_listing` before removing the tree.

### Skipping

- `TestSkip::report(reason)` prints `Skipped: <reason>` to stderr, shown by `cargo test -- --nocapture` or when the test
  fails. It and a written snapshot's note are the only places a test prints, since the workspace lints printing
  everywhere else. Use it where the host lacks something the test needs (timestamps, ray queries, an audio device)
  and the test returns early.
- `GpuRequirement::skip_without_device(reason)` reports the skip through `TestSkip` and returns, so the test can return
  early. When `GpuRequirement::VARIABLE` (`XRF_TEST_REQUIRE_GPU`) is set to anything but `0`, as Windows CI does with
  WARP, it panics instead, so a missing device fails the run.

## Checks

Run `cargo test --locked -p xrf-testing` from the repository root.

Sources: the [generated resources](src/generated_resources.rs), [generated tree](src/generated_tree.rs),
[snapshot file](src/snapshot_file.rs), [synthetic noise](src/synthetic_noise.rs),
[host filesystem](src/host_filesystem.rs),
[refused publication](src/refused_publication.rs), [GPU requirement](src/gpu_requirement.rs) and
[test skip](src/test_skip.rs).

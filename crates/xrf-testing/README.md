# xrf-testing

Shared support for XRF Rust tests: generated files and trees, repeatable noise, snapshot files, filesystem links and
non-UTF-8 names, and skipping a test the host cannot run. Add it as a dev-dependency.

## Write a generated fixture

```rust
use std::path::PathBuf;

use xrf_testing::GeneratedResources;

fn main() -> std::io::Result<()> {
  let path: PathBuf = GeneratedResources::write("readme/example.ltx", "[actor]\nhealth = 100\n")?;

  assert_eq!(path, GeneratedResources::path("readme/example.ltx"));
  assert_eq!(xrf_fs::read_to_string(path)?, "[actor]\nhealth = 100\n");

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
process. `<target>` is the test binary's name without Cargo's hash, and `<nanos>` is the start time. The root is derived
from this crate's manifest location, so it assumes the XRF workspace layout.

- The first call in a process deletes run directories of that shape started more than an hour earlier, and nothing else.
  Cleanup is best effort, so keep nothing there a later run needs.
- Never use `std::env::temp_dir()` for test output: nothing collects it, and process ids are recycled.
- Committed fixtures stay in their crates.

## Types

A `GeneratedResources` resource is a name relative to the run's directory. Operations ending in `path` or `root` return
absolute paths.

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
| `SyntheticNoise::hash`                          | 32 bits of noise from two numbers, the same on every host        |
| `HostFilesystem::host_path`                     | A Windows path literal written as the host writes paths          |
| `HostFilesystem::link_directory`, `link_file`   | Create a link for a containment test                             |
| `HostFilesystem::non_unicode_file_name`         | A file name the host accepts and `Path::to_str` refuses          |
| `HostFilesystem::deny_listing`, `allow_listing` | Make a directory unlistable, so a walk fails, and undo it        |
| `RefusedPublication::assert_left_previous`      | Assert a refused staged write left the previous file and no more |
| `SnapshotFile::new`, `keep`, `keep_all`         | Hold produced text to committed files, refusing a stale one      |
| `GpuRequirement::skip_without_device`           | Skip a GPU test that found no device                             |
| `TestSkip::report`                              | Say why a test skips before it returns                           |

### Files

- The operations write the bytes they are given and validate no format. `xrf_fs::FileSlice` is re-exported for
  binary-format tests.
- `GeneratedTree` takes relative paths separated by `\` or `/`, so an X-Ray logical path serves as it is.
- File operations return `std::io::Result`, keeping the error kind and naming the path.
- `sample_name(file!(), "x.chunk")` gives `<stem>/x.chunk` (with the host's separator), so one source file's tests share
  a directory.

### Snapshot files

A snapshot file is a committed file that a test compares its output against: a snapshot beside its test under the
crate's `src/tests/snapshots/`, or a generated file at its own path, such as the repository's `ENVIRONMENT.md`.

`SnapshotFile::new(path, contents).keep()` compares `contents` with the committed file, reading its line endings as
`\n`. `SnapshotFile::keep_all(files)` checks many files and fails once, naming every stale one.

- A missing or different file fails the test and is left unchanged. The failure shows the first differing lines and how
  to update.
- With `SnapshotFile::VARIABLE` (`XRF_TEST_UPDATE_SNAPSHOTS`) set to anything but `0`, a stale file is written, with its
  directories, and the test passes with a note on stderr. Review the diff before committing it.
- The caller passes the full path, such as `concat!(env!("CARGO_MANIFEST_DIR"), "/src/tests/snapshots/game_help.txt")`.
- A generator that also runs outside tests keeps its own writer, and its test checks the files with `SnapshotFile`.

### Paths and links

- `HostFilesystem::host_path("C:\\rawdata\\levels")` is that literal on Windows and `/rawdata/levels` elsewhere, for a
  test of code that splits the host's paths with `Path`. X-Ray logical paths stay `\`-separated and never go through it.
- `non_unicode_file_name` is invalid UTF-8 on Unix and an unpaired surrogate on Windows. NTFS refuses to create the
  Windows form, so a test that writes the file gates itself on `cfg(unix)`.
- `link_directory` and `link_file` return `false`, after reporting the skip, when the host cannot create the link. On
  Windows, `link_directory` falls back to a junction when symlinks need a privilege the account lacks, and `link_file`
  has no fallback.
- `deny_listing` likewise returns `false` where the account still lists the directory, as `root` does. Call
  `allow_listing` before removing the tree.

### Skipping

- `TestSkip::report(reason)` prints `Skipped: <reason>` to stderr, shown by `cargo test -- --nocapture` or when the test
  fails. Use it where the host lacks something the test needs (timestamps, ray queries, an audio device) and the test
  returns early. The workspace lints printing everywhere else in tests, a written snapshot's note aside.
- `GpuRequirement::skip_without_device(reason)` reports the skip through `TestSkip` and returns. When
  `GpuRequirement::VARIABLE` (`XRF_TEST_REQUIRE_GPU`) is set to anything but `0`, as Windows CI does with WARP, it
  panics instead, so a missing device fails the run.

## Checks

Run `cargo test --locked -p xrf-testing` from the repository root.

This crate's own tests also hold the border between the workspace's crates, read from `cargo metadata`. An `xray-*`
crate uses only `xray-*` and shared crates, and a shared crate only shared ones. The `xray-*` tools it lists are built
on ours, so no other `xray-*` crate uses them. Only importers and tools of X-Ray's files use an `xray-*` crate, besides
the exceptions named in `src/tests/border/workspace_border.rs`. An exception nothing needs any more fails too, so remove
it with its last use.

The renderer and its contract are to reach no `xray-*` crate at all, not even through another crate. The same file lists
the crates through which they still do.

The renderer's parts, `xrf-renderer-scene` and `xrf-renderer-features`, are used by the renderer alone. Everything else
uses `xrf-renderer`.

The tests also hold the order of the modules of the renderer's three crates, read from their sources: each module uses
only itself and those below it, as `src/tests/layers/renderer_layers.rs` lists them.

The renderer serves any application, so its crates never name the game or the engine it was first drawn for, in code,
shaders, manifests or documents. `src/tests/words/renderer_words.rs` lists the refused words and the crates.

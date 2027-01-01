# xrf-vfs

Finds game files the way the engine does: across loose directories, archives and mod trees, in priority order.

The engine asks for an engine path such as `configs\system.ltx`, never a host path, and its file system answers from the
first mounted source holding it. This crate reproduces that lookup. Installation plans read the mount order from the
fsgame file, so an override resolves to the file the engine would load.

## Quickstart

```rust,no_run
use xrf_vfs::{XrayMountMode, XraySearch, XraySearchPlan};

# fn main() -> xrf_error::XrfResult {
let search: XraySearch = XraySearchPlan::new()
  .with_root_mode("game", "C:\\Games\\STALKER", XrayMountMode::Auto)?
  .open()?;
let bytes: Vec<u8> = search.read("configs\\system.ltx")?;
# Ok(())
# }
```

| Term         | Type                | Meaning                                                                              |
| ------------ | ------------------- | ------------------------------------------------------------------------------------ |
| Logical path | [`XrayLogicalPath`] | Engine path: lower case, `\`-separated. Lookups normalize `Configs/System.LTX` to it |
| Search plan  | [`XraySearchPlan`]  | Ordered places to read, declared before anything opens                               |
| VFS snapshot | [`XrayVfs`]         | Mounted sources in priority order; `commit` and `apply` return the next one          |
| Search       | [`XraySearch`]      | Ordered search paths over one snapshot, where the first hit wins. Cheap to clone     |
| Search path  | [`XraySearchPath`]  | Label and [`XrayLookupScope`]: the mounts to read, in order, and an optional subtree |
| Mount mode   | [`XrayMountMode`]   | Way a host path becomes mounts                                                       |

A plan is mounted by `open` into a new snapshot, by `open_in` into one prepared with a cache policy or a read trace, and
by `mount_into` into an existing one. All three open sources in parallel on the caller's pool, so call them under no
lock. [`XrayRoots::to_search_plan`] plans the roots a request names.

## Mount modes

| Mode                     | The path is mounted as                                                                                                                                |
| ------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Auto` (default)         | An installation if it holds an fsgame file; one volume if it is one; a volume set if it holds volumes directly; else a loose root. Never looks upward |
| `Directory`              | A loose root                                                                                                                                          |
| `Volumes`                | Every archive volume beneath it, recursively                                                                                                          |
| `Installation`           | An installation; an fsgame file is required                                                                                                           |
| `ContainingInstallation` | The nearest installation at or above it, or a loose root when there is none                                                                           |

One path mounts archives of one format only: `.db` and `.xrfdb` volumes together are refused, with an error naming one
of each. Roots listed side by side may differ.

### Layout files

- [`FsgameFile`] reads an installation's layout. Every engine but the Enhanced Editions reads `fsgame.ltx`; each
  Enhanced Edition reads only `fsgame_soc.ltx`, `fsgame_cs.ltx` or `fsgame_cop.ltx`, and supplies `$fs_root$` and
  `$app_data_root$` itself. A directory is searched for `fsgame.ltx` first.
- `$fs_root$` is the file's directory. A root column naming a directory is used as is when absolute, and resolved under
  the file's directory when relative.
- A root starting with `\` without a drive, and aliases under an engine-supplied `$app_data_root$`, stay unresolved.
- [`XraySdkInstallation`] reads the `fs.ltx` of an SDK's editors, which adds rawdata under `$server_data_root$`. Rawdata
  is searched apart from gamedata, because both hold `textures\`, `sounds\` and `levels\`.

```rust,no_run
use xrf_vfs::{XraySdkInstallation, XraySearch};

# fn main() -> xrf_error::XrfResult {
let sdk: XraySdkInstallation = XraySdkInstallation::read("C:\\SDK\\editors")?;
let rawdata: XraySearch = sdk.to_rawdata_search_plan()?.open()?;
let objects: String = sdk.get_rawdata_prefix("$objects$")?.unwrap_or_default();
let bytes: Vec<u8> = rawdata.read(&format!("{objects}\\editor\\axis.object"))?;
# Ok(())
# }
```

## Layer roots and read

```rust,no_run
use xrf_vfs::{XrayMountMode, XraySearch, XraySearchPlan};

# fn main() -> xrf_error::XrfResult {
// A mod tree in front of the installation it modifies: the mod wins every collision, the game answers the rest.
let search: XraySearch = XraySearchPlan::new()
  .with_root_mode("mod", "C:\\work\\my_mod", XrayMountMode::Directory)?
  .with_root_mode("game", "C:\\Games\\STALKER", XrayMountMode::Installation)?
  .ignoring(&[String::from("textures\\wip")])?
  .open()?;

if let Some(asset) = search.find("configs\\system.ltx")? {
  // Prefer read_asset once a lookup produced the asset: it reads the copy found instead of looking the path up again.
  let bytes: Vec<u8> = search.read_asset(&asset)?;

  // to_physical_path is None for an archived asset — reading must go through the search.
  println!("{} bytes from {:?}", bytes.len(), asset.to_physical_path());
}

// Report sources that could not be opened.
for skipped in search.list_skipped_sources() {
  eprintln!("skipped {}: {}", skipped.path.display(), skipped.reason);
}
# Ok(())
# }
```

- `ignoring` hides logical prefixes in loose directories, not in archives.
- A source that fails to open is logged and reported as skipped, so a partly readable installation still resolves what
  it can. It is not tried again until [`XraySearchPlan::forget_skipped_in`] clears the failure.

## Enumerate assets

A listing holds one entry per logical path: the winning copy. `search.clone().with_prefix("configs")?` limits it to one
subtree.

| Listing                  | Returns                                                | Order             |
| ------------------------ | ------------------------------------------------------ | ----------------- |
| `list_files`             | Winners without sizes (cheapest)                       | Logical path      |
| `list_entries`           | Winners with sizes; one metadata lookup per loose file | Logical path      |
| `list_shadowing_entries` | Winners and the copies each hides, with sizes          | Logical path      |
| `list_children`          | One directory level; an empty path is the root         | Logical path      |
| `list_assets`            | Every asset of one kind                                | Search path order |

- `list_collisions` reports files of one source that normalize to one logical path.
- `list_outside_entries` reports, per volume, archived files registered outside the gamedata directory, which no lookup
  reaches. That directory comes from the fsgame file, or is `gamedata` without one.
- `list_sources`, `list_roots` and `list_containers` list the sources a search reaches as mounts, root paths, or single
  volumes.

## Resolve engine references

A reference from a config or a mesh header implies its kind's directory and extension. `resolve` applies those rules and
accepts a mask with one `*`.

```rust,no_run
use xrf_vfs::{XrayAssetType, XrayMountMode, XrayResolution, XraySearch, XraySearchPlan};

# fn main() -> xrf_error::XrfResult {
let search: XraySearch = XraySearchPlan::new()
  .with_root_mode("game", "C:\\Games\\STALKER", XrayMountMode::Auto)?
  .open()?;

let texture: XrayResolution = search.resolve(XrayAssetType::Dds, "wpn\\wpn_ak74")?; // textures\wpn\wpn_ak74.dds
let motions = search.resolve(XrayAssetType::Omf, "wpn\\wpn_ak74_*")?.into_assets(); // every matching animation set

println!("{:?} answered, {} motions", texture.get_search_path(), motions.len());
# Ok(())
# }
```

- Only kinds with one home directory resolve: `Ogf` and `Omf` in `meshes`, `Dds`, `Thm` and `Seq` in `textures`, `Ogg`
  in `sounds`, `Ltx` in `configs`, `Script` in `scripts`, and `Ppe` in `anims` ([`XrayAssetType::get_rules`]).
- An authoring extension is replaced: a `Dds` reference naming `.tga`, `.bmp` or `.ogm` resolves to the `.dds`.
- `resolve_with_fallback` reports `Substituted` when only the fallback resolved.
- `locate_beside` looks under a level's directory instead, as the engine's `$level$` does.
- `find_first` finds an asset that several files may hold, such as one model in several formats: the first of them in the
  highest-priority root that has any.

## Change files

A transaction addresses files through the search it was made from. Committing writes to disk and returns the next
snapshot with an [`XrayChangeSet`]; the old snapshot stays as it was.

```rust,no_run
use xrf_vfs::{XrayChangeSet, XrayInputRecord, XrayMountMode, XraySearch, XraySearchPlan, XrayTransaction, XrayVfs};

# fn main() -> xrf_error::XrfResult {
let search: XraySearch = XraySearchPlan::new()
  .with_root_mode("mod", "C:\\work\\my_mod", XrayMountMode::Directory)?
  .with_root_mode("game", "C:\\Games\\STALKER", XrayMountMode::Installation)?
  .open()?;

// Record what the edit is based on, so the commit is refused if any of it changed in the meantime.
let record: XrayInputRecord = XrayInputRecord::new();
let original: Vec<u8> = search.clone().with_recording(&record).read("configs\\system.ltx")?;
let mut edited: Vec<u8> = original;

edited.extend_from_slice(b"\n; edited\n");

let transaction: XrayTransaction = XrayTransaction::new(&search)
  .with_write("configs\\system.ltx", edited)?
  .with_expected(&record);
let (next, changes): (XrayVfs, XrayChangeSet) = search.get_vfs().commit(&transaction)?;

// Later reads go through a search over the new snapshot; the mounts and search_paths carry over unchanged.
let search: XraySearch = XraySearch::new(next).with_search_paths(search.get_search_paths().to_vec());

println!("revision {}: {} change(s)", changes.get_revision().get(), changes.get_changes().len());
println!("{:?}", search.read_size("configs\\system.ltx"));
# Ok(())
# }
```

- **Placement.** A path a writable loose mount wins is written in place. An archived or absent one is created in the
  first writable loose mount ahead of the winner, or refused when there is none. `with_write_in_place` refuses to
  create, a delete needs a loose winner, and `with_file_write` names a host file instead.
- **Atomicity.** Files are staged and synced beside their targets, a journal is written beside the first one, then each
  file is swapped in. The old file is kept as a hard link, or a copy where linking fails, and a failed swap restores
  every file.
- **Crashes.** The next mount of the directory rolls an interrupted commit back, or forward when every swap was done.
  Staged siblings (`.<name>.xrf-…`) are never indexed, but nothing removes those left by a crash before the journal.
- **Revisions.** A changed file, and every directory above a created or deleted one, takes the change's project
  revision, unique within the snapshot's lineage. Retained values of other files stay valid.
- **Older snapshots** keep their index and revisions, not loose bytes: they read a changed file's new content.
- **External changes** already on disk are applied with [`XrayVfs::apply`], which writes nothing.

## Share one snapshot

[`XrayVfsHost`] owns the current snapshot of a long-running process such as the editor.

- `search` plans an [`XrayRoots`] once and mounts what is missing. `search_fresh` plans again and retries failed
  sources, for a user opening the roots. `search_writable` covers every writable loose mount.
- `mount_unlisted` mounts a directory that is no game tree, such as a downloads directory, without walking it. Its files are
  found by name and never listed.
- `commit`, `apply` and `apply_changed_on_disk` run one at a time with mounts, and publish the next snapshot whole. A
  search never waits for them and keeps its own snapshot.
- `read_again` and then `apply_changed_on_disk` find the loose files created, deleted or modified outside the process. A
  modified file is found only while a value parsed from it is retained.
- Ask for a search, and call `read_again`, while holding no lock that a job of the current pool may want.
- The cache policy and read trace of the snapshot passed to [`XrayVfsHost::new`] carry over to every later one.
- Reads stay on the calling thread, except [`XraySearch::read_asset_parallel`], which has its own lock rule.

Recording a search's inputs ([`XraySearch::with_recording`]), retention ([`XrayCachePolicy`],
[`XraySearch::read_parsed`]) and sources from other crates ([`XrayAssetSource`]) are documented on their types.

## Errors

| Operation                                   | Absent asset                        | Failure                                      |
| ------------------------------------------- | ----------------------------------- | -------------------------------------------- |
| `find`                                      | `Ok(None)`                          | `Err`: invalid path                          |
| `find_first`                                | `None`                              | n/a                                          |
| `locate`, `resolve`                         | `Ok(XrayResolution::Missing)`       | `Err`: invalid path, reference, kind or mask |
| `read`, `read_asset`, `read_asset_parallel` | `Err` (`NotFound`)                  | `Err`: the source's own read error           |
| `read_size`, `read_recorded_crc`            | `None`                              | `None`                                       |
| `XraySearchPlan::with_root_mode`            | Empty search path, reported skipped | `Err`: an existing root cannot be planned    |
| `XraySearchPlan::open`                      | n/a                                 | `Err` only when a plan cannot be mounted     |
| `XrayVfs::commit`, `XrayVfs::apply`         | n/a                                 | `Err`, with nothing changed                  |

- `NotFound` always means absence, so a missing asset can be told from a failing source.
- `locate` and `resolve` return `NoScope` when no search path selects a mounted source.
- A commit fails for a stale expectation, a written name [xrf-fs](../xrf-fs/README.md) refuses, a path no writable mount
  can take, or a failed swap. Reads and deletes take any name a mount holds.

## Checks

```sh
cargo test --locked -p xrf-vfs
cargo test --locked --doc -p xrf-vfs
```

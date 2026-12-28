# xrf-archive-stats

Summarizes what a set of game files holds: counts, sizes, extensions, directories, compression, and which source each
file comes from.

Two entry points return an `ArchiveStatistics` report:

| Entry point  | Input                                                                                       |
| ------------ | ------------------------------------------------------------------------------------------- |
| `of_volumes` | An open `ArchiveProject` from [xrf-archive](../xrf-archive/README.md): merged archive files |
| `of_world`   | A listing from [xrf-vfs](../xrf-vfs/README.md): loose and archived files, as the game sees  |

A report is computed from metadata the caller already holds. It reads no files and does not validate payloads. Packing
and extraction belong to [xrf-archive-pack](../xrf-archive-pack/README.md).

## Summarize a volume set

```rust,no_run
use xrf_archive::ArchiveProject;
use xrf_archive_stats::ArchiveStatistics;

fn main() -> Result<(), Box<dyn std::error::Error>> {
  let project = ArchiveProject::new("game/db")?;
  let statistics = ArchiveStatistics::of_volumes(&project);

  println!("{} files, {} unpacked bytes", statistics.overview.total.files, statistics.overview.total.size_real);

  for row in statistics.extensions.iter().take(5) {
    let extension = row.extension.as_deref().unwrap_or("(no extension)");
    println!("{extension}: {} files, {} bytes", row.measure.files, row.measure.size_real);
  }

  println!("{} overridden copies", statistics.origins.hidden.files);

  Ok(())
}
```

- Totals and breakdowns describe the files that win the merge. Copies displaced by a later volume are counted only in
  `origins.hidden`.
- Names stay as authored. Use a mounted world when the report must follow the engine's path rules and install order.

## Summarize a mounted world

Pass three answers of the same `XraySearch` to `of_world`:

| Argument  | Source                        | Contents                                                       |
| --------- | ----------------------------- | -------------------------------------------------------------- |
| `entries` | `list_shadowing_entries`      | One winning file per engine path, with the copies it overrides |
| `mounts`  | `XraySearch::list_roots`      | Mount names; their count becomes `overview.sources`            |
| `sources` | `XraySearch::list_containers` | Loose roots and individual volumes, in search priority order   |

The report borrows the entries through `ArchiveStatisticsEntry` and `ArchiveWorldStatisticsEntry`, which the caller
implements. Keep the default `get_size_compressed() -> None`, because a world listing records no stored sizes.

```rust,no_run
use xrf_archive_stats::{ArchiveStatistics, ArchiveStatisticsEntry, ArchiveWorldStatisticsEntry};
use xrf_vfs::{XrayAssetContainer, XrayMountMode, XraySearch, XraySearchPlan, XrayShadowingEntry};

/// A winner and the copies it hides, as the search listed them.
struct WorldEntry(XrayShadowingEntry);

impl ArchiveStatisticsEntry for WorldEntry {
  fn get_name(&self) -> &str {
    self.0.get_logical_path()
  }

  fn get_size_real(&self) -> u64 {
    self.0.get_size()
  }
}

impl ArchiveWorldStatisticsEntry for WorldEntry {
  fn get_container(&self) -> &XrayAssetContainer {
    self.0.get_asset().get_container()
  }

  fn list_shadowed(&self) -> impl Iterator<Item = (&XrayAssetContainer, u64)> {
    self.0.shadowed.iter().map(|copy| (copy.asset.get_container(), copy.size))
  }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
  let search: XraySearch = XraySearchPlan::new()
    .with_root_mode("game", "C:\\Games\\Stalker", XrayMountMode::Installation)?
    .open()?;
  let entries: Vec<WorldEntry> = search.list_shadowing_entries().into_iter().map(WorldEntry).collect();
  let statistics = ArchiveStatistics::of_world(&entries, &search.list_roots(), &search.list_containers());

  println!("{} files from {} mounts", statistics.overview.total.files, statistics.overview.sources);
  println!("{} hidden copies", statistics.origins.hidden.files);

  Ok(())
}
```

- Pass one winner per engine path. The report does not resolve conflicts or remove duplicates.
- A winner that is a directory is only counted as one. Hidden copies must be files.
- A mount can hold several volumes, so `overview.sources` need not equal `origins.sources.len()`.
- A single loose `gamedata` directory is a world too; its files count under `origins.loose`.

## Read the report

All sizes are `u64` byte counts.

| Field         | Contents                                                                                     |
| ------------- | -------------------------------------------------------------------------------------------- |
| `overview`    | File totals, source and directory counts, empty files, largest file, mean and median size    |
| `extensions`  | One row per extension spelling, largest unpacked total first                                 |
| `directories` | One row per top-level directory, largest unpacked total first; `directory: None` is the root |
| `sizes`       | Nonempty size bands, smallest first                                                          |
| `largest`     | Up to twenty files, largest first                                                            |
| `compression` | Stored and unpacked totals, and how many files are stored uncompressed                       |
| `volumes`     | Per-volume metadata in merge order; `None` for a world                                       |
| `origins`     | Loose, archived and hidden totals, and what each source contributes                          |

- **Totals.** Extension, directory and size-band rows each sum to `overview.total`, which leaves out directories and
  hidden copies. The mean is rounded down, and for an even count the median is the upper middle size. Rows with equal
  totals are ordered by name.
- **Extensions.** Spelling is kept, so `dds` and `DDS` are separate rows. `is_declared` says that
  [xrf-extension](../xrf-extension/README.md) knows the extension, ignoring case. Names without an extension, with only
  a leading dot (`.gitignore`), or with a trailing dot share the `extension: None` row.
- **Compression.** The report and each row have a stored size only when every file in them has one, since a partial sum
  would look like the total. It is `None` for a world and for an empty volume set.
- **Stored sizes.** They are per entry, without archive headers and tables, and can count a shared payload twice. They
  are not the archives' size on disk and do not predict what repacking saves. `stored_uncompressed` includes empty
  files.
- **Volumes.** A row describes the volume before merging, directories and overridden files included, so its totals need
  not match the overview.

`origins` splits the winning files into `loose` and `archived`, and counts every displaced copy in `hidden` at its own
size. Each row of `origins.sources` is a loose root or a single volume: `wins` counts its visible files, and `hides`
counts its copies that a higher-priority source hides.

- A volume set lists later volumes first, since they win.
- A world keeps the order of `sources`, including sources that contribute nothing. Sources missing from that list follow
  by name, whatever their priority. Pass each source once, spelled as its containers spell it.
- Unreachable names and collisions within a source are not reported; the VFS collision listing finds them.

Report types serialize with camelCase field names. The `typescript-bindings` feature adds Specta metadata for the
frontend bindings.

## Checks

From the repository root:

```sh
cargo test --locked -p xrf-archive-stats
cargo doc --locked -p xrf-archive-stats --no-deps
```

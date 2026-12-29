# xrf-archive-pack

Packs, unpacks and patches X-Ray archive volumes: the engine's `.db` and these tools' `.xrfdb`.

| Operation            | Does                                            |
| -------------------- | ----------------------------------------------- |
| `ArchivePacker`      | Builds volumes from a directory                 |
| `ArchiveUnpacker`    | Extracts a volume set into a directory          |
| `XrayWorldExtractor` | Extracts the winning assets of a mounted search |
| `ArchivePatcher`     | Compares two trees and writes patch volumes     |

[xrf-archive](../xrf-archive/README.md) reads volumes of either format and writes `.xrfdb` ones,
[xray-archive](../xray-archive/README.md) writes `.db` ones, and [xrf-vfs](../xrf-vfs/README.md) resolves engine paths
across loose files and archives.

## Pack and unpack

```rust,no_run
use xrf_archive::ArchiveProject;
use xrf_archive_pack::{ArchivePackConfig, ArchivePacker, ArchiveUnpacker};

# fn main() -> xrf_error::XrfResult {
// Omit with_config_file to use the defaults.
let config: ArchivePackConfig = ArchivePackConfig::new("C:\\work\\gamedata", "C:\\work\\db", "my_mod")
  .with_config_file("C:\\work\\pack.ltx")?;
let packed = ArchivePacker::pack(&config)?;

let project: ArchiveProject = ArchiveProject::new("C:\\Games\\Stalker\\db")?;
let unpacked = ArchiveUnpacker::unpack(&project, "C:\\work\\unpacked")?;

println!("packed {} files; unpacked {} volumes", packed.files_total, unpacked.archives.len());
# Ok(())
# }
```

- `with_config_file` loads selection rules and a header from `.ltx` (the xrCompress dialect) or `.json`, and
  `write_config_to_path` saves them. Paths, volume name and run options stay in the calling code.
- Operations are synchronous. On an async executor, run them on a blocking thread.
- Each operation has an `_opt` form taking run options, whose `with_job` adds progress and cancellation.
- A cancelled run returns `Ok` with `outcome` set to `JobOutcome::Cancelled`. Check `outcome` before treating a result
  as complete.

### Packing rules

**Names.** Archive names are the source-relative paths with `\` separators, in their authored case. Packing refuses a
host path that is not valid Unicode, and two files whose names fold to one engine name. One file reached under two
spellings is packed once.

**Selection.**

- The include, exclude and skip rules decide what is packed; `files_skipped` counts what they left out. A run that
  selects no files is refused.
- `is_with_skip_list` (on by default) applies xrCompress's built-in skip list, extended from `.db` to every volume
  extension. The list also takes textures a mod may need, such as its own terrain, and `textures_skipped` counts them.
- Files and directories left by an unfinished staged write (`.<name>.xrf-…`) are always skipped.

**Destination.**

- A destination equal to or inside the source is refused, since the next run would pack this run's volumes. A source
  inside the destination is fine.
- A destination already holding volumes of the same name is refused unless `ArchivePackOptions::with_force` allows it;
  `ArchivePacker::list_published_volumes` checks before starting.
- A destination holding any volume of the other format is always refused, because nothing reads a directory of both.
- An unforced run that fails or is cancelled removes every volume it wrote. A forced run cannot restore what it
  replaced or remove the extra volumes of a longer earlier set; `ArchivePackResult::volumes_opened` lists what it wrote.

**Compression and naming.**

- `ArchiveVolumeExtension` picks the format. `Db` (the default) and `Xdb` are engine formats; only these tools and the
  native game read `Xrfdb`.
- `ArchivePackMode::Compress` (the default) keeps a compressed file only when that saves enough. A `.db` set compresses
  only `ltx`, `xml` and `script` files, with LZO, as xrCompress does. An `.xrfdb` set compresses any file, with LZ4.
  `Store` stores everything raw.
- A file identical to one already in the same volume takes only a row in the file list (`files_aliased`).
- A set of one volume is named `<name>.db`, a larger one `<name>.db0`, `<name>.db1`, and so on, with the configured
  extension.
- Workers of the Rayon pool read and encode entries while the calling thread writes them in order, so the output is
  byte-identical for any number of workers.

### Unpacking and extraction

- `unpack` writes every entry at its volume's unpack root (`[header] entry_point`, such as `gamedata\`) joined with its
  authored name.
- `extract_directory` writes the entries under one name prefix, relative to that prefix. It matches whole path
  components without case, and an empty match is a `NotFound` error.
- `extract_file` writes to the exact path the caller gives, which may be a link. It takes the exact name first, then
  the entry the engine finds without case and with either separator.
- `XrayWorldExtractor` writes the winning assets of an `XraySearch`, loose overrides included, and leaves out shadowed
  copies. An empty prefix extracts everything.

**Names.** Names that differ only in case are one file to the engine, so only the copy with the greater
`ArchiveFileDescriptor::get_precedence` (the later volume) is written, on every host. A name with a `.` or `..`
component or a colon fails the run before the first write.

**Links.** `unpack` and `extract_directory` follow existing symlinks, junctions and reparse points under the
destination. For an untrusted destination, `ArchiveExtractOptions::with_link_policy(HostLinkPolicy::Refuse)` refuses
them.

**Replacing files.**

- Every file from an archive is checked against its recorded CRC32. All files are put in place together once each is
  whole, so a failed run changes nothing; only a rename refused part way leaves some in place.
- A run refuses to replace existing files unless `ArchiveExtractOptions::with_forced` allows it. Unless the destination
  is new or empty, a forced run takes longer, and needs room for the new files beside those it replaces.
- A cancelled run puts in place the files it had finished. A killed run changes no file and leaves hidden
  `.<name>.xrf-tmp-…` entries, which can be deleted.

## Build a patch

`ArchivePatcher` compares a base (`input`) with what the patch should deliver (`target`). `compare` reports changes
without writing, and `patch` also writes added and modified entries into new volumes. A patch cannot remove base
entries, so files only in the base are not reported.

```rust,no_run
use xrf_archive_pack::{ArchivePatchConfig, ArchivePatchResult, ArchivePatcher};

# fn main() -> xrf_error::XrfResult {
// The installation's volumes against its own loose gamedata.
let config: ArchivePatchConfig = ArchivePatchConfig::new("C:\\Games\\Stalker", "C:\\work\\patches", "patch_02");

let preview: ArchivePatchResult = ArchivePatcher::compare(&config)?;

println!("{} added, {} modified", preview.added.len(), preview.modified.len());

let published: ArchivePatchResult = ArchivePatcher::patch(&config)?;

println!("carried {} entries", published.get_carried_count());
# Ok(())
# }
```

- Without a `target`, an installation's archives are compared with its own loose files, and an input with no archive
  volumes is refused. `with_target` compares with a separate tree.
- Two copies are equal when size and CRC32 match. An archive records its CRC32; a loose file is read to compute one
  (`payloads_read`). `ArchivePatchOptions::with_verified_payloads` also compares the bytes.
- `include`, `ignore` and `exclude_extensions` narrow the comparison. A side with no entry in scope is refused, since
  every entry of the other side would count as a difference.
- The packer's destination rules apply, and a destination inside either side's root is refused. Write patches elsewhere,
  then deploy them where the installation loads them after its base archives.

## Headers and volume size

**Header.** Volumes get a mountable `[header]` by default (`auto_load = true`, `entry_point = $fs_root$\gamedata\`).
Keep it unless you need another: the engine treats a headerless `.db` as an encrypted Shadow of Chernobyl archive.
Packing refuses a header the engine cannot load. It needs `auto_load` and an `entry_point` that is `gamedata` or an
alias followed by a path ending in a separator.

An `.xrfdb` volume stores only the mount prefix taken from `entry_point`.
`ArchiveVolumeSettings::list_unstored_header_keys` lists the header keys it drops.

**Size cap.** `max_volume_size` limits each finished volume, counting everything in it. Unlike xrCompress's
`XRP_TARGET_SIZE`, the next file or the final table cannot push past it.

- Without a cap, a `.db` set uses `ArchiveVolumeSettings::VOLUME_SIZE_MAX` (the engine's `XRP_MAX_SIZE`), and an
  `.xrfdb` set is one volume of any size.
- For an engine fork with a higher limit, call `with_oversized_volumes(true)` before `with_max_volume_size`.
  `VOLUME_SIZE_HARD_MAX`, the most that 32-bit sizes and offsets can declare, still applies.
- A cap too small for the header, directory rows and one entry is refused before writing. A file that does not fit in an
  empty volume is refused by name with the size it needs. Raise the cap, exclude the file, or ship it loose.

## Checks

From the repository root:

```sh
cargo test --locked -p xrf-archive-pack
cargo test --locked --doc -p xrf-archive-pack
```

# xrf-ltx-project

Reads a whole tree of X-Ray LTX configs through the VFS, and verifies, formats and edits it.

[xrf-ltx](../xrf-ltx/README.md) owns the format: documents, dialects and the resolved `Ltx`. This crate's `LtxProject`
reads loose and archived configs alike through an `xrf_vfs::XraySearch`, resolves each entry point under the selected
`LtxDialect`, and checks the tree against its schemas. The crate also owns `LtxFinding`, the finding type of
the verifier, the explorer, the gamedata check and the CLI.

## Read a project

```rust,no_run
use xrf_ltx_project::LtxProject;

fn main() -> xrf_error::XrfResult {
  let project = LtxProject::open_at_path("gamedata/configs")?;
  let entry = project.config_path("system.ltx")?;
  let resolution = project.read_resolution(&entry)?;

  println!("{} resolved sections", resolution.ltx.len());

  let explained = project.resolve_explained(&entry)?;

  println!("{} sections carry field origins", explained.provenance.len());

  Ok(())
}
```

Paths inside a project are logical: lower-case engine paths with `\` separators, held as `XrayLogicalPath`.

- `config_path` converts a config name relative to the project; pass the result to `read_resolution`.
- `path_of` turns a logical path back into a file a person can open, or leaves it logical for an archived config.

### Open a project

| Function                  | Reads through                                                                      |
| ------------------------- | ---------------------------------------------------------------------------------- |
| `open_at_path[_opt]`      | One directory mounted at the logical root.                                         |
| `open_at_roots_opt`       | An `XrayRoots` search plan, mounted for this project.                              |
| `open_at_search_opt`      | A search the caller already holds, narrowed to an optional prefix such as configs. |
| `open_lean_at_search_opt` | The same, but lists nothing up front: for resolving a known root only.             |

Opening lists every `.ltx` file, reads each one's includes in parallel, and records the entry points
(`ltx_file_entries`: configs no other config includes, and one of each loop of includes that nothing else reaches).

A project opened over a search, which `search()` returns, keeps the caller's mounts and cache; parsed documents are kept
according to that VFS snapshot's cache policy.

### Resolve

- `read_resolution` resolves one root. It keeps the result only when `LtxProjectOptions::is_caching_resolutions` is on
  (off by default: a resolved modded `system.ltx` is tens of megabytes). `forget_root` drops a cached one.
- `resolve_explained` also records the origin of every field (`LtxFieldOrigin`). It is never cached.
- `system_ltx` reads the project's `system.ltx`.
- `read_full_in_search` resolves a config outside the project's prefix, such as a level's, under the project's dialect.
- `document_source` gives readers such as [xrf-ltx-inspect](../xrf-ltx-inspect/README.md) the project's documents
  through its cache and read counters.

Standard LTX is the default dialect. Pass [xrf-dltx](../xrf-dltx/README.md)'s with `LtxProjectOptions::with_dialect`;
the project keeps it for every later read.

## Change fields

`LtxTreeEditor` changes fields and sections of a tree resolved with `resolve_explained`. Each change goes into the file
that declares the section.

- `into_transaction` returns every changed file as one `XrayTransaction`, without files whose text ends up unchanged.
- Comments, order and alignment of untouched lines stay as written.
- The commit is refused when a file is archived, or when a recording search sees that a file it read has changed.
- A section it added can be changed again, and is not added twice.
- `new` refuses a tree resolved without field origins, and one resolved under DLTX, since the editor cannot choose which
  patch should hold a change.

## Format

- `check_format_all_files_opt` checks every config, archived ones included, without writing.
- `format_all_files_opt` rewrites files in place, and refuses the whole run when any config is archived.
- `LtxFilesFormatter` does the same for a list of files on disk.

All read their configs before the first write. When some do not parse, the error names each of them and nothing changes.
A cancelled run writes the ones it has read.

The options carry the job that reports progress and takes cancellation. Canonical text is that of
`xrf_ltx::Ltx::format_from_str`.

## Verify

`LtxProject::get_schemas` reads every `*.schema.ltx` of the tree together, when verification or a caller first asks for
them. [xrf-ltx-schema](../xrf-ltx-schema/README.md) describes the language. A schema file is no config: it includes
nothing, and is no entry point.

A section takes the schema that its `$schema` field names, written there or in a parent. Without one, a section named
`wounded@guard` takes `$wounded`, if a file declares it. Schemas judge resolved values, since a required field may be
inherited. A list and a tuple are split at every comma, and an optional text or list may be written empty.

Calls:

- `verify_entries` checks every entry point, in parallel on the pool installed around the caller, and reports their
  findings in the order of the entry points. `verify_entries_opt` takes the job and an optional `listener`, which
  receives an `LtxVerifyEvent::FieldChecked` for each field checked against a schema; with one, entry points are checked
  in turn.
- `verify_resolved` checks one entry the caller has already resolved, with the same rules.

Both return `findings`, one `LtxFinding` for each:

- section or field that breaks its schema, or a section that names a schema no file declares;
- issue of a schema file, from `verify_entries` only; while a schema file does not read, a section naming a schema found
  nowhere counts as skipped;
- statement the dialect reports the engine ignores;
- parent declared after its child in standard LTX, which the engine refuses to start on;
- entry point that does not resolve (the run continues past it);
- `#include` that names no file or reaches a schema file, from `verify_entries` only: once for each config that writes
  it. A mask may match nothing, and a config that the search ignores, or that a `.ts` file beside it generates, counts
  as there.

Every finding fails the verification. `outcome` says whether a cancelled run stopped early. Findings name configs by
engine path; `with_reported_paths` renders them as files on disk where they are loose.

`LtxSectionChecker` checks one resolved section, for a caller that has no project.

## Print a run

Verify and format runs return results and print nothing. `LtxRunPrinter` prints the same lines for every program that
runs one:

- `print_verify_start` and `print_verify_result` go before and after a verification; `new_listener` prints each
  checked field at verbose level, and returns `None` otherwise, so a quiet run builds no events.
- `print_format_start` and `print_format_result` go before and after a formatting run.

## Checks

Run `cargo test --locked -p xrf-ltx-project` from the repository root.

# xrf-dltx

Resolves the extended engine's DLTX patches as an `LtxDialect`, the dialect interface of
[xrf-ltx](../xrf-ltx/README.md).

DLTX lets a mod change a config without editing it: a `mod_system_*.ltx` file beside `system.ltx` overrides, deletes,
or extends sections of the tree `system.ltx` resolves. Only the extended engine reads it; the vanilla engine does not.

## Resolve a patched config

```rust,no_run
use xrf_dltx::DltxDialect;
use xrf_ltx_project::{LtxProject, LtxProjectOptions};

fn main() -> xrf_error::XrfResult {
  let options = LtxProjectOptions::default().with_dialect(DltxDialect::select(true));
  let project = LtxProject::open_at_path_opt("gamedata/configs", options)?;
  let entry = project.config_path("system.ltx")?;
  let resolved = project.read_resolution(&entry)?;

  println!("{} resolved sections", resolved.ltx.len());

  for diagnostic in &resolved.diagnostics {
    println!("[{}] {}", diagnostic.section, diagnostic.message);
  }

  Ok(())
}
```

Resolve the base entry point, such as `system.ltx`, not a patch file: under DLTX a project lists its patch files as
attachments (`LtxProject::ltx_attachments`), not entry points. Standard LTX treats a patch file as an ordinary config
and refuses to resolve it, with an error that names the DLTX option.

## Select the dialect

`DltxDialect::select(true)` returns an `Arc<dyn LtxDialect>` for DLTX, and `false` one for standard LTX. A directory
layout does not say whether patches should apply, so a program selects the dialect once, from its `--dltx` flag.
`DltxDialect` is also usable directly; it names itself `dltx`.

DLTX resolves base data differently even when no patch file exists, so never resolve as standard LTX first and apply
DLTX to the result. Differences that change values:

| Behaviour               | Standard LTX                                    | DLTX                                                    |
| ----------------------- | ----------------------------------------------- | ------------------------------------------------------- |
| Include priority        | Read order                                      | By depth: the root file beats a file it includes        |
| Inheritance             | After all includes; the game needs parent first | Lazy: forward references resolve after the full read    |
| Missing parent          | Error                                           | An empty section, with a diagnostic                     |
| Duplicate key in a file | Last line wins                                  | Lowest depth wins, then the later line                  |
| Output order            | As authored                                     | Sections sorted by name, fields by key                  |
| Provenance on request   | Declared or inherited                           | Winning file, load depth, and operation for every field |

Section names are case-folded but parent names are not, so `[a]:Base` never finds `[base]`; DLTX reports that as a
missing parent that contributes no fields.

## Patch files

- A patch for a root is `mod_<stem>_*.ltx` in the root's own directory, matched without ASCII case.
- Only the root gets patch files, not the configs it includes.
- A longer base claims the names that read as its own: with `system.ltx` and `system_foo.ltx` both present,
  `mod_system_foo_bar.ltx` patches only `system_foo.ltx`.
- Patches apply in ascending name order; the alphabetically last file wins a conflict.

Given this section in the base tree:

```ini
[wpn_base]
cost = 100
ammo_class = ammo_a, ammo_b

[wpn_ak74]:wpn_base
cost = 4000
```

a `mod_system_patch.ltx` beside `system.ltx` can override and extend it:

```ini
![wpn_ak74]
cost = 9999
>ammo_class = ammo_c
```

The resolved `wpn_ak74` has `cost = 9999` and `ammo_class = ammo_a,ammo_b,ammo_c`; `wpn_base` is unchanged. Lists are
split on commas and trimmed, so an edited list is written back without spaces.

| Statement      | Effect                                                                  |
| -------------- | ----------------------------------------------------------------------- |
| `![section]`   | Override; dropped with a diagnostic when nothing declares the section   |
| `@[section]`   | Override, creating an empty base section when nothing declares one      |
| `!![section]`  | Delete, after everything else resolves, so children keep what they took |
| `!key`         | Delete the key; a value written after it is discarded                   |
| `>key = a, b`  | Append to a comma list                                                  |
| `<key = a, b`  | Remove from a comma list                                                |
| `[section]:!p` | Remove parent `p`                                                       |

## Provenance

Plain reads record no field origins. With `LtxProject::resolve_explained`, or `LtxResolveRequest::with_provenance` on
the dialect directly, every field carries an `LtxFieldOrigin::Loaded` with the winning file, its load depth, and the
operation prefix.

## Errors

- **Diagnostics** come with a successful result and report what the engine does silently: an orphan override, a missing
  parent, a field before any section.
- **Errors** are conditions the engine refuses to start on, such as a duplicate plain section or an inheritance cycle,
  and what passes the crate's own limits: includes nested deeper than 64 configs, parents deeper than 256 sections, and
  a config included more than 1000 times.

The dialect reads documents and listings through `xrf_ltx::LtxDocumentSource`, so the same rules apply to loose files,
archives and documents in memory. It splits paths at either slash, so a host path from
`Ltx::read_from_file_with_dialect` finds its patches and includes as a VFS path does.

## Checks

Run `cargo test --locked -p xrf-dltx` from the repository root.

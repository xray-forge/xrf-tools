# xrf-ipc-typescript

Generates the TypeScript mirror of a Tauri command surface and the Rust types it carries, and checks a committed mirror
against the Rust sources.

The crate knows no particular application. The editor drives it from `bin/xrf-editor/src/ipc/bindings/generator.rs` and
writes `packages/xrf-ipc/src/`; `cargo make generate-typescript` regenerates and formats that tree.

## Generate and verify

```rust,no_run
use std::path::Path;

use xrf_error::XrfResult;
use xrf_ipc_typescript::{IpcBindingsGenerator, IpcCommandSurface, MirrorImports, SurfaceDrift};

const GENERATOR: IpcBindingsGenerator = IpcBindingsGenerator::new(MirrorImports::new("#"));

fn generate<R: tauri::Runtime>(output: &Path, surfaces: &[IpcCommandSurface<R>]) -> XrfResult {
  GENERATOR.generate(output, surfaces)
}

fn verify<R: tauri::Runtime>(committed: &Path, surfaces: &[IpcCommandSurface<R>]) -> XrfResult {
  let drift: SurfaceDrift = GENERATOR.verify(committed, surfaces)?;

  assert!(!drift.is_breaking(), "{}", drift.describe());

  Ok(())
}
```

The editor runs generation as an ignored `#[test]`, because the test harness is what links the Specta builders in.

An `IpcCommandSurface` is one plugin: its name, its `tauri_specta::Builder`, and the raw commands and bulk routes the
builder cannot hold. Those are `IpcDeclaration`s written by hand, with the TypeScript type of each argument.

`MirrorImports::new(root)` names the output directory as its modules import it: an application alias, or `#` in a
package that maps `"#/*"` to its own sources. The runtime beside the mirror must provide:

| Module           | Provides                                                         |
| ---------------- | ---------------------------------------------------------------- |
| `invoke`         | The counting `invoke`                                            |
| `raw`            | `invokeRaw`                                                      |
| `bulk/bulk-call` | `IBulkCall` (a file, because `#/*` resolves no directory barrel) |
| `signature`      | `IIpcCommandSignature`, `IIpcBulkRouteSignature`                 |

`generate` renders every module in memory, then replaces every `.ts` file in `types/` and `commands/` under `output`. A
broken invariant fails before anything is written:

- two types of one name, or type modules importing each other;
- a referenced type declared outside the workspace;
- two surfaces, or two commands or routes of a plugin, with one name;
- a module that does not parse as TypeScript, such as one with a malformed hand-written argument type;
- a builder that does not throw on error, disable serde phases and cast big integers to numbers, or that declares events,
  semantic types or constants.

`verify` writes nothing. It compares the exported declarations of both trees in a canonical form, so neither the
formatter's layout nor the order of a union's members matters. `SurfaceDrift::is_breaking` is true when a declaration
was removed or changed shape; additions are only listed in `describe`.

## What it writes

| Path                        | Contents                                                                          |
| --------------------------- | --------------------------------------------------------------------------------- |
| `types/xrf-<crate>.ts`      | Every exported type and constant one crate declares                               |
| `commands/<plugin>.ts`      | `E<Plugin>Command`, the typed commands as `<plugin>Commands`, their signatures    |
| `commands/<plugin>-raw.ts`  | The same for raw commands, only for a plugin declaring any                        |
| `commands/<plugin>-bulk.ts` | `E<Plugin>BulkRoute`, `<plugin>BulkRoutes` and their signatures, where it has any |
| `commands/signatures.ts`    | `IIpcCommandSignatures` and `IIpcBulkRouteSignatures`, every plugin's merged      |

A type goes into the module of the crate that declares it, taken from its `module_path!()`: `xrf_renderer_contract`
becomes `xrf-renderer-contract.ts`. Only `xrf_*` crates get modules.

### Command modules

Each wrapper calls its command by an enum member and carries the types Specta collected:

```ts
(arguments) => __TAURI_INVOKE<Return>(member, { arguments });
```

- Members are named after the Rust command and hold the wire name: `EJobsCommand.ATTACH = "plugin:jobs|attach"`,
  `EArchivesBulkRoute.READ_ENTRY = "archives/read_entry"`.
- Raw command wrappers call `invokeRaw` and return `Promise<ArrayBuffer>`; a raw command returns `tauri::ipc::Response`.
- Bulk routes are served outside IPC, so their wrappers return an `IBulkCall` with the route and arguments.
- `I<Plugin>CommandSignatures` maps each member to its wrapper's type and argument names, so a typed mock can key by
  member. `signatures.ts` merges these interfaces for every plugin.

### Constants

A constant marked `#[xrf_ipc::constant]` (see [xrf-ipc](../xrf-ipc/README.md)) goes into its crate's module, with its doc
comment as JSDoc. Constants are sorted by name and written before the types, and a type only a constant uses is declared
too.

| Value           | Written as                                                                                                     |
| --------------- | -------------------------------------------------------------------------------------------------------------- |
| Number          | `export const NAME: number = 4;` (an `f32` in its shortest form)                                               |
| String          | Its literal: `export const ARCHIVES_JOB_PACK = "archives.pack" as const;`                                      |
| Boolean         | `boolean`                                                                                                      |
| Object or array | Its Specta type, as a literal with bare keys: `export const ARCHIVE_READ_POLICY: ArchiveReadPolicy = { ... };` |

Generation fails, naming the constant, on:

- a value that does not serialize, or a bare `null`;
- an integer beyond ±(2^53−1) at any depth;
- a type Specta cannot name;
- two constants with one name in a module, or a constant named like an exported type.

## Enumerations

An exported Rust enum also gets a TypeScript enum `E<Type>`, so the frontend compares checked members instead of strings:

- **Variants without data** get an enum, and a union derived from it. Command parameters take the enum; returns keep the
  union, because a value received over IPC is an unchecked string.
- **Internally tagged unions** keep their object shapes and gain an enum of their tag values, declared before them. The
  other tagging styles have no tag to name and get nothing.

For `enum Shading { Flat, PerPixel }` serialized in camelCase:

```ts
export enum EShading {
  FLAT = "flat",
  PER_PIXEL = "perPixel",
}

/** Every `EShading` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type Shading = `${EShading}`;
```

Member names come from the Rust identifier, not the wire spelling: `AiCrow` gives `AI_CROW`. Two variants with one member
name fail generation. A variant's doc comment carries over to its member.

A `switch` over members does not prove itself exhaustive: end it with a default calling `assertExhaustive` from
`@xrf/types`, or a variant added in Rust compiles silently.

## Checks

Run `cargo test --locked -p xrf-ipc-typescript` from the repository root.

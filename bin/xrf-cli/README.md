# xrf-cli

The XRF command line: one binary over the workspace crates, with commands grouped by domain: `archive`, `crash`, `dds`,
`dialog`, `externs`, `icon`, `level`, `ltx`, `model`, `sound`, `sprite`, `translation`, and those that work only on X-Ray's
own files, `xray-gamedata`, `xray-gamemtl`, `xray-level`, `xray-object`, `xray-ogf`, `xray-omf`, `xray-particle`,
`xray-spawn` and `xray-thm`.

A command parses its arguments, calls a crate, prints the outcome and deposits a typed result for `--json` or
`--report`. The binary holds no format or asset rule. Commands build on `xrf-cli-core`, and each domain is
its own crate, `xrf-cli-<domain>`, which `CommandRegistry` registers.

Help leaves out one internal group, `docs`, which stays in the binary: `docs describe` writes every command as JSON, from
which the documentation site makes its CLI reference, and `cargo make generate-docs` runs it.

## GPU

`icon` and `level` draw with the renderer and need a GPU, but no display.

`xray-level compile` and `xray-gamedata compile` trace light, detail and AI map rays with GPU ray queries when the
machine supports them, and on the CPU otherwise. They use D3D12 when DXC's `dxcompiler.dll` is in the `bin/` directory
beside the CLI, as the Windows release ships it, and Vulkan otherwise.

No other command starts a GPU.

## Features

A normal build has every command. These two are for profiling:

- `tracy`: records every crate's zones in a Tracy capture; build with the `tracy` profile.
- `tracy-memory`: adds every allocation and its call stack to `tracy`, to find what holds memory; not for timing.

## Exit codes

| Code | Meaning                                                               |
| ---- | --------------------------------------------------------------------- |
| `0`  | Success                                                               |
| `1`  | The command failed, such as on an unreadable input or a refused write |
| `2`  | Usage error from clap                                                 |
| `3`  | A check judged its content and found a problem                        |

A failing run still writes its JSON report, except on a usage error.

## Checks

Run `cargo make check-cli` from the repository root for every CLI crate's tests and Clippy. `cargo make generate-docs`
regenerates the description of the commands for the documentation site; a test fails while it is out of date.

# xrf-cli

The XRF command line: one binary over the workspace crates, grouped by domain (`archive`, `dds`, `dialog`, `docs`,
`externs`, `gamedata`, `gamemtl`, `level`, `ltx`, `object`, `ogf`, `omf`, `particle`, `spawn`, `sprite`, `thm`,
`translation`). It holds no format or asset rule of its own: a command parses its arguments, calls a crate, tells a
person what happened and deposits a typed result for `--json` or `--report`.

This package is the binary alone. What every command builds on is `xrf-cli-core` (`../core`), and each domain is its
own crate, `xrf-cli-<domain>` under `../commands`, which this binary registers.

## Features

- `gpu` (default): `level compile --backend gpu` traces the light, details and AI map rays with GPU ray queries, on
  D3D12 where DXC's `dxcompiler.dll` sits beside the CLI and on Vulkan otherwise. Build with `--no-default-features`
  for a CLI that links no graphics code.
- `tracy`: records every crate's zones in a Tracy capture; build with the `tracy` profile.
- `tracy-memory`: `tracy` plus every allocation and its call stack, for finding what holds memory; not for timing.

## Layout

- `application`: clap assembly and dispatch. It builds the root command with the reporting flags, resolves the output
  a command writes through, runs the matched command and turns its result into an exit code and an envelope.
- `command_registry`: `CommandRegistry`, every domain's `CommandGroup` in the order help lists them, for dispatch and
  for `docs generate`.
- `docs`: the `docs` domain, which needs every group and so lives with the binary.

## Exit codes

`0` success, `1` the command's own failure (an unreadable input, a refused write), `2` a usage error from clap, `3` a
check that judged content and found something.

## Checks

Run `cargo test -p xrf-cli -p xrf-cli-core -p "xrf-cli-*"` from the repository root for every CLI crate. `cargo make doc-cli` writes the generated command reference to
`target/doc-commands`.

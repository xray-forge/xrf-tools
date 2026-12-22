# xrf-cli

The XRF command line: one binary over the workspace crates, its commands grouped by domain (`archive`, `dds`, `dialog`,
`docs`, `externs`, `gamedata`, `gamemtl`, `icon`, `level`, `ltx`, `object`, `ogf`, `omf`, `particle`, `spawn`,
`sprite`, `thm`, `translation`). A command parses its arguments, calls a crate, tells a person what happened and
deposits a typed result for `--json` or `--report`. The binary holds no format or asset rule of its own.

This package is the binary alone. Every command builds on `xrf-cli-core`, and each domain but `docs` is its own crate,
`xrf-cli-<domain>`, which the binary registers.

## Layout

- `application`: assembles the clap command from the registered domains and the reporting flags, resolves where output
  goes, runs the matched command, and turns its outcome into an exit code and the machine-readable envelope. It is the
  only place a run exits, so a failing run still reports itself when JSON was asked for.
- `command_registry`: `CommandRegistry`, every domain's `CommandGroup` in the order help lists them, for dispatch and
  for `docs generate`.
- `docs`: the `docs` domain. `docs generate` writes the Markdown reference of every command into a directory, and with
  `--check` fails when the pages there have drifted from it. It reads every group, so it lives with the binary.

## GPU

`icon` draws with the renderer and needs a GPU, but no display.

`level compile` and `gamedata compile` trace light, detail and AI map rays with GPU ray queries when the machine
supports them, and on the CPU otherwise. They use D3D12 when DXC's `dxcompiler.dll` sits in the `bin/`
beside the CLI, as the Windows release ships it, and Vulkan otherwise.

No other command starts a GPU.

## Features

A normal build has every command. These two are for profiling:

- `tracy`: records every crate's zones in a Tracy capture; build with the `tracy` profile.
- `tracy-memory`: `tracy` plus every allocation and its call stack, for finding what holds memory; not for timing.

## Exit codes

`0` success, `1` the command's own failure (an unreadable input, a refused write), `2` a usage error from clap, `3` a
check that judged content and found something.

## Checks

Run `cargo make check-cli` from the repository root for every CLI crate's tests and Clippy. `cargo make doc-cli` writes
the generated command reference to `target/doc-commands`.

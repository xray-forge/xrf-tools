# xrf-cli-core

What every `xrf-cli` command domain builds on: the argument groups, the command contract, the machine-readable report,
terminal output, and the packed-file commands two domains share. The binary assembles the domains over it; a domain
crate depends on it and on `crates/`, never on another domain.

## Layout

- `arguments`: the argument groups commands declare and read back, each a type with `declare` and `of`: the input,
  layered roots with `--source` and `--prefix`, `--jobs`, `--dltx`, `--engine`, `--refuse-links`, and the global
  reporting flags.
- `command`: `GenericCommand`, the contract every command is written against; `CommandInput`, the one positional
  argument naming what a command reads; `CommandContext`, what a command is handed beyond its arguments (where its
  output goes, the binary's build, the result it deposits); `CommandError`, which maps a failure to exit code 1 and a
  failed check to 3; and `CommandGroup`, the domain a command is registered in.
- `host_walk`: the files of one kind below a host path, each directory a sweep could not walk kept as an error so a
  sweep never passes over files it did not see.
- `logging`: the process logger, configured from `RUST_LOG`.
- `packed_file`: the `pack`, `unpack`, `repack`, `re-unpack` and `verify` commands, written once over
  `PackedFileFormat`: a file the game reads packed into one binary and the tools unpack into a directory of text files.
  The `particle` and `spawn` domains implement it on a type of their own.
- `report`: the envelope a run writes for machines and where it goes, and `ReportVerdict`, which prints what a check
  report found and turns it into the command's outcome, alike for every verify command.
- `reports`: report shapes several commands share: a file conversion, and a declared source that could not be mounted.
- `terminal`: what reaches a person at the terminal: the output streams, the job a long command reports progress
  through, how a mount reads, what a set of sources holds twice or cannot reach, and how a printed command line quotes
  its arguments.

## Features

- `testing`: `command::command_testing`, which drives a command the way dispatch does, for the domain crates' tests.

## Checks

Run `cargo test -p xrf-cli-core` from the repository root.

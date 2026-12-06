# xrf-cli-core

What every `xrf-cli` command domain builds on, belonging to no domain of its own. The binary assembles the domains over
it; a domain crate depends on it and on `crates/`, never on another domain.

## Layout

- `arguments`: the argument groups commands declare and read back, each a type with `declare` and `of`.
- `command`: `GenericCommand`, the contract every command is written against; `CommandContext`, what a command is handed
  beyond its arguments (where its output goes, the binary's build, the result it deposits); `CommandError` and
  `CommandGroup`, the domain a command is registered in.
- `host_walk`: the files of one kind below a host path, unwalkable directories kept as errors.
- `logging`: the process logger.
- `packed_file`: the `pack`, `unpack`, `repack`, `re-unpack` and `verify` commands, written once over
  `PackedFileFormat`, which a domain implements on a type of its own.
- `report`: a run's machine-readable envelope, where it goes, and `ReportVerdict`, which turns a check report into
  console lines and an exit code.
- `reports`: report shapes several commands share.
- `terminal`: the terminal's output streams, the job long commands report progress through, and how a mount or an
  unreachable file is described.

## Features

- `testing`: `command::command_testing`, which drives a command the way dispatch does, for the domain crates' tests.

## Checks

Run `cargo test -p xrf-cli-core` from the repository root.

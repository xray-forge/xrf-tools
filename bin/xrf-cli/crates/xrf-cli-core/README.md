# xrf-cli-core

Foundation of the `xrf-cli` command domains: the command contract, shared argument groups, terminal output and
machine-readable reports. The binary assembles the domains; a domain crate depends on this crate and on `crates/`,
never on another domain.

## Write a command

- Implement `GenericCommand`: its operation name, its `CommandInput` (the one positional argument), its named
  arguments, and `execute`. A domain registers its commands in a `CommandGroup`.
- Declare shared flags with the types of `arguments`, each with `declare` and `of`: `--source` and `--prefix` for
  layered roots, `--root` for those under an input that is one tree, `--jobs`, `--dltx`, `--engine` and
  `--refuse-links`. The reporting flags are global, so a command never declares them.
- Print through `CommandContext::get_output` and deposit the structured result with `CommandContext::set_result`.
- Return a `CommandError`: exit code 1 for a failure to run, 3 for a check that judged its input invalid. A verify
  command prints its findings and gets its outcome from `ReportVerdict`.
- Take a `CliJob` handle for progress, and walk host files with `HostWalk`, which keeps an error for each directory it
  could not read.

A domain with a packed file, such as `particle` and `spawn`, implements `PackedFileFormat` and gets the `pack`,
`unpack`, `repack`, `re-unpack` and `verify` commands.

`setup_logger` configures the process logger from `RUST_LOG`.

## Features

- `testing`: `command::command_testing`, which runs a command as the CLI does, for the domain crates' tests.

## Checks

Run `cargo test -p xrf-cli-core` from the repository root.

# xrf-cli-particle

The `particle` commands of `xrf-cli`, over particle libraries (`particles.xr`): `find`, `info`, `inspect`, `list`,
`pack`, `unpack`, `repack`, `re-unpack`, `verify`. The format work is `xrf-particles`'s; this crate owns what only the
CLI does with them: each command's arguments, its sweeps, checks and fixes, what it tells a person, and the typed result
it deposits for `--json` or `--report`. The packed-file commands are `xrf-cli-core`'s, registered over this crate's
format type as `xrf-cli-spawn` registers its own.

## Layout

- `particle_group.rs`: `ParticleGroup`, the domain as the binary registers it.
- One folder per command (`find/`, `info/`, `inspect/`, `list/`), holding `command.rs`, its `report.rs` and the report's
  nested shapes.
- `particles_file_format.rs`: A particle library as the shared packed-file commands read and write it.
- `particles_file_input.rs`: A `particles.xr` as a command's input.
- `particle_names.rs`: how the particle commands compare names a person types with names a library holds, alike in every
  command.
- `tests` and `fixtures`: the synthetic files the command tests share.

## Checks

Run `cargo test -p xrf-cli-particle` from the repository root.

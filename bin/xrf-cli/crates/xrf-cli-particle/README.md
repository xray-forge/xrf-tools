# xrf-cli-particle

The `particle` commands of `xrf-cli`, over particle libraries (`particles.xr`). `list` lists the effects and groups a
library holds, `find` finds the effects drawing with a texture or shader or running an action and the groups playing an
effect, `inspect` explains one effect or group, and `info` prints what a library holds. `pack`, `unpack`, `repack`,
`re-unpack` and `verify` are the shared packed-file commands of `xrf-cli-core`, registered over this crate's format
type. Reading and writing libraries are `xrf-particles`'s work; this crate owns the arguments, the reports and how names
are matched.

## Layout

- `particle_group.rs`: `ParticleGroup`, the domain as the binary registers it.
- One directory per command of its own (`find/`, `info/`, `inspect/`, `list/`), each holding `command.rs` and
  `report.rs` with its nested shapes.
- `particles_file_format.rs`: a particle library as the shared packed-file commands read and write it.
- `particles_file_input.rs`: a `particles.xr` as a command's input, and its opening.
- `particle_names.rs`: how every particle command matches a name a person types against the library, as the engine
  compares them: in any case, with either slash, and a texture without its extension.
- `tests` and `fixtures`: the tests of the packed-file commands over a library, and the synthetic library every
  command test shares.

## Checks

Run `cargo test -p xrf-cli-particle` from the repository root.

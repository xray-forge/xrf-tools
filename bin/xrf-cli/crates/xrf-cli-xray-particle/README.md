# xrf-cli-xray-particle

The `xray-particle` commands of `xrf-cli`, for particle libraries (`particles.xr`).

| Command   | Purpose                                                                         |
| --------- | ------------------------------------------------------------------------------- |
| `list`    | Lists the effects and groups of a library                                       |
| `find`    | Finds effects by texture, shader or action, and groups by the effects they play |
| `inspect` | Explains one effect or group                                                    |
| `info`    | Prints a summary of a library                                                   |

`pack`, `unpack`, `repack`, `re-unpack` and `verify` are the shared packed-file commands of `xrf-cli-core`.

Names are compared as the engine compares them: in any case and with either slash. A texture is compared without its
extension.

`xray-particles` reads and writes libraries. This crate owns the arguments, the reports and the name comparison.

## Checks

Run `cargo test -p xrf-cli-xray-particle` from the repository root.

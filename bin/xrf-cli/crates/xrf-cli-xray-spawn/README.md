# xrf-cli-xray-spawn

The `xray-spawn` commands of `xrf-cli`, for a game's `all.spawn` and a level's spawn list (`level.spawn`).

| Command | Purpose                                                                               |
| ------- | ------------------------------------------------------------------------------------- |
| `build` | Builds a game spawn from the levels of a gamedata root; equal levels give equal files |
| `info`  | Prints a summary of a spawn file                                                      |

`pack`, `unpack`, `repack`, `re-unpack` and `verify` are the shared packed-file commands of `xrf-cli-core`. The file or
the unpacked directory decides which kind of spawn it is. Unpacking a level's spawn list also reports the number of
objects written typed and verbatim.

`xray-spawn` reads and writes spawn files, and `xray-spawn-builder` builds them. This crate owns the arguments and the
reports.

## Checks

Run `cargo test -p xrf-cli-xray-spawn` from the repository root.

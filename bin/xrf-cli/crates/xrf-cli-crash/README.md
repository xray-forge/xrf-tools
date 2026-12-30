# xrf-cli-crash

The `crash` commands of `xrf-cli`, for the reports that `xrf-game` leaves when it crashes.

| Command | Purpose                                                             |
| ------- | ------------------------------------------------------------------- |
| `info`  | Prints the calls that led to a crash, by the minidump of its report |

`info` takes a report's directory or a `.dmp` file. It prints the thread that crashed, panicked or froze.
`--threads` prints every thread, as does a dump that names none, and `--json` always holds every thread.

`--symbols` names the directory of the crashed build's extracted symbols archive. Without it, only a build still at the
path it crashed from is named. Symbols of another build are never used: the command warns and prints addresses.

A frame marked `a guess` was found by searching the stack's memory, and may be left over from an earlier call. A Windows
dump gives many without the `.exe`, so keep it with its `.pdb`, under its own name.

`xrf-minidump` reads the dump and names its calls. This crate owns the arguments and the printed text.

## Checks

Run `cargo test -p xrf-cli-crash` from the repository root.

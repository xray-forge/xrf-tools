# Installation

Each program is a separate archive in the
[nightly release](https://github.com/xray-forge/xrf-tools/releases/tag/nightly). There is no installer.

| Program | Windows                      | Linux                      |
| ------- | ---------------------------- | -------------------------- |
| CLI     | `xrf-cli-windows-x64.zip`    | `xrf-cli-linux-x64.tar.gz` |
| Editor  | `xrf-editor-windows-x64.zip` | Not available              |
| Game    | `xrf-game-windows-x64.zip`   | Not available              |

Archives with `-dev` in the name are development builds. They are newer but slower than the optimized builds in the
table, which are made less often.

## Extract the archives

Extract the CLI and the editor to any directory. All three programs can share one directory.

By default, the game reads the game files in its own directory. To keep it elsewhere, start it with the
[`--root` option](/game/#game-files).

## Check the CLI

Open a terminal in the directory with `xrf-cli` and print its version:

```powershell
./xrf-cli --version
```

The output starts with `xrf-cli` and the version number, followed by the details of the build.

## Run from any directory

The examples on this site start the programs by name, as in `xrf-cli --version`. For that, add their directory to the
`PATH` environment variable. Without it, open a terminal in that directory and put `./` before the name.

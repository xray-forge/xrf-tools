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

All programs need a 64-bit processor with AVX2 and FMA, which most Intel processors have since 2013 and most AMD
processors since 2015. On an older one they stop with a message.

## Extract the archives

Extract the archives to any directory. All three programs can share one directory.

The game also needs [game data](/game/getting-started), which its archive does not contain.

## Check the CLI

Open a terminal in the directory with `xrf-cli` and print its version:

```powershell
./xrf-cli --version
```

The output starts with `xrf-cli` and the version number, followed by the details of the build.

## Run from any directory

The examples on this site start the programs by name, as in `xrf-cli --version`. For that, add their directory to the
`PATH` environment variable. Without it, open a terminal in that directory and put `./` before the name.

## Update or remove

To update a program, close it and extract the new archive over the old files. The editor and the game keep your files
in `appdata`, which the archives do not contain.

To remove the programs, delete their directory. Copy the game's [saves](/game/files#where-files-are-kept) from
`appdata` first if you want to keep them.

# CLI

`xrf-cli` checks, converts, packs and builds X-Ray game files from a terminal or a script.

## Usage

Commands are grouped by the kind of file they work on. The examples start `xrf-cli` by name, which needs its directory
[in `PATH`](/start/installation#run-from-any-directory).

```powershell
xrf-cli <group> <command> [options]
```

Add `--help` to a group to list its commands, or to a command to list its options:

```powershell
xrf-cli archive --help
xrf-cli archive pack --help
```

## Validation

`gamedata` is the directory with the unpacked files of a game or a mod. The `gamedata` group checks, lists, compares,
decompiles and compiles the whole directory. To check it, run:

```powershell
xrf-cli gamedata verify ./gamedata
```

The [exit code](#exit-codes) tells whether the check passed.

Many groups also have a `verify` command for their own kind of file, such as `ltx verify` for configs.

## Archives

| Group     | Purpose                                                     |
| --------- | ----------------------------------------------------------- |
| `archive` | List, search, check, extract, unpack and pack game archives |

## Configs, dialogs and translations

| Group         | Purpose                                                              |
| ------------- | -------------------------------------------------------------------- |
| `ltx`         | List, search, inspect, format and check LTX configs                  |
| `dialog`      | List, search and inspect dialogs                                     |
| `translation` | Create, convert, build, format and check translations                |
| `externs`     | Export the script functions that TypeScript code declares for a game |

## Models, textures and icons

| Group      | Purpose                                                   |
| ---------- | --------------------------------------------------------- |
| `ogf`      | Inspect, check, repair and patch models                   |
| `omf`      | Inspect, copy, filter, rename and repack model animations |
| `object`   | Compile, decompile and check editable SDK objects         |
| `dds`      | Inspect, convert and crop textures, and create bump maps  |
| `thm`      | Inspect, write and edit texture descriptors               |
| `gamemtl`  | Inspect the library of game materials                     |
| `icon`     | Render inventory icons from models                        |
| `sprite`   | Pack, unpack and check icon sheets                        |
| `particle` | List, inspect, check, unpack and pack particle effects    |

## Levels

| Group   | Purpose                                                                 |
| ------- | ----------------------------------------------------------------------- |
| `level` | Inspect, check, decompile, build and compile levels                     |
| `spawn` | Inspect, check, unpack, pack and build the objects placed on the levels |

## Diagnostics

| Group   | Purpose                                                   |
| ------- | --------------------------------------------------------- |
| `crash` | Print the calls that led to a crash of the [game](/game/) |

## Automation

Two options write a report of the run as JSON:

- `--json` writes it to standard output and moves other messages to standard error;
- `--report <PATH>` writes it to a file.

### Exit codes

| Code | Meaning                                           |
| ---- | ------------------------------------------------- |
| 0    | The command succeeded, or the check passed        |
| 1    | The command failed, or the check could not finish |
| 2    | The command line was invalid, and nothing ran     |
| 3    | The check finished and found problems             |

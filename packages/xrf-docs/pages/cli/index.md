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

`gamedata` is the directory with the unpacked files of a game or a mod. To check all of it, run:

```powershell
xrf-cli xray-gamedata verify ./gamedata
```

The [exit code](#exit-codes) tells whether the check passed. [Check gamedata](/cli/guides/check-gamedata) shows how to
read what it finds.

Many groups also have a `verify` command for their own kind of file, such as [`ltx verify`](/cli/ltx/verify) for
configs.

<!-- @reference -->

## Automation

Two of the [options every command takes](/cli/shared-options) write a report of the run as JSON:

- [`--json`](/cli/shared-options#json) writes it to standard output and moves other messages to standard error;
- [`--report <PATH>`](/cli/shared-options#report) writes it to a file.

[Use the CLI in scripts](/cli/guides/reports) shows what a report contains and how to read it.

### Exit codes

| Code | Meaning                                           |
| ---- | ------------------------------------------------- |
| 0    | The command succeeded, or the check passed        |
| 1    | The command failed, or the check could not finish |
| 2    | The command line was invalid, and nothing ran     |
| 3    | The check finished and found problems             |

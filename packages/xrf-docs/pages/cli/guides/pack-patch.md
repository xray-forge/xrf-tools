# Make a patch

A patch is an archive with only the files that a mod adds or changes. The game loads it over its own archives, which
stay as they are. [`archive pack-patch`](/cli/archive/pack-patch) finds these files and packs them.

## Pack the changes in a game

If you made the changes in the `gamedata` directory of an installed game, name the game:

```powershell
xrf-cli archive pack-patch C:\Games\Anomaly --dest ./patch --name mypatch
```

```txt
Patched 1 file(s) into 1 volume(s) in 8 ms
Summary: 0 added, 1 modified, 1 unchanged, 1 payload(s) read to decide
Size: 20.1 KB carried, 6.77 KB written
```

The command compares `gamedata` with the archives of the game. Files that are the same as in the archives are left out.
`--dest` must be outside the game.

## Pack changes from another directory

If your files are in a directory of their own, name it with `--target`:

```powershell
xrf-cli archive pack-patch C:\Games\Anomaly --target C:\Work\my-mod\gamedata `
  --dest ./patch --name mypatch
```

Name the directory that has `configs`, `textures` and so on directly in it. If you name the one above it, the paths in
the patch are wrong and the game does not find the files.

## See the changes first

[`--dry-run`](/cli/archive/pack-patch#dry-run) compares and writes no patch. Together with `--report`, it gives a list
of all changed files:

```powershell
xrf-cli archive pack-patch C:\Games\Anomaly --dry-run --report ./changes.json
```

Limit the comparison with `--include configs`, `--ignore configs\debug` or `--exclude-extension '*.txt'`. Each can be
repeated.

Files count as the same when their size and checksum are. To compare their contents too, add
[`--verify-payload`](/cli/archive/pack-patch#verify-payload).

## Install the patch

Copy the archives to a directory that the game loads after its own archives, usually `db\patches`. The game's
`fsgame.ltx` lists these directories: a later one comes before an earlier one.

- A file in the player's `gamedata` directory still comes before the same file in a patch. If players may have one, tell
  them to delete it.
- A patch cannot remove a file of the game, only replace it.

To see which file wins after you installed it, [list the game's files](/cli/guides/find-files).

# Make a patch

A patch is an archive with only the files that a mod adds or changes. The game loads it over its own archives, which
stay as they are. [`archive pack-patch`](/cli/archive/pack-patch) finds these files and packs them.

## Pack the changes in a game

If you made the changes in the `gamedata` directory of an installed game, name the directory of the game, the one with
`fsgame.ltx`:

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
repeated. Unlike [`archive pack`](/cli/guides/pack-archives#files-that-are-left-out), a patch also gets notes and other
files that the game does not need, so look for them in the list.

Files count as the same when their size and checksum are. To compare their contents too, add
[`--verify-payload`](/cli/archive/pack-patch#verify-payload).

## Install the patch

Copy the archives to the directory the game has for patches: `db\patches` in Anomaly, `patches` in Call of Pripyat. For
another game, look for `$arch_dir_patches$` in its `fsgame.ltx`. That file lists the directories in the order the game
reads them, and of two files with one path, the game uses the one it reads last.

Then check that the game would use the file from the patch:

```powershell
xrf-cli xray-gamedata list C:\Games\Anomaly --prefix configs\system.ltx --shadowed
```

```txt
  configs\system.ltx [C:\Games\Anomaly\db\patches\mypatch.db (archive)]
1 entry(ies) are shadowed:
  configs\system.ltx hidden in [C:\Games\Anomaly\db\configs\configs.db0 (archive)]
```

If it names another file, the reason is one of these:

- Another patch in the same directory has the file too. The archive whose name comes last in the alphabet wins, so give
  yours a later name.
- An archive in a directory that the game reads later has the file, such as one in Anomaly's `db\addons`.
- The file is in the `gamedata` directory of the game, which always comes before a patch. This is so in the game you
  made the patch from. If players may have such a file, tell them to delete it.

A patch cannot remove a file of the game, only replace it. [Find where a file comes from](/cli/guides/find-files)
explains the list.

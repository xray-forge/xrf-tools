# Find where a file comes from

An installed game can hold several files of the same path: one in an archive of the game, one in the archive of a patch
and one in `gamedata`. The engine uses only one of them. [`xray-gamedata list`](/cli/xray-gamedata/list) shows which,
without starting the game.

## Look up a file

`--prefix` limits the list to a file or a directory:

```powershell
xrf-cli xray-gamedata list C:\Games\Anomaly --prefix configs\system.ltx
```

```txt
Listing C:\Games\Anomaly
  directory C:\Games\Anomaly\gamedata (gamedata)
  archive C:\Games\Anomaly\db\mods (mods)
  archive C:\Games\Anomaly\db\configs (configs)
  configs\system.ltx [C:\Games\Anomaly\db\configs\configs.db0 (archive)]
1 asset(s) across 8 mount(s) in 67 ms
```

The first lines are the places the engine looks in, the most important first; this example shows only some of Anomaly's.
Below them, each file has the archive or directory it comes from in brackets.

## See which files are hidden

`--shadowed` also lists the files that are never used because a more important place has one of the same path. This shows
what a mod replaces:

```powershell
xrf-cli xray-gamedata list C:\Games\Anomaly --prefix configs --shadowed
```

```txt
2 entry(ies) are shadowed:
  configs\axr_options.ltx hidden in [C:\Games\Anomaly\db\configs\configs.db0 (archive)]
  configs\cache_dbg.ltx hidden in [C:\Games\Anomaly\db\configs\configs.db0 (archive)]
```

The place in brackets is where the hidden file is, not the one that replaces it. Being hidden is not an error. It is how patches and mods work. The command warns only about two files of one path in the
same place, because then nothing decides which of them counts. The archives of Anomaly itself have a few such files.

## Get the whole list

The console shows at most 40 files. The report has all of them:

```powershell
xrf-cli xray-gamedata list C:\Games\Anomaly --prefix textures --report ./files.json
```

An archive that cannot be opened is named in a warning, and its files are missing from the list.

## Look at a directory alone

If the directory you name lies inside an installed game, the command lists the whole game. To list the files of the
directory and nothing else, add `--source directory`:

```powershell
xrf-cli xray-gamedata list ./gamedata --source directory
```

`--loose` keeps the whole game but leaves out what is in archives.

You can name several directories to see how they combine, such as a mod over a game. The first one wins:

```powershell
xrf-cli xray-gamedata list ./my-mod ./gamedata --source directory --shadowed
```

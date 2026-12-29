# Pack archives

[`archive pack`](/cli/archive/pack) packs a `gamedata` directory into archives that the game loads, as the SDK's
xrCompress does. To distribute only the files you changed, [make a patch](/cli/guides/pack-patch) instead.

## Pack and check

```powershell
xrf-cli archive pack ./gamedata --dest ./db --name gamedata
xrf-cli archive verify ./db
```

```txt
Packed 2235 file(s) into 1 volume(s) in 127 ms
Summary: 2015 compressed, 105 stored, 115 aliased, 4 skipped
Size: 14.8 MB source, 4.12 MB written
```

- One archive is named `gamedata.db`. If the files need more than one, they are named `gamedata.db0`, `gamedata.db1` and
  so on. An archive holds up to 1900 MB; [`--max-size`](/cli/archive/pack#max-size) sets a lower limit.
- Files of the kinds the engine expects compressed are compressed, and the others stored as they are.
  [`--store`](/cli/archive/pack#store) compresses nothing.
- Some files are left out, and their number is printed as "skipped". A warning follows if textures are among them. See
  [which ones](#files-that-are-left-out) before you publish a mod.
- `--dest` cannot be inside `gamedata`, because the next run would pack the archives too.

## Files that are left out

The command leaves out the same files as xrCompress. That suits the original games, but a mod can need some of these
files, such as its own terrain textures. A warning says how many `.dds` textures were left out:

```txt
The skip list left out 13 texture(s), which a mod may need. --verbose names them, and --no-skip-list packs them.
```

| Files                            | Left out                                                                                            |
| -------------------------------- | --------------------------------------------------------------------------------------------------- |
| Textures                         | All in `textures/lod` and `textures/det`                                                            |
| Terrain, `textures/terrain`      | `terrain_*`, except `.thm` files and names that end in `_mask`                                      |
| Normal maps                      | Files whose name ends in `_nmap`, except `water_flowing_nmap`                                       |
| By extension                     | `.txt`, `.tga`, `.smf`, `.old`, `.rc`, `.sln`, `.vcproj`, and extensions that start with `~` or `_` |
| Left over from compiling a level | `build.aimap`, `build.cform`, `build.details`, `build.prj` and `do_light.ltx`                       |
| Archives inside `gamedata`       | All                                                                                                 |

`--verbose` names every file that is left out:

```txt
Skipped: textures\terrain\terrain_escape_lod_textures.dds (skip list)
```

If the mod needs one of them, pack everything with [`--no-skip-list`](/cli/archive/pack#no-skip-list), and leave out
yourself what players do not need:

```powershell
xrf-cli archive pack ./gamedata --dest ./db --name gamedata `
  --no-skip-list --exclude-extension '*.txt'
```

## Pack a part of the files

Name the directories and files to pack, relative to `gamedata`:

```powershell
xrf-cli archive pack ./gamedata --dest ./db --name configs `
  --include-directory configs --include-directory spawns `
  --include-file gamemtl.xr --exclude-extension '*.txt'
```

[`--exclude-directory`](/cli/archive/pack#exclude-directory) leaves a directory out. The options that end in `-shallow`
concern only the files directly in a directory, not those in directories below it.

### Keep the choice in a file

To use the same choice again, write it to a file and name the file with `--config`. It replaces the options above, and
cannot be combined with them.

::: code-group

```ini [pack.ltx]
[options]
exclude_exts = *.txt,*.json

[include_folders]
configs = true
scripts = true

[include_files]
gamemtl.xr

[header]
auto_load = true
entry_point = $fs_root$\gamedata\
```

```json [pack.json]
{
  "excludeExtensions": ["*.txt", "*.json"],
  "includeFiles": ["gamemtl.xr"],
  "includeDirectories": [
    { "path": "configs", "isRecursive": true },
    { "path": "scripts", "isRecursive": true }
  ],
  "header": [
    { "key": "auto_load", "value": "true" },
    { "key": "entry_point", "value": "$fs_root$\\gamedata\\" }
  ]
}
```

:::

```powershell
xrf-cli archive pack ./gamedata --dest ./db --name gamedata --config ./pack.ltx
```

The `.ltx` file has the format of xrCompress. In `[include_folders]` and `[exclude_folders]`, `true` means the directory
with everything below it, and `false` only the directory itself. `.\` is the packed directory.

## Name the author

An archive has a header, which tells the engine to load it and where its files belong. The command writes one that is
right for `gamedata`. Add your own entries with `--header`:

```powershell
xrf-cli archive pack ./gamedata --dest ./db --name gamedata `
  --header 'creator="My Mod"' --header 'link="www.moddb.com/mods/my-mod"'
```

The engine ignores entries such as `creator`, `link`, `level_name` and `level_ver`; they are for people who open the
archive.

Put a value with spaces, `;` or `//` in double quotes. The engine would read it differently without them, so the command
refuses it and says what the engine would read.

## Replace archives

The command does not replace archives of the same name. It is safest to pack into a new directory, check the result and
then exchange the directories.

::: warning `--force` cannot be undone

`--force` replaces the archives while it packs. If it fails halfway, the old ones are lost. If the old set had more
archives than the new one, the extra ones stay and the game loads them too, so delete them yourself.

:::

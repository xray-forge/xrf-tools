# Edit a spawn

A spawn file lists the objects of the world with their positions and settings. You can convert it to text, change it and
convert it back, for example to move an item or to give a character other logic.

[Building the spawn](/cli/guides/build-spawn) from the levels replaces such changes. If you build it, change the levels
instead.

## Convert to text and back

```powershell
xrf-cli xray-spawn unpack ./gamedata/spawns/all.spawn --dest ./all_spawn
```

| File                                                   | Contents                                            |
| ------------------------------------------------------ | --------------------------------------------------- |
| `alife_spawns.ltx`                                     | All objects: characters, items, anomalies, areas    |
| `artefact_spawns.ltx`                                  | The places where anomalies create artefacts         |
| `patrols.ltx`, `patrol_points.ltx`, `patrol_links.ltx` | Patrols                                             |
| `graphs_*`                                             | The graph on which characters travel between levels |
| `header.ltx`                                           | The version and the ID that saved games refer to    |

If the directory exists, the command stops. `--force` replaces it, with all your changes in it.

After your changes:

```powershell
xrf-cli xray-spawn pack ./all_spawn --dest ./all.spawn
xrf-cli xray-spawn verify ./all.spawn
```

A file that you unpack and pack without changes stays the same, byte for byte.

`xray-spawn verify` only tells whether the file can be read. To check that its objects fit the configs, copy it to
`gamedata` and run:

```powershell
xrf-cli xray-gamedata verify ./gamedata --checks spawns
```

Then start a new game: a saved game has its own copy of the objects.

## Change an object

Each object is a section of `alife_spawns.ltx`. Find it by its `name`. These fields are changed most often:

| Field                  | Meaning                                                        |
| ---------------------- | -------------------------------------------------------------- |
| `section`              | The section in the configs that describes it, such as `medkit` |
| `position`             | Its place, in metres. It can only move within its level        |
| `abstract.custom_data` | Its own settings, such as the logic of a character, as Base64  |

To read `abstract.custom_data`, copy its value into this PowerShell script, which writes it to a text file:

```powershell
$base64 = '<value>'.Replace('-', '+').Replace('_', '/')
$base64 += '=' * (-$base64.Length -band 3)
[IO.File]::WriteAllBytes("$PWD\custom_data.txt", [Convert]::FromBase64String($base64))
```

The text is like a config:

```ini
[logic]
cfg = scripts\actor_inventory_box.ltx
```

Often the text only names the config with the logic, as here. Then change that config instead. Otherwise change the text
and turn it into a value again:

```powershell
$bytes = [IO.File]::ReadAllBytes("$PWD\custom_data.txt")
[Convert]::ToBase64String($bytes).TrimEnd('=').Replace('+', '-').Replace('/', '_')
```

To add an object, copy a section and give it a new number and `name`. If its settings have a `story_id`, change that
too: two objects cannot have the same one. To remove an object, delete its section. In both cases, set `objects` in
`header.ltx` to the new number of objects, or `xray-spawn pack` stops:

```txt
Spawn file objects: expected 6464 items, found 6463
```

An object can only have a section of the original games, Call of Chernobyl or Anomaly. For an item that your mod adds,
`xray-spawn pack` stops with `Unknown ALife object section`. Put it on the level and
[build the spawn](/cli/guides/build-spawn) instead.

## The spawn of a level

Each level has a file of its own, `level.spawn`, with the objects of that level. `xray-spawn build` puts these files
together. The same commands work on it:

```powershell
xrf-cli xray-spawn info ./gamedata/levels/jupiter/level.spawn
xrf-cli xray-spawn unpack ./gamedata/levels/jupiter/level.spawn --dest ./jupiter_spawn
```

`info` counts the objects of each kind, and `unpack` writes them to `level_spawns.ltx`.

Levels from Shadow of Chernobyl have objects in an older format that the CLI cannot read. You can see their name and
position, but the rest is under `payload` as encoded data, and `reason` says why. Such an object is packed again as it
was.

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

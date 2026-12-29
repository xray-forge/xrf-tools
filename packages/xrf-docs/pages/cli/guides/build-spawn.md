# Build the game's spawn

The file `spawns/all.spawn` has everything that is in the world when a new game starts: characters, items, anomalies,
patrols, and the graph on which characters travel between levels. [`xray-spawn build`](/cli/xray-spawn/build) makes it
from the levels, as the SDK's `xrAI -s` does.

Build it after you change the AI map, the objects, the patrols or the exits of a level. Changes to geometry, light or
grass do not need it.

## Build

```powershell
xrf-cli xray-spawn build ./gamedata --dest ./all.spawn
```

```txt
Built .\all.spawn from zaton, jupiter, pripyat, labx8, jupiter_underground: 6464 objects, 39584 artefact points, 4634 patrols, 153 warnings
```

`gamedata` needs `configs/game_levels.ltx` and, for each level, the files `level.ai`, `level.spawn` and `level.game`. To
replace the game's own file, leave out `--dest` and add `--force`. Keep a copy of the old one, because saved games need
it.

For Anomaly, add [`--dltx`](/cli/guides/dltx-patches).

::: warning Saved games

A saved game only loads with the spawn it was made with. The first build makes all earlier saved games unusable, even if
you changed nothing, because it differs from the file of the original game. If you build again and nothing in the levels
changed, the result is the same file, and saved games still load.

:::

## Build some levels

Name the levels, for example to test ones that you made:

```powershell
xrf-cli xray-spawn build ./gamedata --levels my_level,my_lab --dest ./test.spawn
```

They must be listed in `configs/game_levels.ltx`, and one of them must have the player. All levels that these lead to
must be built too, or the command stops:

```txt
Level changer jup_level_changer_0001 on level jupiter leads to level jupiter_underground, which is not built
```

The original levels of Call of Pripyat all lead to each other, so build them together.

- [`--levels-root`](/cli/xray-spawn/build#levels-root) reads the levels from another directory, such as the one where you
  [compiled them](/cli/guides/build-level).
- [`--start`](/cli/xray-spawn/build#start) puts the player on another level at the start. It must be one of the levels you
  build.

## Warnings and errors

The build goes on after a warning. Two kinds are common:

- A point of the graph is left out, because it is too close to another one or not on the AI map.
- A restrictor, an area that characters may not leave or enter, cuts a part of the AI map off. The original levels of
  Call of Pripyat give 153 such warnings. To treat them as errors, add
  [`--strict-separators`](/cli/xray-spawn/build#strict-separators).

The build stops if the game could not use the result, for example if there is no player or more than one, if two objects
have the same story ID, or if two patrols have the same name.

## Check the result

```powershell
xrf-cli xray-spawn info ./all.spawn
xrf-cli xray-gamedata verify ./gamedata --checks spawns
```

The second command checks the file that is in `gamedata`. Then start a new game.

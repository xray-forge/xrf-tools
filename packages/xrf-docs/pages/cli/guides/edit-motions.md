# Edit motion files

An `.omf` file holds the motions of a model, such as the shots and reloads of a weapon. Configs name them in fields such
as `anm_shots`. The [`omf`](/cli/xray-omf/) commands select, rename and copy motions, which you need when you use the
motions of one weapon for another. They cannot change the movement itself.

If there is another file at `--dest`, these commands stop; [`--force`](/cli/xray-omf/filter-motions#force) replaces it.
To change the file you name, give it as `--dest` too. That needs no `--force`.

## List the motions

```powershell
xrf-cli xray-omf info ./wpn_abakan_hud_animation.omf --verbose
```

```txt
Motion 'idle': keyframes 1, flags 0b00, speed 1, power 1, accrue 2, falloff 2
Motion 'abakan_shoot': keyframes 20, flags 0b10, speed 1, power 1, accrue 0, falloff 2
Motion 'abakan_reload': keyframes 90, flags 0b10, speed 1, power 1, accrue 2, falloff 2
Bones total: 11
```

A motion with the flag `0b10` plays once and stops. Without it, the motion repeats, as `idle` does.

## Keep only some motions

```powershell
xrf-cli xray-omf filter-motions ./shared.omf --dest ./wpn_ak74_hud_animation.omf `
  --keep idle --keep-prefix ak_74_
```

A motion stays if it has one of the names given with `--keep`, or its name starts with one of those given with
`--keep-prefix`. Both can be repeated.

## Rename motions

Write the old and new names to a JSON file:

```json
{
  "ak_74_draw": "ak74_draw",
  "ak_74_idle_move": "ak74_idle_moving"
}
```

```powershell
xrf-cli xray-omf rename-motions ./wpn_ak74_hud_animation.omf --dest ./wpn_ak74_hud_animation.omf `
  --map ./names.json
```

The command says how many motions it renamed. If there are fewer than you listed, an old name in the JSON
file is wrong.

Motions that are not in the file keep their names. Add [`--strict`](/cli/xray-omf/rename-motions#strict) if every motion
should be in it. Then change the names in the configs too.

## Copy a motion

```powershell
xrf-cli xray-omf duplicate-motion ./wpn_hand_my_pistol_hud_animation.omf `
  --from my_pistol_idle --to my_pistol_idle_bore --play-once
```

The new name must not be in the file yet.

::: tip This command changes the file you name

Give another file with `--dest` to keep it as it was.

:::

`--play-once` makes the copy stop at its end. A weapon needs this for `anm_bore`, the motion of a bored player: the game
waits for its end, so the weapon stays in it forever if the motion repeats. If the file has no such motion, a copy of
`idle` that plays once does.

## Check the result

All three commands take [`--dry-run`](/cli/xray-omf/filter-motions#dry-run) to try a change without writing. Afterwards,
check that the model and the configs find their motions:

```powershell
xrf-cli xray-gamedata verify ./gamedata --checks animations,meshes,weapons
```

If a file does not read at all, it is damaged. Take it from the game's archives again; the commands cannot repair it.

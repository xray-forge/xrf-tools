# Inspect and repair models

The [`ogf`](/cli/xray-ogf/) commands show what a model is made of, and change its references without touching its
geometry. To change the geometry, [decompile the model](/cli/guides/model-sources).

## See what a model uses

```powershell
xrf-cli xray-ogf info ./gamedata/meshes/dynamics/balon/bidon.ogf
```

```txt
Version: 4, model type: 10, shader id: 0
Bones: 2
[0] name: link
[1] name: joint1
[1] parent: link
OGF children (1):
[0] texture name: prop\prop_bidon
[0] shader name: models\model
```

The output has the textures, shaders, bones and motion files of the model, and who made it.

## Check models

```powershell
xrf-cli xray-ogf verify ./gamedata/meshes --root ./gamedata
```

The command reads one model or all models of a directory, checks their geometry and bounds, and looks for their
textures. [`--root`](/cli/xray-ogf/verify#root) adds a place to look for textures, which you need for a mod that uses
textures of the game.

A model must be in a directory `meshes` with a directory `textures` beside it, as in `my_mod/meshes` and
`my_mod/textures`. Otherwise its textures are not looked for, even with `--root`, and the check does not pass.
`my_mod/textures` can be empty.

The exit code is 3 if a model is damaged or does not read, and 1 if a texture is missing or the bounds are wrong. Add
`--verbose` to see each finding:

```txt
failure [ogf.textures.missing] dynamics/vehicles/btr/veh_btr_script_u_01.ogf#0: 'veh\veh_BTR' does not resolve under ./gamedata
```

## Change a texture

Use this after you move or rename a texture:

```powershell
xrf-cli xray-ogf patch-texture-refs ./gamedata/meshes/my_bidon.ogf `
  --from 'prop\prop_bidon' --to 'prop\my_bidon'
```

Names have backslashes and no file ending. `--from` must be the whole name; if the model does not have it, the error
lists the ones it has. Every part of the model that uses the texture is changed.

Other models may use the texture too. [Check the gamedata](/cli/guides/check-gamedata) to find those you missed.

## Change the motion files

A model lists the `.omf` files with its motions. This replaces the whole list:

```powershell
xrf-cli xray-ogf patch-motion-refs ./wpn_ak74_hud.ogf `
  --refs 'dynamics\weapons\wpn_ak74\wpn_ak74_hud_animation'
```

Leave out `.omf`. Repeat `--refs` for several files, in the order the engine should look through them. A name that ends
in `\*.omf` stands for all motion files of a directory.

The model must have such a list already; the command cannot add one.

::: tip The model is changed in place

Both commands change the file you name. Write to another one with `--dest`; if that one exists already, add `--force` to
replace it. Add `--dry-run` to see the result first. If anything other than the references would change, they write
nothing.

:::

## Remove leftover bytes

Some models of Anomaly and Call of Chernobyl have bytes that the engine never reads, such as text at the end of the
file. [`xray-gamedata verify`](/cli/guides/gamedata-rules#meshes) reports them as `meshes.chunk-residue`. To remove
them:

```powershell
xrf-cli xray-ogf fix ./gamedata/meshes --dry-run
xrf-cli xray-ogf fix ./gamedata/meshes
```

The second command changes the models in place, so keep a copy. They look and move as before. Models without such bytes
are not touched. A model that the command cannot repair
safely is named and left as it is, and the exit code is then 1, although the others were repaired.

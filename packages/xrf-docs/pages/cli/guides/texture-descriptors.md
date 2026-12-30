# Edit texture descriptors

A `.thm` file beside a texture describes it: which bump map and detail texture it has, and how the SDK converts it. The
[`thm`](/cli/xray-thm/) commands show and change these files without the SDK.

## Read a descriptor

```powershell
xrf-cli xray-thm info ./gamedata/textures/wall/wall_border_01.thm
```

```txt
Type: 2D Texture
Format: DXT1
Size: 1024 x 256
Mip filter: Kaiser
Flags: flGenerateMipMaps, flDiffuseDetail, flBumpDetail
Detail: 'detail\detail_beton_det4_u2', scale 8
Material: OrenNayar <-> Blin, weight 0.5
Bump: Use 'wall\wall_border_01_bump', virtual height 0.05
```

The names are those of the SDK's texture editor.

## Create a descriptor

A texture without a `.thm` loads, but it cannot have a bump map or a detail texture. Create one:

```powershell
xrf-cli xray-thm write ./gamedata/textures/mtl/mtl_fence_05.dds
```

This writes `mtl_fence_05.thm` beside the texture. Size and format come from the texture, and the rest are the defaults
of the SDK. Set other fields in the same command, with [the options below](#change-fields).

A descriptor has no name for the format BC7. For such a texture, name another one, for example `--format dxt5`.

## Change fields

Name one `.thm`, or a directory to change all of its textures:

```powershell
xrf-cli xray-thm set-field ./gamedata/textures/wall --detail-scale 4 --dry-run
xrf-cli xray-thm set-field ./gamedata/textures/wall --detail-scale 4
```

```txt
Dry run, nothing written; descriptors that would change: 9, already as named: 0, skipped: 0
```

The files are changed in place, so try it with `--dry-run` first. A directory includes the descriptors of its bump maps,
such as `wall_border_01_bump.thm`. Name single files to change something that bump maps must keep, such as `--format`.

These options are used most; the [reference](/cli/xray-thm/set-field) has all of them:

| To change                                   | Use                               |
| ------------------------------------------- | --------------------------------- |
| The detail texture and how often it repeats | `--detail-name`, `--detail-scale` |
| The [bump map](/cli/guides/bump-maps)       | `--bump-mode`, `--bump-name`      |
| How the surface reflects light              | `--material`, `--material-weight` |
| What kind of texture it is                  | `--texture-type`                  |
| How the SDK converts it                     | `--format`, `--mip-filter`        |
| A flag, by its name in the SDK              | `--set-flag`, `--clear-flag`      |

Each option changes only its own field, while the SDK's editor sometimes changes others with it. A detail texture, for
example, also needs its flag:

```powershell
xrf-cli xray-thm set-field ./gamedata/textures/wall/wall_border_01.thm `
  --detail-name 'detail\detail_beton_det4' --set-flag flDiffuseDetail
```

If one of the files cannot be changed without losing something, none is changed.

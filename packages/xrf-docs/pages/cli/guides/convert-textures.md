# Convert and crop textures

The [`dds`](/cli/dds/) commands show, convert and crop single textures. For sheets of icons, see
[Edit icon sheets](/cli/guides/icon-sheets).

## See what a texture is

```powershell
xrf-cli dds info ./gamedata/textures/wall/wall_border_01.dds
```

```txt
File size: 174920 (171 KB)
Size: 1024 x 256
Mipmap: 11 - 8
D3D format: DXT1
```

## Convert to another format

```powershell
xrf-cli dds convert ./source.dds --dest ./texture.dds --format bc3
```

```txt
Converted ./source.dds to ./texture.dds as BC3 (DXT5), 11 levels, 349712 bytes
```

| Format  | Other name | Use it for                                                                    |
| ------- | ---------- | ----------------------------------------------------------------------------- |
| `bc1`   | DXT1       | Textures without transparency. The smallest                                   |
| `bc2`   | DXT3       | Transparency with hard steps                                                  |
| `bc3`   | DXT5       | Transparency with smooth steps                                                |
| `bc7`   |            | The best quality, in the size of `bc3`. Only renderers for DirectX 11 read it |
| `rgba8` |            | No compression. Four times the size of `bc3`                                  |

To choose by numbers, add [`--compare`](/cli/dds/convert#compare) and `--report ./formats.json`. The report then has the
size and the error of every format. Only the one you chose is written.

The smaller versions of the texture, its mipmaps, are made again. A texture of the interface does not need them:
[`--no-mipmaps`](/cli/dds/convert#no-mipmaps) leaves them out.

If the file at `--dest` exists, the command stops; [`--force`](/cli/dds/convert#force) replaces it. The result is always
a DDS file, so `--dest` must end in `.dds`.

## Make a texture from a picture

The source can be a `.png`, `.tga`, `.jpg` or `.bmp` picture too:

```powershell
xrf-cli dds convert ./map_zaton.png --dest ./gamedata/textures/map/map_zaton.dds --format bc3
```

The texture keeps the size of the picture. Every format but `rgba8` stores blocks of 4 by 4 pixels, so make both sides
multiples of 4. The command warns when they are not, because a renderer may refuse such a texture. It also warns of a
side over 16384 pixels, the most that DirectX 11 takes.

## Crop a part

```powershell
xrf-cli dds crop ./gamedata/textures/ui/ui_icon_equipment.dds --dest ./icon.png `
  --x 250 --y 250 --width 250 --height 100
```

This is the icon of the AK-74 in Call of Pripyat. Positions are in pixels from the top left. For an inventory icon,
multiply the `inv_grid_x`, `inv_grid_y`, `inv_grid_width` and `inv_grid_height` of the item by 50.
[Inspect its section](/cli/guides/inspect-configs) to see them.

If the file exists, the command stops; [`--force`](/cli/dds/crop#force) replaces it. Write a `.png` to edit the part
further: it keeps the pixels exactly. A `.dds` is compressed. No other ending is accepted.

To make the part fit a place of another size, name that size too:

```powershell
xrf-cli dds crop ./ui_actor_weapons.dds --dest ./weapon.png --x 0 --y 400 --width 300 --height 100 `
  --fit-width 295 --fit-height 110
```

The part is scaled without changing its proportions and put in the middle. The space around it is transparent.

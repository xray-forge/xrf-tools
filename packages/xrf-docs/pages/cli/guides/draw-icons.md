# Draw icons from models

The [`icon`](/cli/icon/) commands draw the inventory icon of an item from its model, so you do not have to paint it.
They need a graphics card, but open no window.

## Draw one model

```powershell
xrf-cli icon render ./gamedata/meshes/dynamics/weapons/wpn_ak74/wpn_ak74.ogf `
  --columns 5 --rows 2 --dest ./wpn_ak74.png
```

The model is an `.ogf` or a glTF file, `.glb` or `.gltf`.

`--columns` and `--rows` are the size of the icon in cells of the inventory. The background is transparent. An ending of
`.dds` writes a texture for the game instead of a picture.

If a file exists, the commands on this page stop. `--force` replaces it.

| To                                | Use                                                                                             |
| --------------------------------- | ----------------------------------------------------------------------------------------------- |
| Turn the model                    | `--yaw`, `--pitch` and `--roll`, in degrees                                                     |
| Change the space around it        | [`--margin`](/cli/icon/render#margin)                                                           |
| Change the light                  | [`--look`](/cli/icon/render#look): `neutral`, `warm` or `dark-metal`                            |
| Leave out a part, such as a scope | [`--hide-bone`](/cli/icon/render#hide-bone), with the name of its bone                          |
| Change the number of pixels       | [`--density`](/cli/icon/render#density), 200 for each cell by default                           |
| Change one setting of the light   | [`--set`](/cli/icon/render#set), with a [name from below](#settings), such as `rim_intensity=5` |

[`xray-ogf info`](/cli/guides/repair-models#see-what-a-model-uses) lists the bones of an `.ogf`, and
[`model info`](/cli/model/info) those of a glTF file.

## Draw the items of a game

```powershell
xrf-cli icon render-items ./gamedata --source directory --dest ./icons --format png `
  --section wpn_ak74 --section medkit
```

Each item becomes a file named after its section. Without `--section`, all items that have a model are drawn;
[`--category`](/cli/icon/render-items#category) limits them to a kind, such as `pistols`. Weapons are shown from the
side without their addons, outfits from the front and small things from above. Items without a usable model are skipped
with a warning.

The [XRF game](/game/) and the [editor](/editor/) use such files directly. Leave out `--format`, and write them to
`textures/ui/item_icons` in `gamedata`. Delete a file to get the old icon back.

## Make a sheet for other games

X-Ray games read all icons from one picture, `ui_icon_equipment.dds`. This makes a new one:

```powershell
xrf-cli icon render-sheet ./gamedata --source directory --dest ./ui_icon_equipment.dds
```

```txt
Making a sheet of 179 slots, 50 pixels a cell
Kept what the slot of novice_outfit, mp_players_rukzak showed, as their models differ
174 slots drawn from models
5 slots kept from the sheet there was
```

Every icon stays in its place, so the configs do not change. An item without a model keeps its old icon, and so do items
that share one place but have different models. `--section` and
`--category` draw only some items and keep the others.

- Keep a copy of the original sheet. The next run starts from the one in `gamedata`.
- If several items share a place, it shows the model that more than half of them have, and a warning names the others.
  If there is no such model, the old icon stays.

To change icons by hand, see [Edit icon sheets](/cli/guides/icon-sheets).

## Describe an icon in the configs

A config can say how an item is drawn. Name a section with the settings in `inv_icon_render`; several items can use the
same one:

```ini
[wpn_ak74]
inv_icon_render = icon_rifle_dark

[icon_rifle_dark]
look = dark_metal
yaw = 112
rim_intensity = 5
```

`inv_icon_render = none` keeps the icon the item has.

The XRF game reads these fields. It also draws the items without one from their models, unless its settings say to use
the sheet. The commands read the fields only when you add `--use-config`, and then leave out the items with `none`:

```powershell
xrf-cli icon render-items ./gamedata --source directory --dest ./icons --use-config
```

### Settings

| Setting                                           | Value                                                                 |
| ------------------------------------------------- | --------------------------------------------------------------------- |
| `visual`                                          | Another model to draw                                                 |
| `hide_bones`                                      | Bones to leave out, separated by commas                               |
| `yaw`, `pitch`, `roll`, `field_of_view`, `margin` | The same as the options of `icon render`, where the fourth is `--fov` |
| `look`                                            | `neutral`, `warm` or `dark_metal`                                     |
| `key_angle`, `key_elevation`                      | The direction of the main light, in degrees                           |
| `key_intensity`, `key_color`                      | Its strength, and its colour as three numbers from 0 to 1             |
| `fill_*`, `rim_*`                                 | The same for the soft light and for the light along the edges         |
| `contrast`, `saturation`, `sharpness`             | Changes to the finished picture                                       |
| `reflections`, `ambient_intensity`, `bounce`      | Light from the surroundings                                           |

Settings that you leave out have their usual value for that kind of item. The editor's Icon panel shows the effect of
each at once, and copies the result as a section.
